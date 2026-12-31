//! Integration tests against a throwaway PostgreSQL.
//!
//! Requires `KUZOP_TEST_DATABASE_URL` pointing at a disposable server (admin database,
//! e.g. `postgres://postgres:pw@kuzop-test-pg:5432/postgres`). Each test creates its
//! own database. Never point this at a real database.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderValue, Request, StatusCode, header};
use http_body_util::BodyExt;
use kuzop_api::mailer::OutgoingEmail;
use kuzop_api::{AppState, Config, Mailer, StoryStore, db, newsletter, routes};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

const BROWSER_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0 Safari/537.36";
const OTHER_UA: &str =
    "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148";
const ORIGIN: &str = "https://kuzop.com";

fn admin_url() -> String {
    std::env::var("KUZOP_TEST_DATABASE_URL")
        .expect("KUZOP_TEST_DATABASE_URL must point at a throwaway PostgreSQL server")
}

async fn fresh_db() -> (PgPool, String) {
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect(&admin_url())
        .await
        .expect("connect admin db");
    let name = format!(
        "kuzop_t_{}",
        hex::encode(kuzop_api::crypto::random_bytes::<6>())
    );
    // `name` is a fixed prefix plus hex digits, so it is safe to interpolate.
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name}")))
        .execute(&admin)
        .await
        .expect("create db");
    admin.close().await;
    let base = admin_url();
    let idx = base.rfind('/').expect("db url has a path");
    let url = format!("{}/{}", &base[..idx], name);
    let pool = db::connect(&url).await.expect("connect test db");
    db::migrate(&pool).await.expect("migrate");
    (pool, url)
}

fn config(url: &str, extra: &[(&str, &str)]) -> Config {
    // The first entry of a name wins, so `extra` overrides the defaults.
    let mut vars: Vec<(String, String)> = extra
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    vars.extend([
        ("DATABASE_URL".into(), url.into()),
        (
            "HASH_SALT_SECRET".into(),
            "test-secret-test-secret-test-secret-0001".into(),
        ),
        ("STORIES_FILE".into(), "/nonexistent".into()),
        ("SITE_URL".into(), "https://kuzop.com".into()),
    ]);
    Config::from_lookup(
        move |k| vars.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()),
        |_| Err(std::io::Error::other("no files in tests")),
    )
    .expect("valid test config")
}

struct Ctx {
    app: Router,
    pool: PgPool,
    state: AppState,
    outbox: Option<Arc<Mutex<Vec<OutgoingEmail>>>>,
}

async fn setup_with(extra: &[(&str, &str)], capture_mail: bool) -> Ctx {
    let (pool, url) = fresh_db().await;
    let cfg = config(&url, extra);
    let stories = StoryStore::from_ids(["story-a", "story-b", "story-c", "story-d"]);
    let (mailer, outbox) = if capture_mail {
        let ob = Arc::new(Mutex::new(Vec::new()));
        (Mailer::Memory(ob.clone()), Some(ob))
    } else {
        (Mailer::Disabled, None)
    };
    let state = AppState::new(pool.clone(), cfg, stories, mailer);
    Ctx {
        app: routes::router(state.clone()),
        pool,
        state,
        outbox,
    }
}

async fn setup() -> Ctx {
    setup_with(&[], false).await
}

struct Req {
    method: &'static str,
    uri: String,
    peer: &'static str,
    headers: Vec<(&'static str, String)>,
    body: Option<String>,
}

impl Req {
    fn new(method: &'static str, uri: impl Into<String>) -> Self {
        Req {
            method,
            uri: uri.into(),
            peer: "203.0.113.7:5555",
            headers: vec![("user-agent", BROWSER_UA.into())],
            body: None,
        }
    }
    fn post(uri: impl Into<String>) -> Self {
        Self::new("POST", uri).header("origin", ORIGIN)
    }
    fn header(mut self, k: &'static str, v: impl Into<String>) -> Self {
        self.headers.retain(|(n, _)| *n != k);
        self.headers.push((k, v.into()));
        self
    }
    fn without(mut self, k: &'static str) -> Self {
        self.headers.retain(|(n, _)| *n != k);
        self
    }
    fn peer(mut self, p: &'static str) -> Self {
        self.peer = p;
        self
    }
    fn json(mut self, v: Value) -> Self {
        self.body = Some(v.to_string());
        self.header("content-type", "application/json")
    }
}

struct Resp {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Value,
}

async fn call(app: &Router, r: Req) -> Resp {
    let mut b = Request::builder().method(r.method).uri(&r.uri);
    for (k, v) in &r.headers {
        // Bytes: browsers may send values outside ASCII.
        b = b.header(*k, HeaderValue::from_bytes(v.as_bytes()).expect("header"));
    }
    let mut req = b
        .body(r.body.map(Body::from).unwrap_or_else(Body::empty))
        .expect("request");
    let peer: SocketAddr = r.peer.parse().expect("peer addr");
    req.extensions_mut().insert(ConnectInfo(peer));
    let resp = app.clone().oneshot(req).await.expect("infallible");
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into()))
    };
    Resp {
        status,
        headers,
        body,
    }
}

fn location(r: &Resp) -> &str {
    r.headers
        .get(header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
}

#[tokio::test]
async fn health_reports_db() {
    let c = setup().await;
    let r = call(&c.app, Req::new("GET", "/api/health")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, json!({"ok": true, "db": true}));
    assert!(r.headers.contains_key("x-request-id"));
    assert_eq!(r.headers[header::CACHE_CONTROL], "no-store");
}

#[tokio::test]
async fn views_are_deduplicated_per_visitor() {
    let c = setup().await;
    let r = call(&c.app, Req::post("/api/views/story-a")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, json!({"views": 1, "claps": 0}));
    let r = call(&c.app, Req::post("/api/views/story-a")).await;
    assert_eq!(
        r.body,
        json!({"views": 1, "claps": 0}),
        "same visitor same day counts once"
    );
    let r = call(
        &c.app,
        Req::post("/api/views/story-a").header("user-agent", OTHER_UA),
    )
    .await;
    assert_eq!(
        r.body,
        json!({"views": 2, "claps": 0}),
        "different UA is a different visitor"
    );
    let r = call(
        &c.app,
        Req::post("/api/views/story-a").peer("198.51.100.9:1"),
    )
    .await;
    assert_eq!(
        r.body,
        json!({"views": 3, "claps": 0}),
        "different IP is a different visitor"
    );
    let r = call(
        &c.app,
        Req::post("/api/views/story-a").header("user-agent", "curl/8.5.0"),
    )
    .await;
    assert_eq!(
        r.body,
        json!({"views": 3, "claps": 0}),
        "bots are not counted"
    );
    let r = call(&c.app, Req::post("/api/views/story-b")).await;
    assert_eq!(
        r.body,
        json!({"views": 1, "claps": 0}),
        "dedupe is per story"
    );

    // No raw IP is stored anywhere: dedupe rows hold 32-byte hashes only.
    let rows: Vec<(String, Vec<u8>)> =
        sqlx::query_as("SELECT story_id, visitor_hash FROM view_dedupe")
            .fetch_all(&c.pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|(_, h)| h.len() == 32));
}

#[tokio::test]
async fn trusted_proxy_headers_only_from_trusted_peers() {
    let c = setup_with(&[("TRUSTED_PROXY", "10.0.0.0/8")], false).await;
    let via_proxy = |ip: &'static str| {
        Req::post("/api/views/story-a")
            .peer("10.0.0.5:4000")
            .header("cf-connecting-ip", ip)
    };
    assert_eq!(
        call(&c.app, via_proxy("1.1.1.1")).await.body,
        json!({"views": 1, "claps": 0})
    );
    assert_eq!(
        call(&c.app, via_proxy("1.1.1.1")).await.body,
        json!({"views": 1, "claps": 0})
    );
    assert_eq!(
        call(&c.app, via_proxy("2.2.2.2")).await.body,
        json!({"views": 2, "claps": 0})
    );
    // An untrusted peer cannot fake distinct visitors with forwarding headers.
    let spoof = |ip: &'static str| {
        Req::post("/api/views/story-a")
            .peer("203.0.113.50:1")
            .header("cf-connecting-ip", ip)
            .header("x-forwarded-for", ip)
    };
    assert_eq!(
        call(&c.app, spoof("3.3.3.3")).await.body,
        json!({"views": 3, "claps": 0})
    );
    assert_eq!(
        call(&c.app, spoof("4.4.4.4")).await.body,
        json!({"views": 3, "claps": 0})
    );
}

#[tokio::test]
async fn unknown_story_is_404() {
    let c = setup().await;
    for uri in [
        "/api/views/nope",
        "/api/views/story-a.json",
        "/api/views/%2e%2e",
    ] {
        let r = call(&c.app, Req::post(uri)).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(r.body["error"], "unknown_story");
    }
    let r = call(
        &c.app,
        Req::post("/api/claps/nope").json(json!({"count": 1})),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&c.app, Req::new("GET", "/api/does-not-exist")).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM story_stats")
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "unknown ids never reach the database");
}

#[tokio::test]
async fn cross_origin_writes_are_rejected() {
    let c = setup().await;
    let cases = [
        Req::post("/api/views/story-a").header("origin", "https://evil.example"),
        Req::post("/api/views/story-a").without("origin"),
        Req::post("/api/views/story-a")
            .without("origin")
            .header("sec-fetch-site", "cross-site"),
        Req::post("/api/claps/story-a")
            .header("origin", "null")
            .json(json!({"count": 1})),
        Req::post("/api/newsletter/subscribe")
            .header("origin", "https://kuzop.com.evil.example")
            .json(json!({"email": "a@example.com", "lang": "th"})),
    ];
    for req in cases {
        let uri = req.uri.clone();
        let r = call(&c.app, req).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{uri}");
        assert_eq!(r.body["error"], "cross_origin_rejected");
    }
    // Loopback pages have no business with the real site.
    let r = call(
        &c.app,
        Req::post("/api/views/story-a").header("origin", "http://127.0.0.1:1111"),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let dev = setup_with(&[("SITE_URL", "http://127.0.0.1:1111")], false).await;
    let r = call(
        &dev.app,
        Req::post("/api/views/story-a").header("origin", "http://127.0.0.1:3000"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    // Allowed: exact site origin or same-origin fetch metadata.
    for req in [
        Req::post("/api/views/story-a"),
        Req::post("/api/views/story-a")
            .without("origin")
            .header("sec-fetch-site", "same-origin"),
    ] {
        assert_eq!(call(&c.app, req).await.status, StatusCode::OK);
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM subscribers")
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn claps_are_capped_at_50_per_visitor() {
    let c = setup().await;
    let clap = |n: i64| Req::post("/api/claps/story-a").json(json!({"count": n}));
    for i in 1..=5 {
        let r = call(&c.app, clap(10)).await;
        assert_eq!(r.status, StatusCode::OK);
        assert_eq!(r.body["claps"], 10 * i);
        assert_eq!(r.body["mine"], 10 * i);
    }
    let r = call(&c.app, clap(10)).await;
    assert_eq!(
        r.body,
        json!({"views": 0, "claps": 50, "mine": 50, "added": 0, "max": 50})
    );
    let r = call(&c.app, clap(3).header("user-agent", OTHER_UA)).await;
    assert_eq!(
        r.body,
        json!({"views": 0, "claps": 53, "mine": 3, "added": 3, "max": 50})
    );

    for bad in [
        json!({"count": 0}),
        json!({"count": 11}),
        json!({"count": "5"}),
        json!({}),
    ] {
        let r = call(&c.app, Req::post("/api/claps/story-a").json(bad.clone())).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{bad}");
    }
    let r = call(
        &c.app,
        Req::post("/api/claps/story-a")
            .header("content-type", "application/json")
            .header("x-dummy", "1")
            .json(json!(null)),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    let mut raw = Req::post("/api/claps/story-a").header("content-type", "application/json");
    raw.body = Some("{not json".into());
    assert_eq!(call(&c.app, raw).await.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn concurrent_claps_never_exceed_cap() {
    let c = setup().await;
    let mut set = tokio::task::JoinSet::new();
    for _ in 0..20 {
        let app = c.app.clone();
        set.spawn(async move {
            call(
                &app,
                Req::post("/api/claps/story-b").json(json!({"count": 10})),
            )
            .await
        });
    }
    let mut added = 0;
    while let Some(r) = set.join_next().await {
        let r = r.unwrap();
        assert_eq!(r.status, StatusCode::OK);
        added += r.body["added"].as_i64().unwrap();
    }
    assert_eq!(added, 50);
    let (views, claps) = db::story_totals(&c.pool, "story-b").await.unwrap();
    assert_eq!((views, claps), (0, 50));
}

#[tokio::test]
async fn stats_returns_known_ids_with_cache_header() {
    let c = setup().await;
    call(&c.app, Req::post("/api/views/story-a")).await;
    call(
        &c.app,
        Req::post("/api/claps/story-a").json(json!({"count": 7})),
    )
    .await;
    let r = call(
        &c.app,
        Req::new("GET", "/api/stats?ids=story-a,story-b,unknown,story-a"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        r.body,
        json!({"story-a": {"views": 1, "claps": 7}, "story-b": {"views": 0, "claps": 0}})
    );
    assert_eq!(
        r.headers[header::CACHE_CONTROL],
        "public, max-age=10, stale-while-revalidate=60"
    );

    let many: Vec<String> = (0..51).map(|i| format!("id{i}")).collect();
    let r = call(
        &c.app,
        Req::new("GET", format!("/api/stats?ids={}", many.join(","))),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.body["error"], "too_many_ids");
    let r = call(&c.app, Req::new("GET", "/api/stats")).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn subscribe_with_email_disabled_is_generic_and_pending() {
    let c = setup().await;
    let sub = |email: &str, lang: &str| {
        Req::post("/api/newsletter/subscribe").json(json!({"email": email, "lang": lang}))
    };
    let first = call(&c.app, sub("Reader@Example.com", "en")).await;
    assert_eq!(first.status, StatusCode::ACCEPTED);
    let again = call(
        &c.app,
        sub("reader@example.COM", "th").header("user-agent", OTHER_UA),
    )
    .await;
    assert_eq!(again.status, StatusCode::ACCEPTED);
    assert_eq!(first.body, again.body, "no account enumeration");

    let rows: Vec<(String, String, String, Option<Vec<u8>>)> =
        sqlx::query_as("SELECT email_norm, lang, status, confirm_token_hash FROM subscribers")
            .fetch_all(&c.pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "reader@example.com");
    assert_eq!(
        rows[0].1, "en",
        "re-subscribe within cooldown does not change anything"
    );
    assert_eq!(rows[0].2, "pending");
    assert_eq!(
        rows[0].3.as_ref().map(Vec::len),
        Some(32),
        "only a token hash is stored"
    );

    for bad in [
        json!({"email": "nope"}),
        json!({"email": "a@b.co", "lang": "fr"}),
        json!({}),
    ] {
        let r = call(
            &c.app,
            Req::post("/api/newsletter/subscribe").json(bad.clone()),
        )
        .await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{bad}");
    }
}

async fn wait_for_mail(outbox: &Arc<Mutex<Vec<OutgoingEmail>>>, n: usize) -> Vec<OutgoingEmail> {
    for _ in 0..100 {
        {
            let v = outbox.lock().unwrap();
            if v.len() >= n {
                return v.clone();
            }
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("expected {n} emails");
}

fn extract_path(text: &str, marker: &str) -> String {
    let start = text.find(marker).expect("marker present");
    let rest = &text[start..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '>')
        .unwrap_or(rest.len());
    let url = &rest[..end];
    url.strip_prefix("https://kuzop.com")
        .unwrap_or(url)
        .to_string()
}

#[tokio::test]
async fn subscribe_confirm_newsletter_unsubscribe_flow() {
    let c = setup_with(&[("NEWSLETTER_AUTOSEND", "true")], true).await;
    let outbox = c.outbox.clone().unwrap();

    let r = call(
        &c.app,
        Req::post("/api/newsletter/subscribe")
            .json(json!({"email": "en@example.com", "lang": "en"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let r = call(
        &c.app,
        Req::post("/api/newsletter/subscribe")
            .header("user-agent", OTHER_UA)
            .json(json!({"email": "th@example.com"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let mails = wait_for_mail(&outbox, 2).await;
    let en_mail = mails.iter().find(|m| m.to == "en@example.com").unwrap();
    let th_mail = mails.iter().find(|m| m.to == "th@example.com").unwrap();
    assert!(en_mail.subject.starts_with("Confirm"));

    // Bad token -> invalid page; nothing confirmed.
    let r = call(
        &c.app,
        Req::new("GET", "/api/newsletter/confirm?token=bogus"),
    )
    .await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(location(&r), "/newsletter/invalid/");

    let en_confirm = extract_path(&en_mail.text, "https://kuzop.com/api/newsletter/confirm?");
    let r = call(&c.app, Req::new("GET", en_confirm.clone())).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(location(&r), "/en/newsletter/confirmed/");
    // A second click (or a mail scanner pre-fetch) still lands on the confirmed page.
    let r = call(&c.app, Req::new("GET", en_confirm)).await;
    assert_eq!(location(&r), "/en/newsletter/confirmed/");
    let th_confirm = extract_path(&th_mail.text, "https://kuzop.com/api/newsletter/confirm?");
    let r = call(&c.app, Req::new("GET", th_confirm)).await;
    assert_eq!(location(&r), "/newsletter/confirmed/");

    // Newsletter: dry run sends nothing.
    let story = c.state.stories.get("story-a").unwrap();
    let s = newsletter::send(
        &c.pool,
        &c.state.cfg,
        &c.state.mailer,
        &story,
        true,
        Duration::ZERO,
    )
    .await
    .unwrap();
    assert_eq!((s.recipients, s.th, s.en, s.sent), (2, 1, 1, 0));
    assert_eq!(outbox.lock().unwrap().len(), 2);

    let s = newsletter::send(
        &c.pool,
        &c.state.cfg,
        &c.state.mailer,
        &story,
        false,
        Duration::ZERO,
    )
    .await
    .unwrap();
    assert_eq!((s.sent, s.failed), (2, 0));
    let mails = wait_for_mail(&outbox, 4).await;
    let en_news = mails[2..]
        .iter()
        .find(|m| m.to == "en@example.com")
        .unwrap()
        .clone();
    let th_news = mails[2..]
        .iter()
        .find(|m| m.to == "th@example.com")
        .unwrap()
        .clone();
    assert!(en_news.text.contains("https://kuzop.com/en/posts/story-a/"));
    assert!(th_news.text.contains("https://kuzop.com/posts/story-a/"));
    let lu = en_news
        .headers
        .iter()
        .find(|(k, _)| k == "List-Unsubscribe")
        .map(|(_, v)| v.clone())
        .unwrap();
    assert!(
        en_news
            .headers
            .iter()
            .any(|(k, v)| k == "List-Unsubscribe-Post" && v == "List-Unsubscribe=One-Click")
    );
    assert_eq!(
        en_news
            .idempotency_key
            .as_deref()
            .map(|k| k.starts_with("newsletter-story-a-")),
        Some(true)
    );

    // Re-running does not email anyone twice.
    let s = newsletter::send(
        &c.pool,
        &c.state.cfg,
        &c.state.mailer,
        &story,
        false,
        Duration::ZERO,
    )
    .await
    .unwrap();
    assert_eq!((s.recipients, s.sent), (0, 0));

    // A forged unsubscribe token is rejected.
    let forged = kuzop_api::crypto::make_unsubscribe_token(b"wrong-secret", 1, &[0u8; 16]);
    let r = call(
        &c.app,
        Req::new("GET", format!("/api/newsletter/unsubscribe?token={forged}")),
    )
    .await;
    assert_eq!(location(&r), "/newsletter/invalid/");

    // GET unsubscribe from the List-Unsubscribe URL.
    let en_unsub = extract_path(
        lu.trim_start_matches('<').trim_end_matches('>'),
        "https://kuzop.com/api/newsletter/unsubscribe?",
    );
    let r = call(&c.app, Req::new("GET", en_unsub)).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(location(&r), "/en/newsletter/unsubscribed/");

    // RFC 8058 one-click POST from a mail provider (no Origin header) for the Thai subscriber.
    let th_unsub = extract_path(
        &th_news.text,
        "https://kuzop.com/api/newsletter/unsubscribe?",
    );
    let mut post =
        Req::new("POST", th_unsub).header("content-type", "application/x-www-form-urlencoded");
    post.body = Some("List-Unsubscribe=One-Click".into());
    let r = call(&c.app, post).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(location(&r), "/newsletter/unsubscribed/");

    let statuses: Vec<String> = sqlx::query_scalar("SELECT status FROM subscribers ORDER BY id")
        .fetch_all(&c.pool)
        .await
        .unwrap();
    assert_eq!(statuses, vec!["unsubscribed", "unsubscribed"]);

    // Nobody is left to receive the next story.
    let story_b = c.state.stories.get("story-b").unwrap();
    let s = newsletter::send(
        &c.pool,
        &c.state.cfg,
        &c.state.mailer,
        &story_b,
        true,
        Duration::ZERO,
    )
    .await
    .unwrap();
    assert_eq!(s.recipients, 0);
}

#[tokio::test]
async fn rate_limits_return_429() {
    let c = setup().await;
    for i in 0..60 {
        let r = call(&c.app, Req::post("/api/views/story-a")).await;
        assert_eq!(r.status, StatusCode::OK, "request {i}");
    }
    let r = call(&c.app, Req::post("/api/views/story-a")).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(r.body["error"], "rate_limited");
    assert_eq!(r.headers[header::RETRY_AFTER], "60");
    // Another visitor is unaffected.
    let r = call(
        &c.app,
        Req::post("/api/views/story-a").header("user-agent", OTHER_UA),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);

    for i in 0..5 {
        let r = call(
            &c.app,
            Req::post("/api/newsletter/subscribe")
                .json(json!({"email": format!("u{i}@example.com")})),
        )
        .await;
        assert_eq!(r.status, StatusCode::ACCEPTED);
    }
    let r = call(
        &c.app,
        Req::post("/api/newsletter/subscribe").json(json!({"email": "u9@example.com"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn ip_bucket_limits_many_visitors_behind_one_ip() {
    let c = setup().await;
    // claps: 30/min per visitor, 120/min per IP. 5 UAs x 30 = 150 > 120.
    let mut ok = 0;
    let mut limited = 0;
    for v in 0..5 {
        for _ in 0..30 {
            let r = call(
                &c.app,
                Req::post("/api/claps/story-a")
                    .header("user-agent", format!("{BROWSER_UA} v{v}"))
                    .json(json!({"count": 1})),
            )
            .await;
            match r.status {
                StatusCode::OK => ok += 1,
                StatusCode::TOO_MANY_REQUESTS => limited += 1,
                s => panic!("unexpected {s}"),
            }
        }
    }
    assert_eq!(ok, 120);
    assert_eq!(limited, 30);
}

#[tokio::test]
async fn body_size_is_limited() {
    let c = setup().await;
    let big = "x".repeat(10 * 1024);
    let r = call(
        &c.app,
        Req::post("/api/newsletter/subscribe").json(json!({"email": big})),
    )
    .await;
    assert_eq!(r.status, StatusCode::PAYLOAD_TOO_LARGE);
    let body = json!({"email": big}).to_string();
    let r = call(
        &c.app,
        Req::post("/api/newsletter/subscribe")
            .json(json!({}))
            .header("content-length", body.len().to_string()),
    )
    .await;
    // Rejected from the Content-Length header alone, before the body is read.
    assert_eq!(r.status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn posts_return_both_totals() {
    let c = setup().await;
    let r = call(
        &c.app,
        Req::post("/api/claps/story-a").json(json!({"count": 4})),
    )
    .await;
    assert_eq!(
        r.body,
        json!({"views": 0, "claps": 4, "mine": 4, "added": 4, "max": 50})
    );
    let r = call(&c.app, Req::post("/api/views/story-a")).await;
    assert_eq!(r.body, json!({"views": 1, "claps": 4}));
    let r = call(
        &c.app,
        Req::post("/api/claps/story-a").json(json!({"count": 1})),
    )
    .await;
    assert_eq!(r.body["views"], 1);
    assert_eq!(r.body["claps"], 5);
    // Daily aggregate row for today mirrors the lifetime totals.
    let row: (i64, i64, i64) = sqlx::query_as(
        "SELECT views, claps, clappers FROM story_daily
          WHERE story_id = 'story-a' AND day = (now() AT TIME ZONE 'UTC')::date",
    )
    .fetch_one(&c.pool)
    .await
    .unwrap();
    assert_eq!(
        row,
        (1, 5, 1),
        "a visitor's second clap is not a new clapper"
    );
}

fn ua(n: usize) -> String {
    format!("{BROWSER_UA} reader-{n}")
}

#[tokio::test]
async fn popular_ranks_and_falls_back_to_empty() {
    let c = setup().await;
    let get = |q: &str| Req::new("GET", format!("/api/stats/popular{q}"));

    // Sparse: only two stories with activity -> [] (client shows latest).
    call(&c.app, Req::post("/api/views/story-a")).await;
    call(&c.app, Req::post("/api/views/story-b")).await;
    let r = call(&c.app, get("?lang=th&window=7d&limit=5")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, json!([]));
    assert_eq!(r.headers[header::CACHE_CONTROL], "public, max-age=60");

    // story-c: 3 views. story-b: 1 view + 1 clapper (score 6). story-a: 1 view.
    for n in 0..3 {
        call(
            &c.app,
            Req::post("/api/views/story-c").header("user-agent", ua(n)),
        )
        .await;
    }
    call(
        &c.app,
        Req::post("/api/claps/story-b")
            .header("user-agent", ua(9))
            .json(json!({"count": 10})),
    )
    .await;
    // Different parameters are a separate cache entry, so this is fresh.
    let r = call(&c.app, get("?lang=en&window=30d&limit=10")).await;
    assert_eq!(
        r.body,
        json!([
            {"storyId": "story-b", "views": 1, "claps": 10, "score": 6},
            {"storyId": "story-c", "views": 3, "claps": 0, "score": 3},
            {"storyId": "story-a", "views": 1, "claps": 0, "score": 1}
        ])
    );
    let r = call(&c.app, get("?window=all&limit=2")).await;
    assert_eq!(r.body.as_array().unwrap().len(), 2);
    assert_eq!(r.body[0]["storyId"], "story-b");

    // The first query is still served from the 60 s cache.
    let r = call(&c.app, get("?lang=th&window=7d&limit=5")).await;
    assert_eq!(r.body, json!([]));

    for bad in [
        "?lang=fr",
        "?window=1y",
        "?limit=0",
        "?limit=51",
        "?limit=x",
    ] {
        let r = call(&c.app, get(bad)).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{bad}");
    }
}

#[tokio::test]
async fn migration_0002_backfills_existing_counts() {
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect(&admin_url())
        .await
        .unwrap();
    let name = format!(
        "kuzop_t_{}",
        hex::encode(kuzop_api::crypto::random_bytes::<6>())
    );
    // `name` is a fixed prefix plus hex digits, so it is safe to interpolate.
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name}")))
        .execute(&admin)
        .await
        .unwrap();
    let base = admin_url();
    let url = format!("{}/{}", &base[..base.rfind('/').unwrap()], name);
    let pool = PgPoolOptions::new().connect(&url).await.unwrap();
    sqlx::raw_sql(include_str!("../migrations/0001_init.sql"))
        .execute(&pool)
        .await
        .unwrap();
    sqlx::raw_sql(
        "INSERT INTO story_stats (story_id, views, claps) VALUES ('story-a', 7, 12);
         INSERT INTO clap_visitors (story_id, visitor_hash, claps)
           VALUES ('story-a', decode(repeat('01', 32), 'hex'), 10),
                  ('story-a', decode(repeat('02', 32), 'hex'), 2),
                  ('story-a', decode(repeat('03', 32), 'hex'), 0);",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::raw_sql(include_str!("../migrations/0002_popular_and_digest.sql"))
        .execute(&pool)
        .await
        .unwrap();
    let clappers: i64 = sqlx::query_scalar("SELECT clappers FROM story_stats")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(clappers, 2);
    let daily: (i64, i64, i64) =
        sqlx::query_as("SELECT views, claps, clappers FROM story_daily WHERE story_id = 'story-a'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(daily, (7, 12, 2));
}

#[tokio::test]
async fn send_newsletter_requires_autosend() {
    let c = setup().await;
    let story = c.state.stories.get("story-a").unwrap();
    let mailer = Mailer::Memory(Arc::new(Mutex::new(Vec::new())));
    let err = newsletter::send(
        &c.pool,
        &c.state.cfg,
        &mailer,
        &story,
        false,
        Duration::ZERO,
    )
    .await
    .unwrap_err();
    assert!(err.contains("NEWSLETTER_AUTOSEND"), "{err}");
}

#[tokio::test]
async fn newsletter_skips_languages_the_story_does_not_exist_in() {
    let c = setup_with(&[("NEWSLETTER_AUTOSEND", "true")], false).await;
    confirmed_subscriber(&c.pool, "th@example.com", "th").await;
    confirmed_subscriber(&c.pool, "en@example.com", "en").await;
    let story = kuzop_api::stories::StoryMeta {
        id: "thai-only".into(),
        title_th: Some("เรื่องภาษาไทย".into()),
        url_th: Some("/posts/thai-only/".into()),
        ..Default::default()
    };
    let outbox = Arc::new(Mutex::new(Vec::new()));
    let mailer = Mailer::Memory(outbox.clone());
    let send = async |dry_run| {
        newsletter::send(
            &c.pool,
            &c.state.cfg,
            &mailer,
            &story,
            dry_run,
            Duration::ZERO,
        )
        .await
        .unwrap()
    };
    let s = send(true).await;
    assert_eq!((s.recipients, s.th, s.en), (1, 1, 0));
    let s = send(false).await;
    assert_eq!((s.recipients, s.sent, s.failed), (1, 1, 0));
    {
        let mails = outbox.lock().unwrap();
        assert_eq!(mails.len(), 1);
        assert_eq!(mails[0].to, "th@example.com");
    }
    // Not marked as sent, so the English version can still be sent to them.
    let pending = db::pending_recipients(&c.pool, std::slice::from_ref(&story.id), &[], &[])
        .await
        .unwrap();
    assert_eq!(
        pending
            .iter()
            .map(|r| r.0.lang.as_str())
            .collect::<Vec<_>>(),
        ["en"]
    );
}

type MockSeen = Arc<Mutex<Vec<Value>>>;

async fn resend_mock() -> (String, MockSeen) {
    use axum::routing::post;
    let seen: MockSeen = Arc::new(Mutex::new(Vec::new()));
    let s2 = seen.clone();
    let app = Router::new().route(
        "/emails",
        post(move |body: String| {
            let seen = s2.clone();
            async move {
                seen.lock()
                    .unwrap()
                    .push(serde_json::from_str(&body).unwrap_or(Value::Null));
                "{\"id\":\"mock\"}"
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (format!("http://{addr}"), seen)
}

async fn confirmed_subscriber(pool: &PgPool, email: &str, lang: &str) {
    sqlx::query(
        "INSERT INTO subscribers (email, email_norm, lang, status, unsubscribe_nonce, confirmed_at)
         VALUES ($1, $1, $2, 'confirmed', $3, now())",
    )
    .bind(email)
    .bind(lang)
    .bind(&kuzop_api::crypto::random_bytes::<16>()[..])
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn digest_drafts_only_new_stories_and_sends_only_when_enabled() {
    let (pool, url) = fresh_db().await;
    let dir = std::env::temp_dir().join(format!(
        "kuzop-digest-{}",
        hex::encode(kuzop_api::crypto::random_bytes::<6>())
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("stories.json");
    std::fs::write(&file, r#"["old-1","old-2"]"#).unwrap();
    let store = StoryStore::load(&file).unwrap();
    let cfg_off = config(&url, &[]);

    // First sync makes the existing stories the baseline: nothing new.
    assert_eq!(
        newsletter::create_digest_draft(&pool, &cfg_off, &store, &[])
            .await
            .unwrap(),
        None
    );

    std::fs::write(
        &file,
        r#"{"stories":[
          {"id":"old-1"},{"id":"old-2"},
          {"id":"new-both","title":{"th":"เรื่องใหม่","en":"New story"},
           "url":{"th":"/posts/new-both/","en":"/en/posts/new-both/"}},
          {"id":"new-en","title":{"en":"English only"},"url":{"en":"/en/posts/new-en/"}}
        ]}"#,
    )
    .unwrap();
    store.reload().unwrap();
    let d = newsletter::create_digest_draft(&pool, &cfg_off, &store, &[])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(d.story_ids, ["new-both", "new-en"]);
    assert_eq!((d.th_stories, d.en_stories), (1, 2));
    let draft = db::get_draft(&pool, d.id).await.unwrap().unwrap();
    assert_eq!(draft.th.as_ref().unwrap().subject, "เรื่องใหม่");
    assert_eq!(
        draft.en.as_ref().unwrap().subject,
        "2 new articles on kuzop.com"
    );
    let preview = newsletter::preview_html(&cfg_off, &draft, "en").unwrap();
    assert!(preview.contains("token=PREVIEW"));
    assert!(preview.contains("https://kuzop.com/en/posts/new-en/"));
    assert!(!preview.contains("%%UNSUBSCRIBE_URL%%"));

    // A newer draft supersedes the unsent one; --include adds a baseline story.
    let d2 = newsletter::create_digest_draft(&pool, &cfg_off, &store, &["old-1".to_string()])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(d2.story_ids, ["new-both", "new-en", "old-1"]);
    assert_eq!(
        db::get_draft(&pool, d.id).await.unwrap().unwrap().status,
        "superseded"
    );
    assert!(
        newsletter::create_digest_draft(&pool, &cfg_off, &store, &["nope".to_string()])
            .await
            .is_err()
    );

    confirmed_subscriber(&pool, "th@example.com", "th").await;
    confirmed_subscriber(&pool, "en@example.com", "en").await;
    let (base, seen) = resend_mock().await;
    let mailer = Mailer::resend(
        "re_test_dummy".into(),
        "kuzop <newsletter@kuzop.com>".into(),
        base,
    )
    .unwrap();

    // Dry run (default) and NEWSLETTER_AUTOSEND=false never reach the provider.
    let s = newsletter::send_draft(
        &pool,
        &cfg_off,
        &mailer,
        &store,
        d2.id,
        true,
        Duration::ZERO,
    )
    .await
    .unwrap();
    assert_eq!((s.recipients, s.th, s.en, s.sent), (2, 1, 1, 0));
    let err = newsletter::send_draft(
        &pool,
        &cfg_off,
        &mailer,
        &store,
        d2.id,
        false,
        Duration::ZERO,
    )
    .await
    .unwrap_err();
    assert!(err.contains("NEWSLETTER_AUTOSEND"));
    assert!(
        newsletter::send_draft(&pool, &cfg_off, &mailer, &store, d.id, true, Duration::ZERO)
            .await
            .is_err(),
        "superseded drafts cannot be sent"
    );
    assert!(seen.lock().unwrap().is_empty());

    let cfg_on = config(&url, &[("NEWSLETTER_AUTOSEND", "true")]);
    let s = newsletter::send_draft(
        &pool,
        &cfg_on,
        &mailer,
        &store,
        d2.id,
        false,
        Duration::ZERO,
    )
    .await
    .unwrap();
    assert_eq!((s.sent, s.failed), (2, 0));
    let sent = seen.lock().unwrap().clone();
    assert_eq!(sent.len(), 2);
    for m in &sent {
        let lu = m["headers"]["List-Unsubscribe"].as_str().unwrap();
        assert!(lu.starts_with("<https://kuzop.com/api/newsletter/unsubscribe?token="));
        assert_eq!(
            m["headers"]["List-Unsubscribe-Post"],
            "List-Unsubscribe=One-Click"
        );
        let html = m["html"].as_str().unwrap();
        assert!(!html.contains("%%UNSUBSCRIBE_URL%%") && !html.contains("PREVIEW"));
    }
    let th = sent
        .iter()
        .find(|m| m["to"][0] == "th@example.com")
        .unwrap();
    assert!(
        th["text"]
            .as_str()
            .unwrap()
            .contains("https://kuzop.com/posts/new-both/")
    );
    assert!(!th["text"].as_str().unwrap().contains("new-en"));

    assert_eq!(
        db::get_draft(&pool, d2.id).await.unwrap().unwrap().status,
        "sent"
    );
    // Sent stories are no longer new; re-sending the same draft is refused.
    assert_eq!(
        newsletter::create_digest_draft(&pool, &cfg_off, &store, &[])
            .await
            .unwrap(),
        None
    );
    assert!(
        newsletter::send_draft(
            &pool,
            &cfg_on,
            &mailer,
            &store,
            d2.id,
            false,
            Duration::ZERO
        )
        .await
        .is_err()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---- accounts ----

const SESSION_COOKIE: &str = "__Host-kuzop_session";

/// `name=value` of the session cookie set by a response.
fn set_cookie(r: &Resp) -> String {
    let v = r.headers[header::SET_COOKIE].to_str().unwrap();
    v.split(';').next().unwrap().to_string()
}

fn last_code(outbox: &Mutex<Vec<OutgoingEmail>>) -> String {
    let mails = outbox.lock().unwrap();
    mails.last().unwrap().text.lines().nth(2).unwrap().into()
}

fn ask_code(email: &str) -> Req {
    Req::post("/api/auth/code").json(json!({"email": email, "lang": "en"}))
}

fn verify(email: &str, code: &str) -> Req {
    Req::post("/api/auth/verify").json(json!({"email": email, "code": code}))
}

async fn sign_in(c: &Ctx, email: &str) -> String {
    let r = call(&c.app, ask_code(email)).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{:?}", r.body);
    let r = call(
        &c.app,
        verify(email, &last_code(c.outbox.as_ref().unwrap())),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    set_cookie(&r)
}

/// The user object, without `ref` (see `account_ref`).
async fn me(c: &Ctx, cookie: &str) -> Value {
    let r = call(&c.app, Req::new("GET", "/api/me").header("cookie", cookie)).await;
    assert_eq!(r.status, StatusCode::OK);
    let mut user = r.body["user"].clone();
    if let Some(u) = user.as_object_mut() {
        u.remove("ref");
    }
    user
}

fn wrong(code: &str) -> &'static str {
    if code == "000000" { "000001" } else { "000000" }
}

#[tokio::test]
async fn sign_in_with_emailed_code() {
    let c = setup_with(&[], true).await;
    let r = call(&c.app, ask_code("Reader@Example.com")).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    assert_eq!(r.body, json!({"ok": true, "retry_after": 60}));
    let outbox = c.outbox.as_ref().unwrap();
    let code = last_code(outbox);
    assert!(outbox.lock().unwrap()[0].subject.starts_with(&code));

    // Asking again straight away sends nothing and keeps the first code valid.
    let r = call(&c.app, ask_code("reader@example.com")).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    assert_eq!(outbox.lock().unwrap().len(), 1);

    let r = call(&c.app, verify("reader@example.com", wrong(&code))).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.body, json!({"error": "invalid_code"}));
    let r = call(&c.app, verify("other@example.com", &code)).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST, "code is per address");

    let r = call(&c.app, verify("Reader@example.com", &code)).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.headers[header::CACHE_CONTROL], "no-store");
    let raw = r.headers[header::SET_COOKIE].to_str().unwrap().to_string();
    assert!(raw.starts_with(SESSION_COOKIE));
    for attr in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/"] {
        assert!(raw.contains(attr), "{raw}");
    }
    let cookie = set_cookie(&r);
    assert_eq!(
        me(&c, &cookie).await,
        json!({"email": "Reader@example.com", "display_name": null,
               "avatar_color": "clay", "newsletter": "off", "personalize": true, "owner": false, "owner": false})
    );

    let r = call(&c.app, verify("reader@example.com", &code)).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST, "single use");

    // The database holds neither the code nor the session token.
    let token = cookie.split_once('=').unwrap().1;
    let hash: Vec<u8> = sqlx::query_scalar("SELECT token_hash FROM sessions")
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert_eq!(hash, kuzop_api::crypto::token_hash(token));

    // Signing in again reuses the account and replaces this browser's session.
    call(&c.app, ask_code("READER@example.com")).await;
    let code = last_code(outbox);
    let r = call(
        &c.app,
        verify("reader@example.com", &code).header("cookie", cookie.clone()),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(me(&c, &cookie).await, Value::Null);
    let n: (i64, i64) =
        sqlx::query_as("SELECT (SELECT count(*) FROM users), (SELECT count(*) FROM sessions)")
            .fetch_one(&c.pool)
            .await
            .unwrap();
    assert_eq!(n, (1, 1));
}

#[tokio::test]
async fn login_code_limits() {
    let c = setup_with(&[], true).await;
    let outbox = c.outbox.as_ref().unwrap();
    call(&c.app, ask_code("a@example.com")).await;
    let code = last_code(outbox);
    for _ in 0..5 {
        let r = call(&c.app, verify("a@example.com", wrong(&code))).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST);
    }
    let r = call(&c.app, verify("a@example.com", &code)).await;
    assert_eq!(
        r.status,
        StatusCode::BAD_REQUEST,
        "the right code is refused after 5 wrong ones"
    );

    // Expired code.
    call(&c.app, ask_code("b@example.com")).await;
    sqlx::query("UPDATE login_codes SET expires_at = now() - interval '1 second'")
        .execute(&c.pool)
        .await
        .unwrap();
    let r = call(&c.app, verify("b@example.com", &last_code(outbox))).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);

    // Ten codes a day per address, then 429; a new day resets it.
    sqlx::query(
        "UPDATE login_codes SET sent_count = 10, sent_at = now() - interval '2 minutes'
          WHERE email_norm = 'b@example.com'",
    )
    .execute(&c.pool)
    .await
    .unwrap();
    let r = call(&c.app, ask_code("b@example.com")).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    sqlx::query("UPDATE login_codes SET window_started_at = now() - interval '25 hours'")
        .execute(&c.pool)
        .await
        .unwrap();
    let before = outbox.lock().unwrap().len();
    let r = call(&c.app, ask_code("b@example.com")).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    assert_eq!(outbox.lock().unwrap().len(), before + 1);
}

#[tokio::test]
async fn concurrent_guesses_cannot_exceed_the_attempt_limit() {
    let c = setup_with(&[], true).await;
    call(&c.app, ask_code("a@example.com")).await;
    let code = last_code(c.outbox.as_ref().unwrap());
    let peers = ["198.51.100.1:1", "198.51.100.2:1", "198.51.100.3:1"];
    let mut set = tokio::task::JoinSet::new();
    for peer in peers {
        for _ in 0..5 {
            let app = c.app.clone();
            let req = verify("a@example.com", wrong(&code)).peer(peer);
            set.spawn(async move { call(&app, req).await.status });
        }
    }
    while let Some(s) = set.join_next().await {
        assert_eq!(s.unwrap(), StatusCode::BAD_REQUEST);
    }
    let attempts: i32 = sqlx::query_scalar("SELECT attempts FROM login_codes")
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert_eq!(attempts, 5);
}

#[tokio::test]
async fn login_code_reports_email_failure_and_allows_retry() {
    let c = setup().await; // mailer disabled
    for _ in 0..2 {
        let r = call(&c.app, ask_code("a@example.com")).await;
        assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(r.body, json!({"error": "email_unavailable"}));
    }
}

/// A code is stored before its email goes out. Until the provider accepts the email nobody can
/// use it, so failed deliveries never add to the number of tries.
#[tokio::test]
async fn login_code_works_only_after_its_email_was_accepted() {
    let c = setup().await;
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    let open = gate.clone();
    let (mailer, seen) = provider(move |n| {
        let open = open.clone();
        async move {
            open.acquire().await.unwrap().forget();
            if n < 3 {
                StatusCode::INTERNAL_SERVER_ERROR
            } else {
                StatusCode::OK
            }
        }
    })
    .await;
    let mut state = c.state.clone();
    state.mailer = mailer;
    let app = routes::router(state);
    for round in 1..=3 {
        let ask = tokio::spawn({
            let app = app.clone();
            async move { call(&app, ask_code("a@example.com")).await.status }
        });
        while seen.lock().unwrap().len() < round {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        let text = seen.lock().unwrap()[round - 1]["text"]
            .as_str()
            .unwrap()
            .to_string();
        let digits = |w: &&str| w.len() == 6 && w.bytes().all(|b| b.is_ascii_digit());
        let code = text
            .split(|ch: char| !ch.is_ascii_alphanumeric())
            .find(digits)
            .unwrap()
            .to_string();
        let early = call(&app, verify("a@example.com", &code)).await;
        assert_eq!(early.status, StatusCode::BAD_REQUEST, "round {round}");
        gate.add_permits(1);
        let asked = ask.await.unwrap();
        let after = call(&app, verify("a@example.com", &code)).await;
        if round < 3 {
            assert_eq!(asked, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(after.status, StatusCode::BAD_REQUEST);
        } else {
            assert_eq!(asked, StatusCode::ACCEPTED);
            assert_eq!(after.status, StatusCode::OK);
        }
    }
}

#[tokio::test]
async fn profile_settings() {
    let c = setup_with(&[], true).await;
    let cookie = sign_in(&c, "a@example.com").await;
    let patch = |v: Value| {
        Req::new("PATCH", "/api/me")
            .header("origin", ORIGIN)
            .header("cookie", cookie.clone())
            .json(v)
    };
    let r = call(
        &c.app,
        patch(json!({"display_name": "  สมชาย <b> ", "avatar_color": "teal", "newsletter": "en"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let mut user = r.body["user"].clone();
    user.as_object_mut().unwrap().remove("ref");
    assert_eq!(
        user,
        json!({"email": "a@example.com", "display_name": "สมชาย <b>",
               "avatar_color": "teal", "newsletter": "en", "personalize": true, "owner": false})
    );
    let status: String = sqlx::query_scalar("SELECT status FROM subscribers")
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert_eq!(status, "confirmed");

    // Fields left out stay as they are; empty name clears.
    let r = call(&c.app, patch(json!({"newsletter": "off"}))).await;
    assert_eq!(r.body["user"]["display_name"], "สมชาย <b>");
    assert_eq!(r.body["user"]["newsletter"], "off");
    let r = call(&c.app, patch(json!({"display_name": ""}))).await;
    assert_eq!(r.body["user"]["display_name"], Value::Null);
    assert_eq!(r.body["user"]["avatar_color"], "teal");

    for bad in [
        json!({"display_name": "x".repeat(51)}),
        json!({"avatar_color": "red"}),
        json!({"newsletter": "fr"}),
        json!({"email": "b@example.com"}),
    ] {
        let r = call(&c.app, patch(bad.clone())).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{bad}");
    }
    let r = call(
        &c.app,
        patch(json!({"display_name": "x"})).header("origin", "https://evil.example"),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = call(
        &c.app,
        patch(json!({"display_name": "x"})).without("cookie"),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn sessions_expire_extend_and_sign_out() {
    let c = setup_with(&[], true).await;
    let one = sign_in(&c, "a@example.com").await;
    let two = sign_in(&c, "a@example.com").await;
    let other = sign_in(&c, "b@example.com").await;
    let logout = |cookie: &str, all: bool| {
        Req::post("/api/auth/logout")
            .header("cookie", cookie)
            .json(json!({"all": all}))
    };

    // Used again after a day: extended and the cookie re-issued.
    sqlx::query(
        "UPDATE sessions SET last_seen_at = now() - interval '2 days',
                             expires_at = now() + interval '5 days'",
    )
    .execute(&c.pool)
    .await
    .unwrap();
    let r = call(
        &c.app,
        Req::new("GET", "/api/me").header("cookie", one.clone()),
    )
    .await;
    assert_eq!(set_cookie(&r), one);
    let r = call(
        &c.app,
        Req::new("GET", "/api/me").header("cookie", one.clone()),
    )
    .await;
    assert!(!r.headers.contains_key(header::SET_COOKIE));

    let r = call(&c.app, logout(&one, false)).await;
    assert_eq!(set_cookie(&r), format!("{SESSION_COOKIE}="));
    assert_eq!(me(&c, &one).await, Value::Null);
    assert_ne!(me(&c, &two).await, Value::Null);

    let three = sign_in(&c, "a@example.com").await;
    call(&c.app, logout(&three, true)).await;
    assert_eq!(me(&c, &two).await, Value::Null);
    assert_ne!(
        me(&c, &other).await,
        Value::Null,
        "other accounts untouched"
    );

    sqlx::query("UPDATE sessions SET expires_at = now() - interval '1 second'")
        .execute(&c.pool)
        .await
        .unwrap();
    assert_eq!(me(&c, &other).await, Value::Null);
    assert_eq!(kuzop_api::account::cleanup(&c.pool).await.unwrap().0, 1);
}

#[tokio::test]
async fn delete_account() {
    let c = setup_with(&[], true).await;
    let cookie = sign_in(&c, "a@example.com").await;
    let keep = sign_in(&c, "b@example.com").await;
    for e in ["a@example.com", "b@example.com"] {
        confirmed_subscriber(&c.pool, e, "th").await;
    }
    assert_eq!(me(&c, &cookie).await["newsletter"], "th");
    let del = |email: &str| {
        Req::new("DELETE", "/api/me")
            .header("origin", ORIGIN)
            .header("cookie", cookie.clone())
            .json(json!({"email": email}))
    };
    let r = call(&c.app, del("b@example.com")).await;
    assert_eq!(r.body, json!({"error": "email_mismatch"}));
    let r = call(&c.app, del("A@example.com")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(me(&c, &cookie).await, Value::Null);
    assert_eq!(me(&c, &keep).await["newsletter"], "th");
    let left: Vec<String> = sqlx::query_scalar(
        "SELECT email_norm FROM users UNION ALL SELECT email_norm FROM subscribers",
    )
    .fetch_all(&c.pool)
    .await
    .unwrap();
    assert_eq!(left, ["b@example.com", "b@example.com"]);
}

// ---- recommendations ----

fn recommend(body: Value) -> Req {
    Req::post("/api/recommend").json(body)
}

fn item_ids(r: &Resp) -> Vec<String> {
    let items = r.body["items"].as_array().expect("items");
    items
        .iter()
        .map(|i| i["id"].as_str().unwrap().to_string())
        .collect()
}

async fn stored_reads(c: &Ctx) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM user_reads")
        .fetch_one(&c.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn recommend_anonymous_stores_nothing() {
    let c = setup().await;
    let r = call(&c.app, recommend(json!({"lang": "th"}))).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, json!({"on": true, "signed_in": false, "items": []}));

    let r = call(
        &c.app,
        recommend(json!({"lang": "th", "reads": [["story-a", 1.0, 0], ["gone", 1.0, 0]]})),
    )
    .await;
    assert_eq!(item_ids(&r), ["story-b", "story-c", "story-d"]);
    assert_eq!(stored_reads(&c).await, 0);
    assert_eq!(r.headers[header::CACHE_CONTROL], "no-store");

    let r = call(
        &c.app,
        recommend(json!({"lang": "en", "current": "story-b", "limit": 2})),
    )
    .await;
    assert_eq!(item_ids(&r), ["story-a", "story-c"]);

    let many: Vec<Value> = (0..201).map(|_| json!(["a", 1, 1])).collect();
    for (body, status) in [
        (json!({"lang": "fr"}), StatusCode::BAD_REQUEST),
        (json!({"lang": "th", "limit": 0}), StatusCode::BAD_REQUEST),
        (json!({"lang": "th", "limit": 13}), StatusCode::BAD_REQUEST),
        (
            json!({"lang": "th", "reads": many}),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({"lang": "th", "reads": [["a"]]}),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({"lang": "th", "current": "gone"}),
            StatusCode::NOT_FOUND,
        ),
    ] {
        let r = call(&c.app, recommend(body.clone())).await;
        assert_eq!(r.status, status, "{body}");
    }
    let r = call(
        &c.app,
        recommend(json!({"lang": "th"})).header("origin", "https://evil.example"),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = call(
        &c.app,
        Req::post("/api/me/reads").json(json!({"reads": []})),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn reading_history_follows_the_account() {
    let c = setup_with(&[], true).await;
    let phone = sign_in(&c, "a@example.com").await;
    let other = sign_in(&c, "b@example.com").await;
    let t = 60; // seconds ago

    // The phone saves on leaving a story; repeats keep the highest interest.
    for interest in [0.9, 0.2] {
        let r = call(
            &c.app,
            Req::post("/api/me/reads")
                .header("cookie", phone.clone())
                .json(json!({"reads": [["story-a", interest, t], ["gone", 1, t], ["story-a", 0.1, t]]})),
        )
        .await;
        assert_eq!(r.status, StatusCode::NO_CONTENT);
    }
    let rows: Vec<(String, f32)> = sqlx::query_as("SELECT story_id, interest FROM user_reads")
        .fetch_all(&c.pool)
        .await
        .unwrap();
    assert_eq!(rows, [("story-a".to_string(), 0.9)]);

    // Another device with its own local history gets, and adds to, the same history.
    let ask = |cookie: &str, reads: Value| {
        recommend(json!({"lang": "th", "reads": reads})).header("cookie", cookie.to_string())
    };
    let r = call(&c.app, ask(&phone, json!([["story-b", 1.0, t]]))).await;
    assert_eq!(r.body["signed_in"], true);
    assert_eq!(item_ids(&r), ["story-c", "story-d"]);
    // Accounts do not see each other's history.
    let r = call(&c.app, ask(&other, json!([]))).await;
    assert_eq!(r.body["items"], json!([]));

    // Clearing wins over old local history on another device; new reads count again.
    let r = call(
        &c.app,
        Req::new("DELETE", "/api/me/reads")
            .header("origin", ORIGIN)
            .header("cookie", phone.clone()),
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&c.app, ask(&phone, json!([["story-a", 1.0, t]]))).await;
    assert_eq!(r.body["items"], json!([]));
    assert_eq!(stored_reads(&c).await, 0);
    tokio::time::sleep(Duration::from_millis(1100)).await;
    call(&c.app, ask(&phone, json!([["story-a", 1.0, 0]]))).await;
    assert_eq!(stored_reads(&c).await, 1);

    // Turning it off deletes the history and stores nothing more; "read next" still works.
    let patch = |on: bool| {
        Req::new("PATCH", "/api/me")
            .header("origin", ORIGIN)
            .header("cookie", phone.clone())
            .json(json!({"personalize": on}))
    };
    let r = call(&c.app, patch(false)).await;
    assert_eq!(r.body["user"]["personalize"], false);
    assert_eq!(stored_reads(&c).await, 0);
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let r = call(&c.app, ask(&phone, json!([["story-a", 1.0, 0]]))).await;
    assert_eq!(r.body, json!({"on": false, "signed_in": true, "items": []}));
    assert_eq!(stored_reads(&c).await, 0);
    let r = call(
        &c.app,
        recommend(json!({"lang": "th", "current": "story-a"})).header("cookie", phone.clone()),
    )
    .await;
    assert_eq!(item_ids(&r).len(), 3);
    call(&c.app, patch(true)).await;
    call(&c.app, ask(&phone, json!([["story-a", 1.0, 0]]))).await;
    assert_eq!(stored_reads(&c).await, 1);

    // Deleting the account removes the history with it.
    let r = call(
        &c.app,
        Req::new("DELETE", "/api/me")
            .header("origin", ORIGIN)
            .header("cookie", phone.clone())
            .json(json!({"email": "a@example.com"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(stored_reads(&c).await, 0);
}

// ---- traffic ----

#[tokio::test]
async fn traffic_is_counted_per_day_and_shown_to_the_owner_only() {
    let c = setup_with(&[], true).await;
    let hit = |path: &str, source: &str| {
        Req::post("/api/hit")
            .header("cf-ipcountry", "TH")
            .json(json!({"path": path, "source": source}))
    };
    let phone = |r: Req| {
        r.header("user-agent", OTHER_UA)
            .header("cf-ipcountry", "JP")
    };
    for r in [
        hit("/", "www.google.co.th"),
        hit("/", ""),
        hit("/posts/a/", "kuzop.com"),
        phone(hit("/posts/a/", "chatgpt.com")),
        hit("/posts/a/", "").header(
            "user-agent",
            "Googlebot/2.1 (+http://www.google.com/bot.html)",
        ),
        hit("/no-slash", ""),
    ] {
        assert_eq!(call(&c.app, r).await.status, StatusCode::NO_CONTENT);
    }
    let r = call(
        &c.app,
        hit("/", "").header("origin", "https://evil.example"),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);

    let cookie = sign_in(&c, "boss@example.com").await;
    let ask = |days: &str| {
        Req::new("GET", format!("/api/owner/stats?days={days}")).header("cookie", cookie.clone())
    };
    let r = call(&c.app, Req::new("GET", "/api/owner/stats")).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&c.app, ask("7")).await.status, StatusCode::NOT_FOUND);
    kuzop_api::traffic::add_owner(&c.pool, "boss@example.com")
        .await
        .unwrap();
    assert_eq!(me(&c, &cookie).await["owner"], true);
    assert_eq!(call(&c.app, ask("8")).await.status, StatusCode::BAD_REQUEST);

    // The owner's own visits are left out.
    let r = call(
        &c.app,
        hit("/", "")
            .header("cookie", cookie.clone())
            .peer("198.51.100.77:1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);

    let r = call(&c.app, ask("7")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        (&r.body["visitors"], &r.body["views"]),
        (&json!(2), &json!(4))
    );
    assert_eq!(r.body["prev_visitors"], 0);
    assert_eq!(r.body["daily"].as_array().unwrap().len(), 7);
    assert_eq!(r.body["daily"][6]["visitors"], 2);
    let keys = |k: &str| -> Vec<(String, i64, i64)> {
        let rows = r.body[k].as_array().unwrap();
        rows.iter()
            .map(|x| {
                (
                    x["key"].as_str().unwrap().to_string(),
                    x["visitors"].as_i64().unwrap(),
                    x["views"].as_i64().unwrap(),
                )
            })
            .collect()
    };
    assert_eq!(
        keys("pages"),
        [("/posts/a/".into(), 2, 2), ("/".into(), 1, 2)]
    );
    assert_eq!(
        keys("sources"),
        [("ai:ChatGPT".into(), 1, 1), ("search:Google".into(), 1, 1)]
    );
    assert_eq!(
        keys("countries"),
        [("JP".into(), 1, 1), ("TH".into(), 1, 1)]
    );
    assert_eq!(
        keys("devices"),
        [("desktop".into(), 1, 1), ("mobile".into(), 1, 1)]
    );
    assert_eq!(r.body["accounts"], 1);

    // Nothing that identifies a visitor is kept: hashes only, removed after 48 hours.
    sqlx::query("UPDATE visit_dedupe SET seen_at = now() - interval '49 hours'")
        .execute(&c.pool)
        .await
        .unwrap();
    assert_eq!(kuzop_api::traffic::cleanup(&c.pool).await.unwrap(), 5);
}

#[tokio::test]
async fn concurrent_first_visits_count_once() {
    let c = setup().await;
    let mut set = tokio::task::JoinSet::new();
    for i in 0..20 {
        let app = c.app.clone();
        set.spawn(async move {
            let path = if i % 2 == 0 { "/" } else { "/posts/" };
            call(&app, Req::post("/api/hit").json(json!({"path": path})))
                .await
                .status
        });
    }
    while let Some(s) = set.join_next().await {
        assert_eq!(s.unwrap(), StatusCode::NO_CONTENT);
    }
    let t: (i64, i64) =
        sqlx::query_as("SELECT visitors, views FROM traffic_daily WHERE kind = 'total'")
            .fetch_one(&c.pool)
            .await
            .unwrap();
    assert_eq!(t, (1, 20));
}

// ---- limits, races and cleanup ----

fn sign_up(email: &str) -> Req {
    Req::post("/api/newsletter/subscribe").json(json!({"email": email, "lang": "en"}))
}

fn patch_me(cookie: &str, uri: &str, v: Value) -> Req {
    Req::new("PATCH", uri)
        .header("origin", ORIGIN)
        .header("cookie", cookie)
        .json(v)
}

async fn subscriber_status(pool: &PgPool, email: &str) -> Option<String> {
    sqlx::query_scalar("SELECT status FROM subscribers WHERE email_norm = $1")
        .bind(email)
        .fetch_optional(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn one_visitor_over_the_limit_does_not_block_the_address() {
    let c = setup_with(&[], true).await;
    let mut ok = 0;
    for i in 0..25 {
        let r = call(&c.app, sign_up(&format!("n{i}@example.com"))).await;
        ok += i32::from(r.status == StatusCode::ACCEPTED);
    }
    assert_eq!(ok, 5);
    let r = call(
        &c.app,
        sign_up("b@example.com").header("user-agent", OTHER_UA),
    )
    .await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn ipv6_addresses_of_one_line_share_the_mail_limits() {
    let c = setup_with(&[("TRUSTED_PROXY", "10.0.0.0/8")], true).await;
    let ask = |i: usize, ip: String| {
        ask_code(&format!("v{i}@example.com"))
            .peer("10.0.0.5:1")
            .header("cf-connecting-ip", ip)
    };
    let mut ok = 0;
    for i in 0..60 {
        // Half in one /64, half spread over the /48.
        let ip = if i < 30 {
            format!("2001:db8:1:1::{i:x}")
        } else {
            format!("2001:db8:1:{i:x}::1")
        };
        ok += i32::from(call(&c.app, ask(i, ip)).await.status == StatusCode::ACCEPTED);
    }
    assert_eq!(ok, 10, "a quarter of the hourly cap");
    assert_eq!(c.outbox.as_ref().unwrap().lock().unwrap().len(), 10);
    let r = call(&c.app, ask(99, "2001:db8:2::1".into())).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "other networks go on");
}

#[tokio::test]
async fn outgoing_mail_is_capped_for_the_whole_site() {
    let c = setup_with(&[("MAIL_MAX_PER_DAY", "8")], true).await;
    let peers = ["198.51.100.1:1", "198.51.100.2:1", "198.51.100.3:1"];
    let mut confirmations = vec![];
    for i in 0..6 {
        let r = call(
            &c.app,
            sign_up(&format!("s{i}@example.com")).peer(peers[i / 2]),
        )
        .await;
        confirmations.push(r.status.as_u16());
    }
    assert_eq!(confirmations, [202, 202, 202, 202, 503, 503]);
    confirmed_subscriber(&c.pool, "member@example.com", "en").await;
    let r = call(&c.app, sign_up("member@example.com").peer(peers[2])).await;
    assert_eq!(r.status.as_u16(), 503, "same answer for a subscriber");
    // Sign-in still works on the other half, then stops as well.
    let mut codes = vec![];
    for (i, peer) in [
        "198.51.100.4:1",
        "198.51.100.4:1",
        "198.51.100.5:1",
        "198.51.100.5:1",
        "198.51.100.6:1",
    ]
    .into_iter()
    .enumerate()
    {
        let r = call(&c.app, ask_code(&format!("c{i}@example.com")).peer(peer)).await;
        codes.push(r.status.as_u16());
    }
    assert_eq!(codes, [202, 202, 202, 202, 503]);
    assert_eq!(c.outbox.as_ref().unwrap().lock().unwrap().len(), 8);
}

#[tokio::test]
async fn strangers_cannot_use_up_the_owners_tries() {
    let c = setup_with(&[], true).await;
    call(&c.app, ask_code("a@example.com")).await;
    let code = last_code(c.outbox.as_ref().unwrap());
    let bad = wrong(&code);
    for peer in ["198.51.100.1:1", "198.51.100.2:1", "198.51.100.3:1"] {
        for _ in 0..5 {
            call(&c.app, verify("a@example.com", bad).peer(peer)).await;
        }
    }
    let r = call(
        &c.app,
        verify("a@example.com", &code).peer("198.51.100.4:1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST, "5 tries for strangers");
    for _ in 0..4 {
        call(&c.app, verify("a@example.com", bad)).await;
    }
    let attempts: i32 = sqlx::query_scalar("SELECT attempts FROM login_codes")
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert_eq!(attempts, 9);
    let r = call(&c.app, verify("a@example.com", &code)).await;
    assert_eq!(r.status, StatusCode::OK, "the owner still has a try left");
}

/// The reader may leave the page while the email is on its way: its code still works.
#[tokio::test]
async fn login_code_works_when_the_reader_left_before_the_answer() {
    let c = setup().await;
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    let open = gate.clone();
    let (mailer, seen) = provider(move |_| {
        let open = open.clone();
        async move {
            open.acquire().await.unwrap().forget();
            StatusCode::OK
        }
    })
    .await;
    let mut state = c.state.clone();
    state.mailer = mailer;
    let app = routes::router(state);
    let ask = tokio::spawn({
        let app = app.clone();
        async move { call(&app, ask_code("a@example.com")).await.status }
    });
    while seen.lock().unwrap().is_empty() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    ask.abort();
    assert!(ask.await.unwrap_err().is_cancelled());
    gate.add_permits(1);
    let text = seen.lock().unwrap()[0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    let code = text
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .find(|w| w.len() == 6 && w.bytes().all(|b| b.is_ascii_digit()))
        .unwrap();
    let mut valid = false;
    for _ in 0..200 {
        valid = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM login_codes WHERE expires_at > now())",
        )
        .fetch_one(&c.state.db)
        .await
        .unwrap();
        if valid {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(valid);
    let r = call(&app, verify("a@example.com", code)).await;
    assert_eq!(r.status, StatusCode::OK);
}

#[tokio::test]
async fn a_code_someone_else_asked_for_works_for_the_owner() {
    let c = setup_with(&[], true).await;
    let stranger = "198.51.100.1:1";
    call(&c.app, ask_code("a@example.com").peer(stranger)).await;
    let code = last_code(c.outbox.as_ref().unwrap());
    for _ in 0..8 {
        call(&c.app, verify("a@example.com", wrong(&code)).peer(stranger)).await;
    }
    let r = call(&c.app, verify("a@example.com", &code)).await;
    assert_eq!(r.status, StatusCode::OK);
}

#[tokio::test]
async fn never_more_than_ten_wrong_tries_per_code() {
    let c = setup_with(&[], true).await;
    call(&c.app, ask_code("a@example.com")).await;
    let code = last_code(c.outbox.as_ref().unwrap());
    let mut set = tokio::task::JoinSet::new();
    for peer in [
        "203.0.113.7:1",
        "198.51.100.1:1",
        "198.51.100.2:1",
        "198.51.100.3:1",
        "198.51.100.4:1",
    ] {
        for _ in 0..8 {
            let app = c.app.clone();
            let req = verify("a@example.com", wrong(&code)).peer(peer);
            set.spawn(async move { call(&app, req).await.status });
        }
    }
    while let Some(s) = set.join_next().await {
        assert_eq!(s.unwrap(), StatusCode::BAD_REQUEST);
    }
    let attempts: i32 = sqlx::query_scalar("SELECT attempts FROM login_codes")
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert_eq!(attempts, 10);
}

#[tokio::test]
async fn one_network_cannot_use_up_an_address_daily_codes() {
    let c = setup_with(&[], true).await;
    let ask = |peer: &'static str| ask_code("a@example.com").peer(peer);
    let mut stranger = vec![];
    for _ in 0..12 {
        stranger.push(call(&c.app, ask("198.51.100.1:1")).await.status.as_u16());
        sqlx::query("UPDATE login_codes SET sent_at = now() - interval '2 minutes'")
            .execute(&c.pool)
            .await
            .unwrap();
    }
    let sent = stranger.iter().filter(|s| **s == 202).count();
    assert_eq!(sent, 5, "{stranger:?}");
    let r = call(&c.app, ask("203.0.113.7:1")).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    assert_eq!(c.outbox.as_ref().unwrap().lock().unwrap().len(), 6);
}

#[tokio::test]
async fn user_agents_outside_ascii_are_readers() {
    let c = setup().await;
    let ua = format!("{BROWSER_UA} Caf\u{e9}");
    let r = call(
        &c.app,
        Req::post("/api/views/story-a").header("user-agent", ua.clone()),
    )
    .await;
    assert_eq!(r.body["views"], 1);
    let r = call(
        &c.app,
        Req::post("/api/claps/story-a")
            .header("user-agent", ua)
            .json(json!({"count": 3})),
    )
    .await;
    assert_eq!((&r.body["added"], &r.body["mine"]), (&json!(3), &json!(3)));
}

#[tokio::test]
async fn saving_settings_leaves_a_pending_sign_up_alone() {
    let c = setup_with(&[], true).await;
    let cookie = sign_in(&c, "a@example.com").await;
    call(&c.app, sign_up("a@example.com")).await;
    let mails = wait_for_mail(c.outbox.as_ref().unwrap(), 2).await;
    // Older pages send every field, whether it was changed or not.
    let r = call(
        &c.app,
        patch_me(
            &cookie,
            "/api/me",
            json!({"display_name": "New", "newsletter": "off"}),
        ),
    )
    .await;
    assert_eq!(r.body["user"]["display_name"], "New");
    let link = extract_path(&mails[1].text, "https://kuzop.com/api/newsletter/confirm?");
    let r = call(&c.app, Req::new("GET", link)).await;
    assert_eq!(location(&r), "/en/newsletter/confirmed/");
    assert_eq!(me(&c, &cookie).await["newsletter"], "en");
}

#[tokio::test]
async fn a_stale_settings_page_cannot_change_the_newsletter() {
    let c = setup_with(&[], true).await;
    let cookie = sign_in(&c, "a@example.com").await;
    // The page was loaded while subscribed in Thai; meanwhile a link in an email unsubscribed.
    let stale = "/api/me?newsletter_was=th";
    let r = call(
        &c.app,
        patch_me(
            &cookie,
            stale,
            json!({"display_name": "New", "newsletter": "en"}),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body, json!({"error": "newsletter_changed"}));
    let user = me(&c, &cookie).await;
    assert_eq!(
        (&user["display_name"], &user["newsletter"]),
        (&Value::Null, &json!("off")),
        "nothing is written"
    );
    let r = call(
        &c.app,
        patch_me(
            &cookie,
            "/api/me?newsletter_was=off",
            json!({"newsletter": "en"}),
        ),
    )
    .await;
    assert_eq!(r.body["user"]["newsletter"], "en");
}

#[tokio::test]
async fn settings_saved_while_the_account_is_deleted_write_nothing() {
    let c = setup_with(&[], true).await;
    let cookie = sign_in(&c, "a@example.com").await;
    // Another tab is deleting the account: the row is locked, not yet gone.
    let mut tx = c.pool.begin().await.unwrap();
    sqlx::query("DELETE FROM users")
        .execute(&mut *tx)
        .await
        .unwrap();
    let app = c.app.clone();
    let req = patch_me(
        &cookie,
        "/api/me",
        json!({"display_name": "x", "newsletter": "th"}),
    );
    let save = tokio::spawn(async move { call(&app, req).await });
    tokio::time::sleep(Duration::from_millis(400)).await;
    tx.commit().await.unwrap();
    let r = save.await.unwrap();
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert_eq!(subscriber_status(&c.pool, "a@example.com").await, None);
}

#[tokio::test]
async fn an_account_deleted_while_settings_are_saved_leaves_nothing() {
    let c = setup_with(&[], true).await;
    let cookie = sign_in(&c, "a@example.com").await;
    // Another tab is saving: it holds the user row and is about to subscribe the address.
    let mut tx = c.pool.begin().await.unwrap();
    sqlx::query("UPDATE users SET display_name = 'x'")
        .execute(&mut *tx)
        .await
        .unwrap();
    let app = c.app.clone();
    let req = Req::new("DELETE", "/api/me")
        .header("origin", ORIGIN)
        .header("cookie", cookie)
        .json(json!({"email": "a@example.com"}));
    let delete = tokio::spawn(async move { call(&app, req).await });
    tokio::time::sleep(Duration::from_millis(400)).await;
    sqlx::query(
        "INSERT INTO subscribers (email, email_norm, lang, status, unsubscribe_nonce, confirmed_at)
         VALUES ('a@example.com', 'a@example.com', 'th', 'confirmed', decode(repeat('00', 16), 'hex'), now())",
    )
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(delete.await.unwrap().status, StatusCode::OK);
    assert_eq!(subscriber_status(&c.pool, "a@example.com").await, None);
}

/// A provider that runs `on_mail(n)` while handling its n-th email and answers with its status.
async fn provider<F, Fut>(on_mail: F) -> (Mailer, MockSeen)
where
    F: Fn(usize) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = StatusCode> + Send + 'static,
{
    use axum::routing::post;
    let seen: MockSeen = Arc::new(Mutex::new(Vec::new()));
    let s2 = seen.clone();
    let app = Router::new().route(
        "/emails",
        post(move |body: String| {
            let (seen, on_mail) = (s2.clone(), on_mail.clone());
            async move {
                let n = {
                    let mut seen = seen.lock().unwrap();
                    seen.push(serde_json::from_str(&body).unwrap());
                    seen.len()
                };
                (on_mail(n).await, "{}")
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let mailer = Mailer::resend(
        "k".into(),
        "f <f@kuzop.com>".into(),
        format!("http://{addr}"),
    )
    .unwrap();
    (mailer, seen)
}

fn recipients(seen: &MockSeen) -> Vec<String> {
    let seen = seen.lock().unwrap();
    seen.iter()
        .map(|m| m["to"][0].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn failed_confirmation_is_told_and_can_be_retried_at_once() {
    let c = setup().await;
    let (mailer, seen) = provider(|n| async move {
        if n <= 3 {
            StatusCode::INTERNAL_SERVER_ERROR
        } else {
            StatusCode::OK
        }
    })
    .await;
    let mut state = c.state.clone();
    state.mailer = mailer;
    let app = routes::router(state);
    confirmed_subscriber(&c.pool, "member@example.com", "th").await;
    let mut answers = vec![];
    for email in ["new@example.com", "member@example.com", "new@example.com"] {
        let r = call(&app, sign_up(email)).await;
        answers.push((r.status.as_u16(), r.body["error"].clone()));
    }
    let failed = (503, json!("email_unavailable"));
    assert_eq!(answers, [failed.clone(), failed.clone(), failed]);
    // The provider is back: the same reader succeeds without waiting, and both addresses
    // still look the same from outside.
    let new = call(&app, sign_up("new@example.com")).await;
    let member = call(&app, sign_up("member@example.com")).await;
    assert_eq!(new.status, StatusCode::ACCEPTED);
    assert_eq!((new.status, &new.body), (member.status, &member.body));
    assert_eq!(seen.lock().unwrap().len(), 5);
    // Asking for a subscribed address changes nothing about the subscription.
    let row: (String, String) = sqlx::query_as(
        "SELECT status, lang FROM subscribers WHERE email_norm = 'member@example.com'",
    )
    .fetch_one(&c.pool)
    .await
    .unwrap();
    assert_eq!(row, ("confirmed".into(), "th".into()));
}

#[tokio::test]
async fn deleting_an_account_does_not_stop_a_running_send() {
    let c = setup_with(&[("NEWSLETTER_AUTOSEND", "true")], false).await;
    let store = &c.state.stories;
    let draft = newsletter::create_digest_draft(&c.pool, &c.state.cfg, store, &["story-a".into()])
        .await
        .unwrap()
        .unwrap();
    for digest in [true, false] {
        let emails = [
            "a@example.com",
            "b@example.com",
            "c@example.com",
            "d@example.com",
        ];
        for e in emails {
            confirmed_subscriber(&c.pool, e, "en").await;
        }
        let pool = c.pool.clone();
        // While the first email goes out, its recipient and the next one delete their accounts.
        let (mailer, seen) = provider(move |n| {
            let pool = pool.clone();
            async move {
                if n == 1 {
                    sqlx::query(
                        "DELETE FROM subscribers WHERE email_norm IN ('a@example.com', 'b@example.com')",
                    )
                    .execute(&pool)
                    .await
                    .unwrap();
                }
                StatusCode::OK
            }
        })
        .await;
        let (pool, cfg) = (&c.pool, &c.state.cfg);
        let s = if digest {
            newsletter::send_draft(pool, cfg, &mailer, store, draft.id, false, Duration::ZERO).await
        } else {
            let story = store.get("story-b").unwrap();
            newsletter::send(pool, cfg, &mailer, &story, false, Duration::ZERO).await
        }
        .unwrap();
        assert_eq!((s.sent, s.failed, s.skipped), (3, 0, 1));
        assert_eq!(
            recipients(&seen),
            ["a@example.com", "c@example.com", "d@example.com"]
        );
        sqlx::query("DELETE FROM subscribers")
            .execute(&c.pool)
            .await
            .unwrap();
    }
    let d = db::get_draft(&c.pool, draft.id).await.unwrap().unwrap();
    assert_eq!(d.status, "sent");
}

#[tokio::test]
async fn stories_sent_on_their_own_stay_out_of_digests() {
    let c = setup_with(&[("NEWSLETTER_AUTOSEND", "true")], true).await;
    let (cfg, store) = (&c.state.cfg, &c.state.stories);
    db::sync_catalog(&c.pool, &["story-a".into()])
        .await
        .unwrap();
    confirmed_subscriber(&c.pool, "en@example.com", "en").await;
    let draft = |include: Vec<String>| {
        let pool = c.pool.clone();
        async move {
            newsletter::create_digest_draft(&pool, cfg, store, &include)
                .await
                .unwrap()
                .unwrap()
        }
    };
    let before = draft(vec![]).await;
    assert_eq!(before.story_ids, ["story-b", "story-c", "story-d"]);
    let story = store.get("story-b").unwrap();
    newsletter::send(&c.pool, cfg, &c.state.mailer, &story, false, Duration::ZERO)
        .await
        .unwrap();
    // The draft made earlier would repeat it.
    let send = |id| {
        newsletter::send_draft(
            &c.pool,
            cfg,
            &c.state.mailer,
            store,
            id,
            false,
            Duration::ZERO,
        )
    };
    let err = send(before.id).await.unwrap_err();
    assert!(err.contains("story-b"), "{err}");
    let after = draft(vec![]).await;
    assert_eq!(after.story_ids, ["story-c", "story-d"]);
    // Asked for by name it is included, and that draft can be sent.
    let again = draft(vec!["story-b".into()]).await;
    assert_eq!(again.story_ids, ["story-c", "story-d", "story-b"]);
    assert_eq!(send(again.id).await.unwrap().sent, 1);
}

#[tokio::test]
async fn lapsed_resubscribes_return_to_unsubscribed() {
    let c = setup().await;
    let add = |email: &'static str, status: &'static str, before: bool, age: i32| {
        let pool = c.pool.clone();
        async move {
            sqlx::query(
                "INSERT INTO subscribers (email, email_norm, lang, status, unsubscribe_nonce,
                                          confirmed_at, unsubscribed_at, confirm_token_hash, confirm_expires_at)
                 VALUES ($1, $1, 'th', $2, decode(repeat('00', 16), 'hex'),
                         CASE WHEN $3 THEN now() - interval '90 days' END,
                         CASE WHEN $3 THEN now() - interval '80 days' END,
                         sha256($1::bytea), now() - make_interval(days => $4))",
            )
            .bind(email)
            .bind(status)
            .bind(before)
            .bind(age)
            .execute(&pool)
            .await
            .unwrap();
        }
    };
    add("lapsed@example.com", "pending", true, 60).await;
    add("waiting@example.com", "pending", true, 1).await;
    add("never@example.com", "pending", false, 60).await;
    add("member@example.com", "confirmed", true, 60).await;

    // The regular cleanup deletes only the one that never was a subscriber.
    assert_eq!(db::cleanup(&c.pool).await.unwrap().1, 1);
    assert_eq!(subscriber_status(&c.pool, "never@example.com").await, None);
    let status = |e| subscriber_status(&c.pool, e);
    assert_eq!(status("lapsed@example.com").await.unwrap(), "pending");

    assert_eq!(db::restore_unsubscribed(&c.pool).await.unwrap(), 1);
    assert_eq!(status("lapsed@example.com").await.unwrap(), "unsubscribed");
    assert_eq!(status("waiting@example.com").await.unwrap(), "pending");
    assert_eq!(status("member@example.com").await.unwrap(), "confirmed");
    let kept: bool = sqlx::query_scalar(
        "SELECT unsubscribed_at < now() - interval '79 days' FROM subscribers
          WHERE email_norm = 'lapsed@example.com'",
    )
    .fetch_one(&c.pool)
    .await
    .unwrap();
    assert!(kept, "the original unsubscribe date stays");
}

#[tokio::test]
async fn campaign_names_count_as_their_source() {
    let c = setup().await;
    for (ip, source) in [
        ("198.51.100.1:1", "facebook"),
        ("198.51.100.2:1", "newsletter"),
        ("198.51.100.3:1", "made-up"),
    ] {
        let r = Req::post("/api/hit")
            .peer(ip)
            .json(json!({"path": "/", "source": source}));
        assert_eq!(call(&c.app, r).await.status, StatusCode::NO_CONTENT);
    }
    let keys: Vec<String> =
        sqlx::query_scalar("SELECT key FROM traffic_daily WHERE kind = 'source' ORDER BY key")
            .fetch_all(&c.pool)
            .await
            .unwrap();
    assert_eq!(keys, ["newsletter", "other", "social:Facebook"]);
}

// ---- newsletter: digests, renamed stories, per-address limit ----

/// A store of stories in both languages; `former` pairs an id with the one it had before.
fn site(stories: &[(&str, &str)], langs: &[(&str, bool, bool)]) -> StoryStore {
    let map = langs
        .iter()
        .map(|(id, th, en)| {
            let former = stories
                .iter()
                .filter(|(now, _)| now == id)
                .map(|(_, old)| old.to_string())
                .collect();
            let m = kuzop_api::stories::StoryMeta {
                id: id.to_string(),
                url_th: th.then(|| format!("/posts/{id}/")),
                url_en: en.then(|| format!("/en/posts/{id}/")),
                former,
                ..Default::default()
            };
            (id.to_string(), m)
        })
        .collect();
    StoryStore::from_stories(map)
}

#[tokio::test]
async fn a_story_sent_in_a_digest_is_not_sent_again_on_its_own() {
    let c = setup_with(&[("NEWSLETTER_AUTOSEND", "true")], true).await;
    let cfg = &c.state.cfg;
    db::sync_catalog(&c.pool, &["base".into()]).await.unwrap();
    confirmed_subscriber(&c.pool, "th@example.com", "th").await;
    confirmed_subscriber(&c.pool, "en@example.com", "en").await;
    // In the digest "x" is in Thai only: the English reader got the digest, but not "x".
    let before = site(&[], &[("x", true, false), ("y", true, true)]);
    let d = newsletter::create_digest_draft(&c.pool, cfg, &before, &[])
        .await
        .unwrap()
        .unwrap();
    let s = newsletter::send_draft(
        &c.pool,
        cfg,
        &c.state.mailer,
        &before,
        d.id,
        false,
        Duration::ZERO,
    )
    .await
    .unwrap();
    assert_eq!(s.sent, 2);
    let after = site(&[], &[("x", true, true), ("y", true, true)]);
    let x = after.get("x").unwrap();
    let s = newsletter::send(&c.pool, cfg, &c.state.mailer, &x, true, Duration::ZERO)
        .await
        .unwrap();
    assert_eq!((s.th, s.en, s.in_digest), (0, 1, 1));
    // Under a new address it is still the story they got.
    let renamed = site(&[("x2", "x")], &[("x2", true, true)]);
    let x2 = renamed.get("x2").unwrap();
    let s = newsletter::send(&c.pool, cfg, &c.state.mailer, &x2, false, Duration::ZERO)
        .await
        .unwrap();
    assert_eq!((s.sent, s.th, s.en, s.in_digest), (1, 0, 1, 1));
    assert_eq!(
        c.outbox
            .as_ref()
            .unwrap()
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .to,
        "en@example.com"
    );
}

#[tokio::test]
async fn a_renamed_story_is_not_a_new_one() {
    let c = setup_with(&[("NEWSLETTER_AUTOSEND", "true")], true).await;
    let (cfg, mailer) = (&c.state.cfg, &c.state.mailer);
    db::sync_catalog(&c.pool, &["base".into()]).await.unwrap();
    confirmed_subscriber(&c.pool, "th@example.com", "th").await;
    let draft = async |store: &StoryStore| {
        newsletter::create_digest_draft(&c.pool, cfg, store, &[])
            .await
            .unwrap()
    };
    let old = site(&[], &[("digested", true, true), ("alone", true, true)]);
    let first = draft(&old).await.unwrap();
    assert_eq!(first.story_ids, ["alone", "digested"]);
    // "alone" goes out by itself after the draft was made and is renamed: the draft would repeat it.
    let alone = old.get("alone").unwrap();
    newsletter::send(&c.pool, cfg, mailer, &alone, false, Duration::ZERO)
        .await
        .unwrap();
    let renamed = site(
        &[("alone-2", "alone")],
        &[("digested", true, true), ("alone-2", true, true)],
    );
    let err = newsletter::send_draft(
        &c.pool,
        cfg,
        mailer,
        &renamed,
        first.id,
        false,
        Duration::ZERO,
    )
    .await
    .unwrap_err();
    assert!(err.contains("alone"), "{err}");
    let second = draft(&renamed).await.unwrap();
    assert_eq!(second.story_ids, ["digested"]);
    newsletter::send_draft(
        &c.pool,
        cfg,
        mailer,
        &renamed,
        second.id,
        false,
        Duration::ZERO,
    )
    .await
    .unwrap();
    let all = site(
        &[
            ("alone-2", "alone"),
            ("digested-2", "digested"),
            ("base-2", "base"),
        ],
        &[
            ("digested-2", true, true),
            ("alone-2", true, true),
            ("base-2", true, true),
        ],
    );
    assert_eq!(draft(&all).await, None);
}

/// Each request from its own address, so only the limit of the email address is in play.
fn sign_up_from(email: &str, n: usize) -> Req {
    const PEERS: [&str; 8] = [
        "198.51.100.1:1",
        "198.51.100.2:1",
        "198.51.100.3:1",
        "198.51.100.4:1",
        "198.51.100.5:1",
        "198.51.100.6:1",
        "198.51.100.7:1",
        "198.51.100.8:1",
    ];
    sign_up(email).peer(PEERS[n % PEERS.len()])
}

async fn cooldown_over(pool: &PgPool) {
    sqlx::query("UPDATE subscribers SET confirm_sent_at = now() - interval '11 minutes'")
        .execute(pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn one_address_gets_at_most_five_confirmations_a_day() {
    let c = setup_with(
        &[("MAIL_MAX_PER_HOUR", "1000"), ("MAIL_MAX_PER_DAY", "1000")],
        true,
    )
    .await;
    confirmed_subscriber(&c.pool, "member@example.com", "th").await;
    confirmed_subscriber(&c.pool, "left@example.com", "th").await;
    sqlx::query("UPDATE subscribers SET status = 'unsubscribed' WHERE email_norm LIKE 'left%'")
        .execute(&c.pool)
        .await
        .unwrap();
    let mut seen = vec![];
    for email in ["new@example.com", "member@example.com", "left@example.com"] {
        let mut answers = vec![];
        for n in 0..7 {
            cooldown_over(&c.pool).await;
            let r = call(&c.app, sign_up_from(email, n)).await;
            answers.push((r.status.as_u16(), r.body));
        }
        seen.push(answers);
    }
    let codes: Vec<u16> = seen[0].iter().map(|a| a.0).collect();
    assert_eq!(codes, [202, 202, 202, 202, 202, 429, 429]);
    assert_eq!(seen[0][5].1, json!({"error": "rate_limited"}));
    assert_eq!(
        seen[0], seen[1],
        "the answers tell nothing about the address"
    );
    assert_eq!(seen[0], seen[2]);
    assert_eq!(c.outbox.as_ref().unwrap().lock().unwrap().len(), 15);
    // Another spelling of the same address shares the limit; another address does not.
    let r = call(&c.app, sign_up_from("NEW@Example.com", 0)).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    let r = call(&c.app, sign_up_from("else@example.com", 0)).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn a_failed_confirmation_does_not_count_against_the_address() {
    let c = setup().await;
    // Six refused deliveries, then the provider works again.
    let (mailer, seen) = provider(|n| async move {
        if n <= 6 {
            StatusCode::UNPROCESSABLE_ENTITY
        } else {
            StatusCode::OK
        }
    })
    .await;
    let mut state = c.state.clone();
    state.mailer = mailer;
    let app = routes::router(state);
    let mut codes = vec![];
    for n in 0..13 {
        cooldown_over(&c.pool).await;
        let r = call(&app, sign_up_from("a@example.com", n)).await;
        codes.push(r.status.as_u16());
    }
    assert_eq!(codes[..6], [503; 6]);
    assert_eq!(codes[6..], [202, 202, 202, 202, 202, 429, 429]);
    assert_eq!(seen.lock().unwrap().len(), 11);
}

#[tokio::test]
async fn whoever_unsubscribed_may_sign_up_again_at_once() {
    let c = setup_with(&[], true).await;
    let sent = || c.outbox.as_ref().unwrap().lock().unwrap().len();
    call(&c.app, sign_up("a@example.com")).await;
    call(&c.app, sign_up("a@example.com")).await;
    assert_eq!(sent(), 1, "a pending address waits");
    sqlx::query("UPDATE subscribers SET status = 'unsubscribed', confirm_token_hash = NULL")
        .execute(&c.pool)
        .await
        .unwrap();
    let r = call(&c.app, sign_up("a@example.com")).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    assert_eq!(sent(), 2);
    assert_eq!(
        subscriber_status(&c.pool, "a@example.com").await.as_deref(),
        Some("pending")
    );
    call(&c.app, sign_up("a@example.com")).await;
    assert_eq!(sent(), 2, "and then waits like anyone");
}

// ---- accounts: session use and the account a page shows ----

#[tokio::test]
async fn reading_extends_the_session() {
    let c = setup_with(&[], true).await;
    let cookie = sign_in(&c, "a@example.com").await;
    let reqs = || {
        [
            recommend(json!({"lang": "th"})),
            Req::post("/api/me/reads").json(json!({"reads": []})),
        ]
    };
    for (first, again) in reqs().into_iter().zip(reqs()) {
        sqlx::query(
            "UPDATE sessions SET last_seen_at = now() - interval '2 days',
                                 expires_at = now() + interval '5 days'",
        )
        .execute(&c.pool)
        .await
        .unwrap();
        let r = call(&c.app, first.header("cookie", cookie.clone())).await;
        assert!(r.status.is_success());
        assert_eq!(set_cookie(&r), cookie);
        let days: i64 = sqlx::query_scalar(
            "SELECT round(extract(epoch FROM expires_at - now()) / 86400)::bigint FROM sessions",
        )
        .fetch_one(&c.pool)
        .await
        .unwrap();
        assert_eq!(days, 60);
        let r = call(&c.app, again.header("cookie", cookie.clone())).await;
        assert!(!r.headers.contains_key(header::SET_COOKIE), "once a day");
    }
}

#[tokio::test]
async fn a_page_showing_another_account_changes_nothing() {
    let c = setup_with(&[], true).await;
    let a = sign_in(&c, "a@example.com").await;
    let b = sign_in(&c, "b@example.com").await;
    let shown = async |cookie: &str| {
        let r = call(&c.app, Req::new("GET", "/api/me").header("cookie", cookie)).await;
        r.body["user"]["ref"].as_str().unwrap().to_string()
    };
    let (ra, rb) = (shown(&a).await, shown(&b).await);
    assert!(ra.len() == 16 && ra.bytes().all(|x| x.is_ascii_hexdigit()));
    assert_ne!(ra, rb);
    assert_eq!(ra, shown(&a).await);
    let read = Req::post("/api/me/reads").json(json!({"reads": [["story-a", 1, 5]]}));
    call(&c.app, read.header("cookie", b.clone())).await;
    // B is signed in; the page still shows A.
    let patch = |r: &str| {
        Req::new("PATCH", format!("/api/me?for={r}"))
            .header("origin", ORIGIN)
            .header("cookie", b.clone())
            .json(json!({"display_name": "Alice", "personalize": false}))
    };
    let clear = |r: &str| {
        Req::new("DELETE", format!("/api/me/reads?for={r}"))
            .header("origin", ORIGIN)
            .header("cookie", b.clone())
    };
    let everywhere = |r: &str| {
        Req::post(format!("/api/auth/logout?for={r}"))
            .header("cookie", b.clone())
            .json(json!({"all": true}))
    };
    for req in [patch(&ra), clear(&ra), everywhere(&ra)] {
        let r = call(&c.app, req).await;
        assert_eq!(r.status, StatusCode::CONFLICT);
        assert_eq!(r.body, json!({"error": "account_changed"}));
        assert!(!r.headers.contains_key(header::SET_COOKIE));
    }
    assert_eq!(me(&c, &b).await["display_name"], Value::Null);
    assert_eq!(me(&c, &b).await["personalize"], true);
    assert_eq!(stored_reads(&c).await, 1);
    assert_eq!(call(&c.app, patch(&rb)).await.status, StatusCode::OK);
    assert_eq!(
        call(&c.app, clear(&rb)).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(call(&c.app, everywhere(&rb)).await.status, StatusCode::OK);
    assert_eq!(me(&c, &b).await, Value::Null);
    assert_ne!(me(&c, &a).await, Value::Null);
}

#[tokio::test]
async fn source_groups_count_every_source() {
    let c = setup_with(&[], true).await;
    let cookie = sign_in(&c, "boss@example.com").await;
    kuzop_api::traffic::add_owner(&c.pool, "boss@example.com")
        .await
        .unwrap();
    // 30 sites ahead of the three groups, so those fall outside the listed rows.
    sqlx::query(
        "INSERT INTO traffic_daily (day, kind, key, visitors, views)
         SELECT (now() AT TIME ZONE 'Asia/Bangkok')::date, 'source', s.key, s.n, s.n FROM (
           SELECT 'site' || i || '.example.com' AS key, 40 AS n FROM generate_series(1, 30) i
           UNION ALL VALUES ('search:Google', 20), ('search:Bing', 1), ('social:X', 10),
                            ('ai:ChatGPT', 5), ('newsletter', 3)) s",
    )
    .execute(&c.pool)
    .await
    .unwrap();
    let r = call(
        &c.app,
        Req::new("GET", "/api/owner/stats?days=7").header("cookie", cookie),
    )
    .await;
    assert_eq!(r.body["sources"].as_array().unwrap().len(), 25);
    assert_eq!(
        r.body["groups"],
        json!({"search": 21, "ai": 5, "social": 10})
    );
}
