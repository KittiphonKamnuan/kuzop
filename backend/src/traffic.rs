//! First-party traffic counts and the owner's statistics.
//!
//! No cookie and no stored IP address: a visitor is a keyed hash that changes every day and is
//! deleted after 48 hours. Only daily totals per page, source, country and device remain.

use std::time::SystemTime;

use axum::extract::Query;
use axum::extract::State;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::AppState;
use crate::account;
use crate::crypto::hmac_parts;
use crate::routes::{ApiError, ApiResult, body_error, rate_keys, require_same_origin};
use crate::visitor::{self, Visitor};

const BANGKOK_SECS: i64 = 7 * 3600;
/// Bounds the table when someone sends made-up referrers: further new hosts become "other".
const MAX_SOURCES_PER_DAY: i64 = 200;
const TOP: i64 = 25;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/hit", post(hit))
        .route("/owner/stats", get(stats))
}

/// Names people write in `utm_source` instead of a host.
fn named_source(name: &str) -> Option<&'static str> {
    Some(match name {
        "facebook" | "fb" | "messenger" => "social:Facebook",
        "x" | "twitter" => "social:X",
        "line" => "social:LINE",
        "instagram" | "ig" => "social:Instagram",
        "threads" => "social:Threads",
        "youtube" => "social:YouTube",
        "reddit" => "social:Reddit",
        "linkedin" => "social:LinkedIn",
        "medium" => "social:Medium",
        "google" => "search:Google",
        "bing" => "search:Bing",
        "duckduckgo" => "search:DuckDuckGo",
        "yahoo" => "search:Yahoo",
        "chatgpt" | "openai" => "ai:ChatGPT",
        "perplexity" => "ai:Perplexity",
        "claude" => "ai:Claude",
        "gemini" => "ai:Gemini",
        "copilot" => "ai:Copilot",
        "newsletter" | "email" => "newsletter",
        _ => return None,
    })
}

/// `group:Name` for known sites and names, `newsletter`, else the bare host. `None` when it is
/// neither a known name nor a host name.
pub fn classify_source(raw: &str) -> Option<String> {
    let h = raw.trim().to_ascii_lowercase();
    let h = h.strip_prefix("www.").unwrap_or(&h);
    if h.is_empty() {
        return Some("direct".into());
    }
    if let Some(name) = named_source(h) {
        return Some(name.into());
    }
    let is = |d: &str| h == d || h.strip_suffix(d).is_some_and(|p| p.ends_with('.'));
    let known: &[(&str, &[&str])] = &[
        // AI assistants first: gemini.google.com must not count as Google Search.
        (
            "ai:ChatGPT",
            &["chatgpt.com", "chat.openai.com", "openai.com"],
        ),
        ("ai:Perplexity", &["perplexity.ai"]),
        ("ai:Claude", &["claude.ai"]),
        ("ai:Gemini", &["gemini.google.com", "bard.google.com"]),
        ("ai:Copilot", &["copilot.microsoft.com", "copilot.com"]),
        ("ai:DeepSeek", &["deepseek.com"]),
        ("ai:Grok", &["grok.com"]),
        ("search:Bing", &["bing.com"]),
        ("search:DuckDuckGo", &["duckduckgo.com"]),
        ("search:Yahoo", &["yahoo.com", "yahoo.co.jp"]),
        ("search:Brave", &["search.brave.com"]),
        ("search:Ecosia", &["ecosia.org"]),
        (
            "social:Facebook",
            &["facebook.com", "fb.com", "fb.me", "messenger.com"],
        ),
        ("social:X", &["x.com", "twitter.com", "t.co"]),
        ("social:LINE", &["line.me"]),
        ("social:Instagram", &["instagram.com"]),
        ("social:Threads", &["threads.net", "threads.com"]),
        ("social:YouTube", &["youtube.com", "youtu.be"]),
        ("social:Reddit", &["reddit.com"]),
        ("social:LinkedIn", &["linkedin.com", "lnkd.in"]),
        ("social:Medium", &["medium.com"]),
    ];
    for (name, hosts) in known {
        if hosts.iter().any(|d| is(d)) {
            return Some((*name).into());
        }
    }
    if h == "com.google.android.googlequicksearchbox"
        || h.strip_prefix("google.").is_some_and(|tld| tld.len() <= 6)
    {
        return Some("search:Google".into());
    }
    let valid = h.len() <= 100
        && h.contains('.')
        && h.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    valid.then(|| h.to_string())
}

fn device(ua: &str) -> &'static str {
    let ua = ua.to_ascii_lowercase();
    if ua.contains("ipad")
        || ua.contains("tablet")
        || (ua.contains("android") && !ua.contains("mobile"))
    {
        "tablet"
    } else if ua.contains("mobi") || ua.contains("iphone") {
        "mobile"
    } else {
        "desktop"
    }
}

fn country(headers: &HeaderMap) -> &str {
    headers
        .get("cf-ipcountry")
        .and_then(|v| v.to_str().ok())
        .filter(|c| c.len() == 2 && c.bytes().all(|b| b.is_ascii_uppercase()) && *c != "XX")
        .unwrap_or("unknown")
}

fn clean_path(p: &str) -> Option<&str> {
    let ok = p.len() <= 200
        && p.starts_with('/')
        && p.ends_with('/')
        && !p.contains("//")
        && p.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_'));
    ok.then_some(p)
}

/// Days since the Unix epoch in Asia/Bangkok.
fn bangkok_day() -> i64 {
    let secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    (secs + BANGKOK_SECS) / 86_400
}

const DAY_SQL: &str = "(DATE '1970-01-01' + $1::int)";

async fn record(
    pool: &PgPool,
    day: i64,
    hash: &[u8; 32],
    path: &str,
    source: &str,
    country: &str,
    device: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let new: Vec<String> = sqlx::query_scalar(
        "INSERT INTO visit_dedupe (visitor_hash, path) VALUES ($1, ''), ($1, $2)
         ON CONFLICT DO NOTHING RETURNING path",
    )
    .bind(&hash[..])
    .bind(path)
    .fetch_all(&mut *tx)
    .await?;
    let first = i64::from(new.iter().any(String::is_empty));
    let first_on_page = i64::from(new.iter().any(|p| p == path));
    let mut rows = vec![("total", "", first, 1i64), ("page", path, first_on_page, 1)];
    if first == 1 {
        let known: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) < $2 OR coalesce(bool_or(key = $3), false)
               FROM traffic_daily WHERE day = {DAY_SQL} AND kind = 'source'"
        )))
        .bind(day)
        .bind(MAX_SOURCES_PER_DAY)
        .bind(source)
        .fetch_one(&mut *tx)
        .await?;
        rows.push(("source", if known { source } else { "other" }, 1, 1));
        rows.push(("country", country, 1, 1));
        rows.push(("device", device, 1, 1));
    }
    // Same row order in every transaction, so concurrent hits cannot deadlock.
    for (kind, key, visitors, views) in rows {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO traffic_daily AS t (day, kind, key, visitors, views)
             VALUES ({DAY_SQL}, $2, $3, $4, $5)
             ON CONFLICT (day, kind, key) DO UPDATE
               SET visitors = t.visitors + EXCLUDED.visitors, views = t.views + EXCLUDED.views"
        )))
        .bind(day)
        .bind(kind)
        .bind(key)
        .bind(visitors)
        .bind(views)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}

pub async fn cleanup(pool: &PgPool) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query("DELETE FROM visit_dedupe WHERE seen_at < now() - interval '48 hours'")
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HitBody {
    path: String,
    /// Host of an external referrer or the utm_source; empty for direct visits.
    #[serde(default)]
    source: String,
}

/// Always 204 for well-formed requests: what is not counted is nobody's error.
async fn hit(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    body: Result<Json<HitBody>, JsonRejection>,
) -> ApiResult<StatusCode> {
    require_same_origin(&st, &headers)?;
    if !st.limits.views.allow(&rate_keys(&st, &v)) {
        return Err(ApiError::TooManyRequests);
    }
    let Json(body) = body.map_err(body_error)?;
    let Some(path) = clean_path(&body.path).filter(|p| st.stories.page_exists(p)) else {
        return Ok(StatusCode::NO_CONTENT);
    };
    if visitor::is_bot(&v.user_agent) {
        return Ok(StatusCode::NO_CONTENT);
    }
    // The owner's own visits would only blur the numbers.
    if account::current_user(&st, &headers)
        .await?
        .is_some_and(|u| u.owner)
    {
        return Ok(StatusCode::NO_CONTENT);
    }
    let day = bangkok_day();
    let hash = hmac_parts(
        &st.cfg.hash_secret,
        &[
            b"visit-v1",
            &day.to_be_bytes(),
            v.ip.to_string().as_bytes(),
            v.user_agent.as_bytes(),
        ],
    );
    let source = classify_source(&body.source).unwrap_or_else(|| "other".into());
    record(
        &st.db,
        day,
        &hash,
        path,
        &source,
        country(&headers),
        device(&v.user_agent),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct StatsQuery {
    days: Option<i64>,
}

async fn totals(pool: &PgPool, from: i64, to: i64) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as(
        "SELECT coalesce(sum(visitors), 0)::bigint, coalesce(sum(views), 0)::bigint
           FROM traffic_daily
          WHERE kind = 'total' AND day > DATE '1970-01-01' + $1::int
            AND day <= DATE '1970-01-01' + $2::int",
    )
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
}

/// Statistics for the site owner. 404 for everyone else, so the endpoint is not advertised.
async fn stats(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    q: Result<Query<StatsQuery>, QueryRejection>,
) -> ApiResult<Json<Value>> {
    if !st.limits.account.allow(&rate_keys(&st, &v)) {
        return Err(ApiError::TooManyRequests);
    }
    let user = account::current_user(&st, &headers)
        .await?
        .ok_or(ApiError::Unauthorized)?;
    if !user.owner {
        return Err(ApiError::NotFound("not_found"));
    }
    let Query(q) = q.map_err(|_| ApiError::BadRequest("invalid_query"))?;
    let days = q.days.unwrap_or(30);
    if !matches!(days, 7 | 30 | 90) {
        return Err(ApiError::BadRequest("invalid_days"));
    }
    let today = bangkok_day();
    let (visitors, views) = totals(&st.db, today - days, today).await?;
    let (prev_visitors, prev_views) = totals(&st.db, today - 2 * days, today - days).await?;
    let daily: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT to_char(d, 'YYYY-MM-DD'), coalesce(t.visitors, 0), coalesce(t.views, 0)
           FROM generate_series(DATE '1970-01-01' + $1::int, DATE '1970-01-01' + $2::int,
                                interval '1 day') AS d
           LEFT JOIN traffic_daily t ON t.day = d::date AND t.kind = 'total'
          ORDER BY d",
    )
    .bind(today - days + 1)
    .bind(today)
    .fetch_all(&st.db)
    .await?;
    let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "SELECT kind, key, visitors, views FROM (
           SELECT kind, key, sum(visitors)::bigint AS visitors, sum(views)::bigint AS views,
                  row_number() OVER (PARTITION BY kind ORDER BY sum(visitors) DESC, sum(views) DESC, key) AS n
             FROM traffic_daily
            WHERE kind <> 'total' AND day > DATE '1970-01-01' + $1::int
            GROUP BY kind, key) x
          WHERE n <= $2 ORDER BY kind, n",
    )
    .bind(today - days)
    .bind(TOP)
    .fetch_all(&st.db)
    .await?;
    // Over every source, not only the listed ones.
    let groups: Vec<(String, i64)> = sqlx::query_as(
        "SELECT split_part(key, ':', 1), sum(visitors)::bigint FROM traffic_daily
          WHERE kind = 'source' AND key LIKE '%:%' AND day > DATE '1970-01-01' + $1::int
          GROUP BY 1",
    )
    .bind(today - days)
    .fetch_all(&st.db)
    .await?;
    let group = |name: &str| groups.iter().find(|g| g.0 == name).map_or(0, |g| g.1);
    let cat = st.stories.catalog();
    let title = |path: &str| {
        cat.stories.values().find_map(|m| {
            if m.url_th.as_deref() == Some(path) {
                m.title_th.clone()
            } else if m.url_en.as_deref() == Some(path) {
                m.title_en.clone()
            } else {
                None
            }
        })
    };
    let pick = |kind: &str| -> Vec<Value> {
        rows.iter()
            .filter(|r| r.0 == kind)
            .map(|r| {
                let mut j = json!({ "key": r.1, "visitors": r.2, "views": r.3 });
                if kind == "page" {
                    j["title"] = json!(title(&r.1));
                }
                j
            })
            .collect()
    };
    let (since, accounts, subscribers, claps): (Option<String>, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT to_char(min(day), 'YYYY-MM-DD') FROM traffic_daily),
                (SELECT count(*) FROM users),
                (SELECT count(*) FROM subscribers WHERE status = 'confirmed'),
                (SELECT coalesce(sum(claps), 0)::bigint FROM story_stats)",
    )
    .fetch_one(&st.db)
    .await?;
    Ok(Json(json!({
        "days": days, "since": since,
        "visitors": visitors, "views": views,
        "prev_visitors": prev_visitors, "prev_views": prev_views,
        "daily": daily.iter().map(|d| json!({"day": d.0, "visitors": d.1, "views": d.2})).collect::<Vec<_>>(),
        "pages": pick("page"), "sources": pick("source"),
        "countries": pick("country"), "devices": pick("device"),
        "groups": {"search": group("search"), "ai": group("ai"), "social": group("social")},
        "accounts": accounts, "subscribers": subscribers, "claps": claps,
    })))
}

/// Lets an account open `/stats/` (the account itself may be created later).
pub async fn add_owner(pool: &PgPool, email_norm: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO site_owners (email_norm) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(email_norm)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources() {
        for (raw, want) in [
            ("", Some("direct")),
            ("www.google.com", Some("search:Google")),
            ("www.google.co.th", Some("search:Google")),
            ("gemini.google.com", Some("ai:Gemini")),
            ("mail.google.com", Some("mail.google.com")),
            ("chatgpt.com", Some("ai:ChatGPT")),
            ("l.facebook.com", Some("social:Facebook")),
            ("notfacebook.com", Some("notfacebook.com")),
            ("t.co", Some("social:X")),
            ("google.evil-long.com", Some("google.evil-long.com")),
            ("WWW.Blognone.com", Some("blognone.com")),
            ("facebook", Some("social:Facebook")),
            ("Google", Some("search:Google")),
            ("linkedin", Some("social:LinkedIn")),
            ("line", Some("social:LINE")),
            ("x", Some("social:X")),
            ("twitter", Some("social:X")),
            ("newsletter", Some("newsletter")),
            ("some-campaign", None),
            ("<script>", None),
            ("localhost", None),
        ] {
            assert_eq!(classify_source(raw).as_deref(), want, "{raw}");
        }
    }

    #[test]
    fn paths() {
        assert!(clean_path("/en/posts/a-b/").is_some());
        for bad in ["", "x/", "/a", "//", "/a/../b/", "/a?b/", "/ก/"] {
            assert!(clean_path(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn devices() {
        assert_eq!(
            device("Mozilla/5.0 (iPhone; CPU iPhone OS 18_0) Mobile/15E148"),
            "mobile"
        );
        assert_eq!(
            device("Mozilla/5.0 (Linux; Android 15; Pixel 9) Mobile Safari"),
            "mobile"
        );
        assert_eq!(
            device("Mozilla/5.0 (Linux; Android 15; SM-X910) Safari"),
            "tablet"
        );
        assert_eq!(
            device("Mozilla/5.0 (X11; Linux x86_64) Chrome/140.0"),
            "desktop"
        );
    }
}
