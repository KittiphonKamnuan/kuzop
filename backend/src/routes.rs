//! HTTP handlers and router.

use std::collections::BTreeMap;
use std::time::{Duration, Instant, SystemTime};

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Request, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::{DefaultOnFailure, DefaultOnResponse, TraceLayer};

use crate::AppState;
use crate::account;
use crate::crypto;
use crate::db;
use crate::mailer;
use crate::origin::is_same_origin;
use crate::popular;
use crate::ratelimit::{MailKind, MailRefused, RateKeys};
use crate::recommend;
use crate::traffic;
use crate::visitor::{self, Visitor};

pub const MAX_BODY_BYTES: usize = 4 * 1024;
pub const MAX_STATS_IDS: usize = 50;
/// Short browser cache so counts refresh quickly; stale copies may be shown while revalidating.
pub const STATS_CACHE_CONTROL: &str = "public, max-age=10, stale-while-revalidate=60";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug)]
pub enum ApiError {
    BadRequest(&'static str),
    Unauthorized,
    Forbidden,
    NotFound(&'static str),
    Conflict(&'static str),
    TooManyRequests,
    PayloadTooLarge,
    Unavailable(&'static str),
    Internal,
}

/// Maps a JSON body rejection, keeping 413 for oversized bodies.
pub(crate) fn body_error(e: JsonRejection) -> ApiError {
    if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
        ApiError::PayloadTooLarge
    } else {
        ApiError::BadRequest("invalid_body")
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            ApiError::BadRequest(c) => (StatusCode::BAD_REQUEST, c),
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "not_signed_in"),
            ApiError::Forbidden => (StatusCode::FORBIDDEN, "cross_origin_rejected"),
            ApiError::NotFound(c) => (StatusCode::NOT_FOUND, c),
            ApiError::Conflict(c) => (StatusCode::CONFLICT, c),
            ApiError::TooManyRequests => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            ApiError::PayloadTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large"),
            ApiError::Unavailable(c) => (StatusCode::SERVICE_UNAVAILABLE, c),
            ApiError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
        };
        let mut resp = (status, Json(json!({ "error": code }))).into_response();
        if status == StatusCode::TOO_MANY_REQUESTS {
            resp.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
        }
        resp
    }
}

impl From<MailRefused> for ApiError {
    fn from(e: MailRefused) -> Self {
        match e {
            MailRefused::Network => ApiError::TooManyRequests,
            MailRefused::Site => ApiError::Unavailable("email_unavailable"),
        }
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        tracing::error!(error = %e, "database error");
        ApiError::Internal
    }
}

pub(crate) type ApiResult<T> = Result<T, ApiError>;

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/views/{story_id}", post(post_view))
        .route("/claps/{story_id}", post(post_claps))
        .route("/stats", get(get_stats))
        .route("/stats/popular", get(get_popular))
        .route("/newsletter/subscribe", post(subscribe))
        .route("/newsletter/confirm", get(confirm))
        .route(
            "/newsletter/unsubscribe",
            get(unsubscribe).post(unsubscribe),
        )
        .merge(account::router())
        .merge(recommend::router())
        .merge(traffic::router())
        .fallback(not_found);

    let request_id = HeaderName::from_static("x-request-id");
    Router::new()
        .nest("/api", api)
        .fallback(not_found)
        .with_state(state)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, REQUEST_TIMEOUT))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(PropagateRequestIdLayer::new(request_id.clone()))
        .layer(
            // Log the path only: query strings may carry newsletter tokens.
            TraceLayer::new_for_http().make_span_with(|req: &Request<_>| {
                let rid = req
                    .headers()
                    .get("x-request-id")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("-");
                tracing::info_span!("http", method = %req.method(), path = %req.uri().path(), request_id = %rid)
            })
            .on_response(DefaultOnResponse::new().level(tracing::Level::INFO))
            .on_failure(DefaultOnFailure::new().level(tracing::Level::WARN)),
        )
        .layer(SetRequestIdLayer::new(request_id, MakeRequestUuid))
}

async fn not_found() -> ApiError {
    ApiError::NotFound("not_found")
}

async fn health(State(st): State<AppState>) -> Response {
    if db::ping(&st.db).await {
        Json(json!({ "ok": true, "db": true })).into_response()
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "ok": false, "db": false })),
        )
            .into_response()
    }
}

pub(crate) fn require_same_origin(st: &AppState, headers: &HeaderMap) -> ApiResult<()> {
    if is_same_origin(headers, &st.cfg.allowed_origins) {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

fn story_from_path(st: &AppState, path: Result<Path<String>, PathRejection>) -> ApiResult<String> {
    let Path(id) = path.map_err(|_| ApiError::BadRequest("invalid_story_id"))?;
    if st.stories.contains(&id) {
        Ok(id)
    } else {
        Err(ApiError::NotFound("unknown_story"))
    }
}

pub(crate) fn rate_keys(st: &AppState, v: &Visitor) -> RateKeys {
    visitor::rate_keys(&st.cfg.hash_secret, v)
}

async fn post_view(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    path: Result<Path<String>, PathRejection>,
) -> ApiResult<Json<serde_json::Value>> {
    require_same_origin(&st, &headers)?;
    if !st.limits.views.allow(&rate_keys(&st, &v)) {
        return Err(ApiError::TooManyRequests);
    }
    let story = story_from_path(&st, path)?;
    let (views, claps) = if visitor::is_bot(&v.user_agent) {
        db::story_totals(&st.db, &story).await?
    } else {
        let day = visitor::utc_day(SystemTime::now());
        let key = visitor::view_key(&st.cfg.hash_secret, day, &v);
        db::record_view(&st.db, &story, &key).await?
    };
    Ok(Json(json!({ "views": views, "claps": claps })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClapBody {
    count: i64,
}

async fn post_claps(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    path: Result<Path<String>, PathRejection>,
    body: Result<Json<ClapBody>, JsonRejection>,
) -> ApiResult<Json<serde_json::Value>> {
    require_same_origin(&st, &headers)?;
    if !st.limits.claps.allow(&rate_keys(&st, &v)) {
        return Err(ApiError::TooManyRequests);
    }
    let story = story_from_path(&st, path)?;
    let Json(body) = body.map_err(body_error)?;
    if !(1..=10).contains(&body.count) {
        return Err(ApiError::BadRequest("invalid_count"));
    }
    if visitor::is_bot(&v.user_agent) {
        let (views, claps) = db::story_totals(&st.db, &story).await?;
        return Ok(Json(json!({
            "views": views,
            "claps": claps,
            "mine": 0,
            "added": 0,
            "max": db::MAX_CLAPS_PER_VISITOR,
        })));
    }
    let vk = visitor::visitor_key(&st.cfg.hash_secret, &v);
    let r = db::add_claps(&st.db, &story, &vk, body.count as i32).await?;
    Ok(Json(json!({
        "views": r.views,
        "claps": r.total,
        "mine": r.mine,
        "added": r.added,
        "max": db::MAX_CLAPS_PER_VISITOR,
    })))
}

#[derive(Deserialize)]
struct StatsQuery {
    ids: Option<String>,
}

async fn get_stats(
    State(st): State<AppState>,
    v: Visitor,
    q: Result<Query<StatsQuery>, QueryRejection>,
) -> ApiResult<Response> {
    if !st.limits.stats.allow(&rate_keys(&st, &v)) {
        return Err(ApiError::TooManyRequests);
    }
    let Query(q) = q.map_err(|_| ApiError::BadRequest("invalid_query"))?;
    let raw = q.ids.unwrap_or_default();
    let mut ids: Vec<String> = Vec::new();
    for part in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if !ids.iter().any(|x| x == part) {
            ids.push(part.to_string());
        }
        if ids.len() > MAX_STATS_IDS {
            return Err(ApiError::BadRequest("too_many_ids"));
        }
    }
    if ids.is_empty() {
        return Err(ApiError::BadRequest("missing_ids"));
    }
    ids.retain(|id| st.stories.contains(id));
    let rows = if ids.is_empty() {
        Default::default()
    } else {
        db::stats(&st.db, &ids).await?
    };
    let out: BTreeMap<&str, serde_json::Value> = ids
        .iter()
        .map(|id| {
            let (views, claps) = rows.get(id).copied().unwrap_or((0, 0));
            (id.as_str(), json!({ "views": views, "claps": claps }))
        })
        .collect();
    let mut resp = Json(out).into_response();
    resp.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(STATS_CACHE_CONTROL),
    );
    Ok(resp)
}

#[derive(Deserialize)]
struct PopularQuery {
    lang: Option<String>,
    window: Option<String>,
    limit: Option<String>,
}

async fn get_popular(
    State(st): State<AppState>,
    v: Visitor,
    q: Result<Query<PopularQuery>, QueryRejection>,
) -> ApiResult<Response> {
    if !st.limits.stats.allow(&rate_keys(&st, &v)) {
        return Err(ApiError::TooManyRequests);
    }
    let Query(q) = q.map_err(|_| ApiError::BadRequest("invalid_query"))?;
    let lang = match q.lang.as_deref() {
        None | Some("th") => "th",
        Some("en") => "en",
        Some(_) => return Err(ApiError::BadRequest("invalid_lang")),
    };
    let window = match q.window.as_deref() {
        None | Some("7d") => db::Window::Days7,
        Some("30d") => db::Window::Days30,
        Some("all") => db::Window::All,
        Some(_) => return Err(ApiError::BadRequest("invalid_window")),
    };
    let limit = match q.limit.as_deref() {
        None => popular::DEFAULT_LIMIT,
        Some(l) => l
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=popular::MAX_LIMIT).contains(n))
            .ok_or(ApiError::BadRequest("invalid_limit"))?,
    };
    let body = popular::get(&st, lang, window, limit).await?;
    let mut resp = Json(body).into_response();
    resp.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=60"),
    );
    Ok(resp)
}

#[derive(Deserialize)]
struct SubscribeBody {
    email: String,
    lang: Option<String>,
}

/// Lower-cases and validates an email address. Deliberately conservative.
pub fn normalize_email(raw: &str) -> Option<(String, String)> {
    let email = raw.trim();
    if email.len() < 3 || email.len() > 254 {
        return None;
    }
    let (local, domain) = email.rsplit_once('@')?;
    if local.is_empty()
        || local.len() > 64
        || local.contains('@')
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
    {
        return None;
    }
    let local_ok = local
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_`{|}~.".contains(&b));
    let labels: Vec<&str> = domain.split('.').collect();
    let domain_ok = labels.len() >= 2
        && labels.iter().all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && labels.last().is_some_and(|tld| tld.len() >= 2);
    if !local_ok || !domain_ok {
        return None;
    }
    let norm = format!("{}@{}", local, domain.to_ascii_lowercase());
    Some((norm.clone(), norm.to_ascii_lowercase()))
}

const SUBSCRIBE_ACCEPTED: &str =
    "If this address can receive email, a confirmation link is on its way.";

/// Sends a confirmation email. After a failure the reader may ask again at once.
async fn send_confirmation(
    st: &AppState,
    keys: &RateKeys,
    address: &[u8; 32],
    msg: &mailer::OutgoingEmail,
    token_hash: &[u8; 32],
) -> bool {
    let not_sent = match tokio::time::timeout(mailer::SEND_TIMEOUT, st.mailer.send(msg)).await {
        Ok(Ok(mailer::SendOutcome::Sent)) => {
            tracing::info!("confirmation email sent");
            return true;
        }
        Ok(Ok(mailer::SendOutcome::Disabled)) => {
            tracing::warn!("email sending disabled; subscriber stored as pending");
            return true;
        }
        Ok(Err(e)) => {
            tracing::error!(error = %e, "confirmation email failed");
            e.not_sent()
        }
        Err(_) => {
            tracing::error!("confirmation email timed out");
            false
        }
    };
    if not_sent {
        st.limits
            .mail
            .give_back(MailKind::Confirmation, keys.network());
        st.limits.confirm_address.give_back(address);
    }
    if let Err(e) = db::confirmation_not_sent(&st.db, token_hash).await {
        tracing::error!(error = %e, "database error");
    }
    false
}

async fn subscribe(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    body: Result<Json<SubscribeBody>, JsonRejection>,
) -> ApiResult<Response> {
    require_same_origin(&st, &headers)?;
    let keys = rate_keys(&st, &v);
    if !st.limits.subscribe.allow(&keys) {
        return Err(ApiError::TooManyRequests);
    }
    let Json(body) = body.map_err(body_error)?;
    let lang = match body.lang.as_deref() {
        None | Some("th") => "th",
        Some("en") => "en",
        Some(_) => return Err(ApiError::BadRequest("invalid_lang")),
    };
    let (email, email_norm) =
        normalize_email(&body.email).ok_or(ApiError::BadRequest("invalid_email"))?;

    // Every address gets the same treatment, confirmed ones included, so the reader can be told
    // when the email failed without the answer or its timing revealing who is subscribed.
    // The daily limit per address is checked before the address is looked up, so a refusal says
    // nothing about it either. In memory: a restart starts over.
    let address = crypto::hmac_parts(
        &st.cfg.hash_secret,
        &[b"confirm-address-v1", email_norm.as_bytes()],
    );
    if !st.limits.confirm_address.check(&address, Instant::now()) {
        return Err(ApiError::TooManyRequests);
    }
    if let Err(e) = st.limits.mail.take(MailKind::Confirmation, keys.network()) {
        st.limits.confirm_address.give_back(&address);
        return Err(e.into());
    }
    let token = crypto::random_token();
    let token_hash = crypto::token_hash(&token);
    let action = db::subscribe(
        &st.db,
        &email,
        &email_norm,
        lang,
        &token_hash,
        &crypto::random_bytes::<16>(),
    )
    .await?;

    if action == db::SubscribeAction::SendConfirmation {
        let url = format!(
            "{}/api/newsletter/confirm?token={}&lang={}",
            st.cfg.site_url, token, lang
        );
        let msg = mailer::confirmation_email(&email, lang, &url);
        // A task of its own, so a reader who leaves meanwhile cannot interrupt the bookkeeping.
        let sent = tokio::spawn(async move {
            send_confirmation(&st, &keys, &address, &msg, &token_hash).await
        });
        if !sent.await.unwrap_or(false) {
            return Err(ApiError::Unavailable("email_unavailable"));
        }
    } else {
        st.limits
            .mail
            .give_back(MailKind::Confirmation, keys.network());
        st.limits.confirm_address.give_back(&address);
    }

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({ "ok": true, "message": SUBSCRIBE_ACCEPTED })),
    )
        .into_response())
}

#[derive(Deserialize)]
struct TokenQuery {
    token: Option<String>,
    lang: Option<String>,
}

fn redirect(lang: &str, page: &str) -> Response {
    let prefix = if lang == "en" { "/en" } else { "" };
    let loc = format!("{prefix}/newsletter/{page}/");
    let mut resp = StatusCode::SEE_OTHER.into_response();
    if let Ok(v) = HeaderValue::from_str(&loc) {
        resp.headers_mut().insert(header::LOCATION, v);
    }
    resp
}

fn hint_lang(q: &Option<TokenQuery>) -> &'static str {
    match q.as_ref().and_then(|q| q.lang.as_deref()) {
        Some("en") => "en",
        _ => "th",
    }
}

async fn confirm(
    State(st): State<AppState>,
    v: Visitor,
    q: Result<Query<TokenQuery>, QueryRejection>,
) -> ApiResult<Response> {
    if !st.limits.links.allow(&rate_keys(&st, &v)) {
        return Err(ApiError::TooManyRequests);
    }
    let q = q.ok().map(|Query(q)| q);
    let fallback = hint_lang(&q);
    let Some(token) = q
        .as_ref()
        .and_then(|q| q.token.as_deref())
        .filter(|t| !t.is_empty() && t.len() <= 128)
    else {
        return Ok(redirect(fallback, "invalid"));
    };
    match db::confirm(&st.db, &crypto::token_hash(token)).await? {
        Some(lang) => {
            tracing::info!("subscriber confirmed");
            Ok(redirect(&lang, "confirmed"))
        }
        None => Ok(redirect(fallback, "invalid")),
    }
}

async fn unsubscribe(
    State(st): State<AppState>,
    v: Visitor,
    q: Result<Query<TokenQuery>, QueryRejection>,
) -> ApiResult<Response> {
    if !st.limits.links.allow(&rate_keys(&st, &v)) {
        return Err(ApiError::TooManyRequests);
    }
    let q = q.ok().map(|Query(q)| q);
    let fallback = hint_lang(&q);
    let parsed = q
        .as_ref()
        .and_then(|q| q.token.as_deref())
        .and_then(crypto::parse_unsubscribe_token);
    let Some((id, mac)) = parsed else {
        return Ok(redirect(fallback, "invalid"));
    };
    match db::unsubscribe(&st.db, &st.cfg.hash_secret, id, &mac).await? {
        Some(lang) => {
            tracing::info!("subscriber unsubscribed");
            Ok(redirect(&lang, "unsubscribed"))
        }
        None => Ok(redirect(fallback, "invalid")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_normalization() {
        assert_eq!(
            normalize_email("  Foo.Bar@Example.COM "),
            Some(("Foo.Bar@example.com".into(), "foo.bar@example.com".into()))
        );
        assert!(normalize_email("a+tag@sub.example.co.th").is_some());
        for bad in [
            "",
            "a",
            "a@b",
            "@b.co",
            "a@.co",
            "a@b..co",
            "a b@c.co",
            "a@b.c",
            ".a@b.co",
            "a..b@c.co",
            "a@-b.co",
            "a@b.co\r\nBcc: x@y.z",
            "a@b.co,c@d.co",
            "ไทย@b.co",
        ] {
            assert!(normalize_email(bad).is_none(), "{bad:?} should be rejected");
        }
        assert!(normalize_email(&format!("{}@b.co", "a".repeat(65))).is_none());
    }
}
