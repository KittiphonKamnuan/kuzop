//! Story recommendations for one reader.
//!
//! Similarity is TF-IDF cosine over the title, tags, description and full text of each
//! story, always on the English edition when there is one: Thai has no spaces, and one
//! language makes every pair comparable. The text comes from the published HTML next to
//! STORIES_FILE, so nothing extra has to be generated or configured.
//!
//! With a few dozen stories and little traffic, "readers who read X also read Y" would be
//! noise; content similarity works from the first story read.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::State;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::AppState;
use crate::account;
use crate::db::Window;
use crate::popular;
use crate::routes::{ApiError, ApiResult, body_error, rate_keys, require_same_origin};
use crate::stories::{StoryMeta, valid_id};
use crate::visitor::Visitor;

const DEFAULT_LIMIT: usize = 6;
const MAX_LIMIT: usize = 12;
/// More reads than this in one request are rejected (the 4 KB body limit bites first).
const MAX_READS: usize = 200;
const MAX_INTEREST: f32 = 1.5;
/// From here on a story counts as read and is not recommended again.
const READ_AT: f32 = 0.5;
/// An opened but abandoned story may come back, with a lower score.
const ABANDONED_FACTOR: f32 = 0.6;
const INTEREST_HALF_LIFE_DAYS: f32 = 45.0;
const FRESH_HALF_LIFE_DAYS: f32 = 60.0;
/// How strongly a pick is pushed down for resembling an earlier pick.
const DIVERSITY: f32 = 0.25;
/// Below this similarity "because you read X" would not be believable.
const BECAUSE_MIN: f32 = 0.12;
const HISTORY_DAYS: i64 = 365;

// ---- similarity model ----

/// Unit-length sparse vector, sorted by term.
type Vector = Vec<(u32, f32)>;

#[derive(Default, Debug)]
pub struct Model {
    vectors: HashMap<String, Vector>,
}

const STOP: &[&str] = &[
    "about", "all", "an", "and", "are", "as", "at", "be", "but", "by", "can", "do", "does", "for",
    "from", "get", "had", "has", "have", "how", "if", "in", "into", "is", "it", "its", "just",
    "more", "most", "new", "no", "not", "of", "on", "one", "or", "our", "out", "than", "that",
    "the", "their", "they", "this", "to", "two", "up", "use", "used", "using", "via", "vs", "was",
    "we", "were", "what", "when", "who", "why", "will", "with", "you", "your",
];

/// Lowercase ASCII words; Thai text contributes only the Latin terms inside it.
fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() > 1 && !w.bytes().all(|b| b.is_ascii_digit()))
        .map(|w| {
            let mut w = w.to_ascii_lowercase();
            if w.len() > 3 && w.ends_with('s') && !w.ends_with("ss") {
                w.pop();
            }
            w
        })
        .filter(|w| !STOP.contains(&w.as_str()))
}

/// Text of the article body in a published page, tags and entities removed.
fn article_text(html: &str) -> Option<String> {
    let start = html.find("class=\"prose wrap\"")?;
    let body = &html[start..];
    let body = &body[body.find('>')? + 1..];
    let body = &body[..body.find("</article>")?];
    let mut out = String::with_capacity(body.len());
    let mut in_tag = false;
    for c in body.chars() {
        match c {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    Some(
        out.replace("&nbsp;", " ")
            .replace("&amp;", " ")
            .replace("&quot;", " ")
            .replace("&lt;", " ")
            .replace("&gt;", " "),
    )
}

fn read_body(root: &Path, m: &StoryMeta) -> Option<String> {
    let url = m.url_en.as_deref().or(m.url_th.as_deref())?;
    if !url.starts_with('/') || url.contains("..") {
        return None;
    }
    let file = root.join(url.trim_start_matches('/')).join("index.html");
    article_text(&std::fs::read_to_string(file).ok()?)
}

impl Model {
    /// `root` is the published site directory; `None` uses titles, tags and descriptions only.
    pub fn build(stories: &HashMap<String, StoryMeta>, root: Option<&Path>) -> Self {
        let mut missing = 0;
        let mut counts: Vec<(&String, HashMap<String, f32>)> = Vec::with_capacity(stories.len());
        for (id, m) in stories {
            let mut c: HashMap<String, f32> = HashMap::new();
            let mut add = |text: &str, weight: f32| {
                for w in words(text) {
                    *c.entry(w).or_default() += weight;
                }
            };
            add(
                m.title_en
                    .as_deref()
                    .or(m.title_th.as_deref())
                    .unwrap_or(""),
                3.0,
            );
            add(&m.tags.join(" "), 3.0);
            add(
                m.desc_en.as_deref().or(m.desc_th.as_deref()).unwrap_or(""),
                2.0,
            );
            if let Some(root) = root {
                match read_body(root, m) {
                    Some(t) => add(&t, 0.5),
                    None => missing += 1,
                }
            }
            counts.push((id, c));
        }
        if missing > 0 {
            tracing::warn!(
                missing,
                "no article text for some stories; using title and tags"
            );
        }

        let mut df: HashMap<&str, u32> = HashMap::new();
        for (_, c) in &counts {
            for w in c.keys() {
                *df.entry(w).or_default() += 1;
            }
        }
        // A word in a single story cannot make two stories similar.
        let mut terms: Vec<&str> = df
            .iter()
            .filter(|(_, n)| **n > 1)
            .map(|(w, _)| *w)
            .collect();
        terms.sort_unstable();
        let index: HashMap<&str, u32> = terms.iter().zip(0..).map(|(w, i)| (*w, i)).collect();
        let n = counts.len() as f32;
        let vectors = counts
            .iter()
            .map(|(id, c)| {
                let mut v: Vector = c
                    .iter()
                    .filter_map(|(w, &k)| {
                        let tf = if k >= 1.0 { 1.0 + k.ln() } else { k };
                        let x = tf * (n / df[w.as_str()] as f32).ln();
                        index.get(w.as_str()).map(|&i| (i, x))
                    })
                    .collect();
                v.sort_unstable_by_key(|(i, _)| *i);
                let len = v.iter().map(|(_, x)| x * x).sum::<f32>().sqrt();
                if len > 0.0 {
                    v.iter_mut().for_each(|(_, x)| *x /= len);
                }
                ((*id).clone(), v)
            })
            .collect();
        Self { vectors }
    }

    /// Cosine similarity, 0 for unknown stories.
    pub fn similarity(&self, a: &str, b: &str) -> f32 {
        let (Some(a), Some(b)) = (self.vectors.get(a), self.vectors.get(b)) else {
            return 0.0;
        };
        let (mut i, mut j, mut sum) = (0, 0, 0.0);
        while i < a.len() && j < b.len() {
            match a[i].0.cmp(&b[j].0) {
                std::cmp::Ordering::Less => i += 1,
                std::cmp::Ordering::Greater => j += 1,
                std::cmp::Ordering::Equal => {
                    sum += a[i].1 * b[j].1;
                    i += 1;
                    j += 1;
                }
            }
        }
        sum
    }
}

// ---- ranking ----

/// `(story id, interest, unix seconds)`. On the wire the last item is instead how many seconds ago
/// the story was read, so a reader's wrong clock cannot place a read before or after a clear.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Read(pub String, pub f32, pub i64);

#[derive(Debug, PartialEq)]
pub struct Pick {
    pub id: String,
    /// The read story that contributed most, when the two are clearly related.
    pub because: Option<String>,
}

pub struct Query<'a> {
    pub lang: &'a str,
    pub now: i64,
    pub reads: &'a [Read],
    /// Story being read right now, for "read next".
    pub current: Option<&'a str>,
    /// Story id to popularity score.
    pub popularity: &'a HashMap<String, i64>,
    pub limit: usize,
}

fn decay(now: i64, at: i64, half_life_days: f32) -> f32 {
    0.5f32.powf((now - at).max(0) as f32 / 86_400.0 / half_life_days)
}

struct Candidate<'a> {
    id: &'a str,
    near_current: f32,
    near_reads: f32,
    because: Option<&'a str>,
    score: f32,
}

/// Best stories first. Empty when there is nothing to go on (no reads and no current story).
pub fn rank(stories: &HashMap<String, StoryMeta>, model: &Model, q: &Query) -> Vec<Pick> {
    // The story on screen has its own, stronger signal.
    let reads: Vec<(&Read, f32)> = q
        .reads
        .iter()
        .filter(|r| Some(r.0.as_str()) != q.current)
        .map(|r| (r, r.1 * decay(q.now, r.2, INTEREST_HALF_LIFE_DAYS)))
        .collect();
    if reads.is_empty() && q.current.is_none() {
        return Vec::new();
    }
    let interest: HashMap<&str, f32> = reads.iter().map(|(r, _)| (r.0.as_str(), r.1)).collect();

    let mut cands: Vec<Candidate> = stories
        .values()
        .filter(|m| Some(m.id.as_str()) != q.current && popular::available_in(m, q.lang))
        .filter(|m| interest.get(m.id.as_str()).is_none_or(|i| *i < READ_AT))
        .map(|m| {
            let mut near_reads = 0.0;
            let mut best = (0.0, None);
            for (r, w) in &reads {
                let sim = model.similarity(&m.id, &r.0);
                near_reads += w * sim;
                if sim >= BECAUSE_MIN && r.0 != m.id && w * sim > best.0 {
                    best = (w * sim, Some(r.0.as_str()));
                }
            }
            Candidate {
                id: &m.id,
                near_current: q.current.map_or(0.0, |c| model.similarity(&m.id, c)),
                near_reads,
                because: best.1,
                score: 0.0,
            }
        })
        .collect();

    // Raw cosines are small and depend on the corpus, so scale each signal to 0..1.
    let max_of = |f: fn(&Candidate) -> f32| cands.iter().map(f).fold(0.0f32, f32::max).max(1e-6);
    let max_current = max_of(|c| c.near_current);
    let max_reads = max_of(|c| c.near_reads);
    let max_pop = q.popularity.values().copied().max().unwrap_or(0).max(1) as f32;
    let (w_current, w_reads) = match (q.current.is_some(), reads.is_empty()) {
        (true, true) => (0.85, 0.0),
        (true, false) => (0.60, 0.25),
        _ => (0.0, 0.85),
    };
    for c in &mut cands {
        let pop = q.popularity.get(c.id).copied().unwrap_or(0) as f32;
        let fresh = stories[c.id]
            .date
            .map_or(0.0, |d| decay(q.now, d, FRESH_HALF_LIFE_DAYS));
        c.score = w_current * c.near_current / max_current
            + w_reads * c.near_reads / max_reads
            + 0.08 * pop.ln_1p() / max_pop.ln_1p()
            + 0.07 * fresh;
        if interest.contains_key(c.id) {
            c.score *= ABANDONED_FACTOR;
        }
    }

    // Greedy pick with a penalty for resembling what is already picked.
    let mut picks: Vec<Pick> = Vec::new();
    while picks.len() < q.limit && !cands.is_empty() {
        let value = |c: &Candidate| {
            let twin = picks
                .iter()
                .map(|p| model.similarity(c.id, &p.id))
                .fold(0.0, f32::max);
            c.score - DIVERSITY * twin
        };
        let mut best = 0;
        for i in 1..cands.len() {
            let (a, b) = (value(&cands[i]), value(&cands[best]));
            if a > b || (a == b && cands[i].id < cands[best].id) {
                best = i;
            }
        }
        let c = cands.swap_remove(best);
        picks.push(Pick {
            id: c.id.to_string(),
            because: c.because.map(String::from),
        });
    }
    picks
}

// ---- database ----

/// Merges reads into the account's history, unless the reader turned recommendations off.
async fn save_reads(pool: &PgPool, user_id: i64, reads: &[Read]) -> Result<(), sqlx::Error> {
    if reads.is_empty() {
        return Ok(());
    }
    let ids: Vec<&str> = reads.iter().map(|r| r.0.as_str()).collect();
    let interest: Vec<f32> = reads.iter().map(|r| r.1).collect();
    let at: Vec<i64> = reads.iter().map(|r| r.2).collect();
    sqlx::query(
        "INSERT INTO user_reads AS r (user_id, story_id, interest, last_read_at)
         SELECT u.id, x.story_id, x.interest, to_timestamp(x.at)
           FROM users u, unnest($2::text[], $3::real[], $4::bigint[]) AS x (story_id, interest, at)
          WHERE u.id = $1 AND u.personalize
            AND to_timestamp(x.at) > COALESCE(u.reads_cleared_at, '-infinity')
         ON CONFLICT (user_id, story_id) DO UPDATE
           SET interest = GREATEST(r.interest, EXCLUDED.interest),
               last_read_at = GREATEST(r.last_read_at, EXCLUDED.last_read_at)",
    )
    .bind(user_id)
    .bind(ids)
    .bind(interest)
    .bind(at)
    .execute(pool)
    .await?;
    Ok(())
}

async fn load_reads(pool: &PgPool, user_id: i64) -> Result<Vec<Read>, sqlx::Error> {
    let rows: Vec<(String, f32, i64)> = sqlx::query_as(
        "SELECT story_id, interest, extract(epoch FROM last_read_at)::bigint
           FROM user_reads WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(a, b, c)| Read(a, b, c)).collect())
}

/// Forgets the history and refuses older reads that other devices may still send.
pub async fn clear_reads<'e, E>(db: E, user_id: i64) -> Result<(), sqlx::Error>
where
    E: sqlx::PgExecutor<'e>,
{
    sqlx::query(
        "WITH gone AS (DELETE FROM user_reads WHERE user_id = $1)
         UPDATE users SET reads_cleared_at = now() WHERE id = $1",
    )
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

/// Drops reads too old to influence anything.
pub async fn cleanup(pool: &PgPool) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query(
            "DELETE FROM user_reads WHERE last_read_at < now() - make_interval(days => $1)",
        )
        .bind(HISTORY_DAYS as i32)
        .execute(pool)
        .await?
        .rows_affected(),
    )
}

// ---- handlers ----

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/recommend", post(recommend))
        .route("/me/reads", post(post_reads).delete(delete_reads))
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Keeps known stories with sane values, one entry per story, and turns ages into times.
fn clean_reads(st: &AppState, raw: Vec<Read>, now: i64) -> ApiResult<Vec<Read>> {
    if raw.len() > MAX_READS {
        return Err(ApiError::BadRequest("too_many_reads"));
    }
    let mut seen = HashSet::new();
    Ok(raw
        .into_iter()
        .map(|r| {
            Read(
                r.0,
                r.1.clamp(0.0, MAX_INTEREST),
                now.saturating_sub(r.2.max(0)),
            )
        })
        .filter(|r| r.1 > 0.0 && r.2 > now - HISTORY_DAYS * 86_400)
        .filter(|r| st.stories.contains(&r.0) && seen.insert(r.0.clone()))
        .collect())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecommendBody {
    lang: String,
    current: Option<String>,
    limit: Option<usize>,
    /// History kept in this browser. Stored only for signed-in readers.
    #[serde(default)]
    reads: Vec<Read>,
}

fn story_json(m: &StoryMeta, lang: &str) -> Value {
    let en = lang == "en";
    let (title, url, desc) = if en {
        (&m.title_en, &m.url_en, &m.desc_en)
    } else {
        (&m.title_th, &m.url_th, &m.desc_th)
    };
    json!({
        "id": m.id, "title": title, "url": url, "desc": desc,
        "date": m.date, "minutes": m.minutes, "thumb": m.thumb,
    })
}

async fn recommend(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    body: Result<Json<RecommendBody>, JsonRejection>,
) -> ApiResult<Response> {
    require_same_origin(&st, &headers)?;
    limit(&st, &v)?;
    let Json(body) = body.map_err(body_error)?;
    let lang = match body.lang.as_str() {
        "th" => "th",
        "en" => "en",
        _ => return Err(ApiError::BadRequest("invalid_lang")),
    };
    let n = body.limit.unwrap_or(DEFAULT_LIMIT);
    if !(1..=MAX_LIMIT).contains(&n) {
        return Err(ApiError::BadRequest("invalid_limit"));
    }
    if let Some(c) = body.current.as_deref()
        && !(valid_id(c) && st.stories.contains(c))
    {
        return Err(ApiError::NotFound("unknown_story"));
    }
    let now = unix_now();
    let mut reads = clean_reads(&st, body.reads, now)?;
    let (user, cookie) = account::active_user(&st, &headers).await?;
    let on = user.as_ref().is_none_or(|u| u.personalize);
    if let Some(u) = &user {
        reads = if on {
            save_reads(&st.db, u.id, &reads).await?;
            load_reads(&st.db, u.id).await?
        } else {
            Vec::new()
        };
    }
    let popularity: HashMap<String, i64> =
        popular::get(&st, lang, Window::Days30, popular::MAX_LIMIT)
            .await?
            .into_iter()
            .map(|p| (p.story_id, p.score))
            .collect();
    let cat = st.stories.catalog();
    let picks = rank(
        &cat.stories,
        &cat.model,
        &Query {
            lang,
            now,
            reads: &reads,
            current: body.current.as_deref(),
            popularity: &popularity,
            limit: n,
        },
    );
    let items: Vec<Value> = picks
        .iter()
        .filter_map(|p| {
            let mut j = story_json(cat.stories.get(&p.id)?, lang);
            let because = p.because.as_ref().and_then(|b| cat.stories.get(b));
            j["because"] = because.map_or(Value::Null, |b| {
                // The read story may exist only in the other language.
                let l = if popular::available_in(b, lang) {
                    lang
                } else if lang == "en" {
                    "th"
                } else {
                    "en"
                };
                let b = story_json(b, l);
                json!({ "title": b["title"], "url": b["url"] })
            });
            Some(j)
        })
        .collect();
    let resp = Json(json!({ "on": on, "signed_in": user.is_some(), "items": items }));
    Ok(account::set_cookie(resp.into_response(), cookie))
}

fn limit(st: &AppState, v: &Visitor) -> ApiResult<()> {
    if st.limits.recommend.allow(&rate_keys(st, v)) {
        Ok(())
    } else {
        Err(ApiError::TooManyRequests)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadsBody {
    reads: Vec<Read>,
}

/// Saves reads as the reader leaves a story, so their other devices know about it.
async fn post_reads(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    body: Result<Json<ReadsBody>, JsonRejection>,
) -> ApiResult<Response> {
    require_same_origin(&st, &headers)?;
    limit(&st, &v)?;
    let (user, cookie) = account::active_user(&st, &headers).await?;
    let user = user.ok_or(ApiError::Unauthorized)?;
    let Json(body) = body.map_err(body_error)?;
    let reads = clean_reads(&st, body.reads, unix_now())?;
    save_reads(&st.db, user.id, &reads).await?;
    Ok(account::set_cookie(
        StatusCode::NO_CONTENT.into_response(),
        cookie,
    ))
}

async fn delete_reads(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    q: Result<axum::extract::Query<account::Shown>, QueryRejection>,
) -> ApiResult<StatusCode> {
    require_same_origin(&st, &headers)?;
    limit(&st, &v)?;
    let user = account::require_account(&st, &headers, q).await?;
    clear_reads(&st.db, user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_766_400_000;
    const DAY: i64 = 86_400;

    fn story(id: &str, title: &str, tags: &[&str]) -> StoryMeta {
        StoryMeta {
            id: id.into(),
            title_en: Some(title.into()),
            title_th: Some(title.into()),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            date: Some(NOW - 100 * DAY),
            ..Default::default()
        }
    }

    fn corpus() -> HashMap<String, StoryMeta> {
        [
            story("claude-a", "Claude Opus model release", &["claude", "llm"]),
            story(
                "claude-b",
                "Claude Sonnet model pricing",
                &["claude", "llm"],
            ),
            story("claude-c", "Claude Haiku model review", &["claude", "llm"]),
            story(
                "rust-a",
                "Rust web framework benchmark",
                &["rust", "backend"],
            ),
            story("rust-b", "Rust async backend guide", &["rust", "backend"]),
            story("npm", "Package manager benchmark", &["npm"]),
        ]
        .into_iter()
        .map(|m| (m.id.clone(), m))
        .collect()
    }

    fn run(reads: &[Read], current: Option<&str>, limit: usize) -> Vec<Pick> {
        let s = corpus();
        let m = Model::build(&s, None);
        rank(
            &s,
            &m,
            &Query {
                lang: "th",
                now: NOW,
                reads,
                current,
                popularity: &HashMap::new(),
                limit,
            },
        )
    }

    fn read(id: &str, interest: f32, days_ago: i64) -> Read {
        Read(id.into(), interest, NOW - days_ago * DAY)
    }

    #[test]
    fn similar_first_and_never_what_was_read() {
        let p = run(&[read("rust-a", 1.0, 1)], None, 10);
        assert_eq!(p[0].id, "rust-b");
        assert_eq!(p[0].because.as_deref(), Some("rust-a"));
        assert!(p.iter().all(|x| x.id != "rust-a"));
        assert_eq!(p.len(), 5);
    }

    #[test]
    fn recent_interest_wins_over_old_interest() {
        let p = run(
            &[read("rust-a", 1.0, 300), read("claude-a", 1.0, 1)],
            None,
            1,
        );
        assert!(p[0].id.starts_with("claude"));
        let p = run(
            &[read("rust-a", 1.0, 1), read("claude-a", 1.0, 300)],
            None,
            1,
        );
        assert_eq!(p[0].id, "rust-b");
    }

    #[test]
    fn current_story_leads_and_is_excluded() {
        let p = run(&[read("rust-a", 1.0, 1)], Some("claude-a"), 5);
        assert!(p[0].id.starts_with("claude"));
        assert!(p.iter().all(|x| x.id != "claude-a" && x.id != "rust-a"));
    }

    #[test]
    fn nothing_to_go_on_gives_nothing() {
        assert!(run(&[], None, 5).is_empty());
        assert_eq!(run(&[], Some("npm"), 5).len(), 5);
    }

    #[test]
    fn abandoned_story_can_return_but_not_first() {
        let p = run(
            &[read("claude-a", 1.0, 1), read("claude-b", 0.1, 1)],
            None,
            5,
        );
        assert_eq!(p[0].id, "claude-c");
        assert!(p.iter().any(|x| x.id == "claude-b"));
    }

    #[test]
    fn language_is_respected() {
        let mut s = corpus();
        s.get_mut("rust-b").unwrap().title_en = None;
        let m = Model::build(&s, None);
        let picks = rank(
            &s,
            &m,
            &Query {
                lang: "en",
                now: NOW,
                reads: &[read("rust-a", 1.0, 1)],
                current: None,
                popularity: &HashMap::new(),
                limit: 10,
            },
        );
        assert!(picks.iter().all(|p| p.id != "rust-b"));
    }

    #[test]
    fn extracts_article_text_only() {
        let t = article_text(
            "<nav>menu</nav><div class=\"prose wrap\"><p>Rust &amp; <b>Tokio</b></p></div></article><p>footer",
        )
        .unwrap();
        assert_eq!(words(&t).collect::<Vec<_>>(), ["rust", "tokio"]);
        assert!(article_text("<p>no body</p>").is_none());
    }

    #[test]
    fn words_are_normalized() {
        assert_eq!(
            words("AI Agents และ the GPT-5.5 class 2026").collect::<Vec<_>>(),
            ["ai", "agent", "gpt", "class"]
        );
    }
}
