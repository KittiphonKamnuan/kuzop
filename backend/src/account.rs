//! Reader accounts: passwordless sign-in (emailed 6-digit code), cookie sessions, profile.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;

use crate::AppState;
use crate::crypto;
use crate::mailer::{self, SendOutcome};
use crate::ratelimit::{MailKind, Policy, RateKeys};
use crate::recommend;
use crate::routes::{
    ApiError, ApiResult, body_error, normalize_email, rate_keys, require_same_origin,
};
use crate::visitor::Visitor;

pub const CODE_TTL_MIN: i32 = 10;
/// Wrong tries per code. The network that asked for the code has its own, which nobody else can
/// use up; all other networks together have as many again, and each of them fewer.
/// So at most 10 tries in 1,000,000 per code, and 100 per address and day.
pub const MAX_CODE_ATTEMPTS: i32 = 5;
const MAX_CODE_ATTEMPTS_OTHER_NETWORK: i32 = 3;
/// Minimum gap between two codes to one address.
pub const CODE_COOLDOWN_SECS: i32 = 60;
/// Codes per address per 24 h: bounds both mail-bombing and guessing across codes.
pub const MAX_CODES_PER_DAY: i32 = 10;
/// Of those, codes requested from one network, so it cannot use up the address's allowance.
pub const MAX_CODES_PER_NETWORK: u32 = 5;
pub const SESSION_DAYS: i32 = 60;
pub const MAX_NAME_CHARS: usize = 50;
pub const AVATAR_COLORS: [&str; 6] = ["clay", "ochre", "moss", "teal", "indigo", "plum"];

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/code", post(request_code))
        .route("/auth/verify", post(verify_code))
        .route("/auth/logout", post(logout))
        .route("/me", get(get_me).patch(patch_me).delete(delete_me))
}

// ---- cookie ----

/// `__Host-` pins the cookie to this exact host over HTTPS; plain name for http dev sites.
fn cookie_name(site_url: &str) -> &'static str {
    if site_url.starts_with("https://") {
        "__Host-kuzop_session"
    } else {
        "kuzop_session"
    }
}

fn session_cookie(site_url: &str, token: &str, max_age_secs: i64) -> HeaderValue {
    let secure = if site_url.starts_with("https://") {
        "; Secure"
    } else {
        ""
    };
    let v = format!(
        "{}={token}; Path=/; Max-Age={max_age_secs}; HttpOnly; SameSite=Lax{secure}",
        cookie_name(site_url)
    );
    // Only fixed text and base64url tokens go in, so this is always a valid header value.
    HeaderValue::from_str(&v).unwrap_or_else(|_| HeaderValue::from_static(""))
}

fn with_cookie(mut resp: Response, cookie: HeaderValue) -> Response {
    resp.headers_mut().append(header::SET_COOKIE, cookie);
    resp
}

fn new_cookie(st: &AppState, token: &str) -> HeaderValue {
    session_cookie(&st.cfg.site_url, token, i64::from(SESSION_DAYS) * 86_400)
}

fn cleared_cookie(st: &AppState) -> HeaderValue {
    session_cookie(&st.cfg.site_url, "", 0)
}

fn session_token(st: &AppState, headers: &HeaderMap) -> Option<String> {
    let name = cookie_name(&st.cfg.site_url);
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, v)| *k == name && !v.is_empty() && v.len() <= 64)
        .map(|(_, v)| v.to_string())
}

// ---- helpers ----

fn allow(st: &AppState, policy: &Policy, v: &Visitor) -> ApiResult<()> {
    if policy.allow(&rate_keys(st, v)) {
        Ok(())
    } else {
        Err(ApiError::TooManyRequests)
    }
}

fn code_hash(secret: &[u8], email_norm: &str, code: &str) -> [u8; 32] {
    crypto::hmac_parts(
        secret,
        &[b"login-code-v1", email_norm.as_bytes(), code.as_bytes()],
    )
}

fn random_code() -> String {
    format!("{:06}", rand::random_range(0..1_000_000u32))
}

/// Trims and validates a display name. `Ok(None)` clears it. Rejects control characters and
/// invisible/bidi formatting characters that could be used to spoof surrounding text.
fn clean_name(raw: &str) -> Result<Option<String>, ()> {
    let name = raw.trim();
    if name.is_empty() {
        return Ok(None);
    }
    let bad = |c: char| {
        c.is_control()
            || matches!(c, '\u{200B}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}' | '\u{FEFF}')
    };
    if name.chars().count() > MAX_NAME_CHARS || name.chars().any(bad) {
        return Err(());
    }
    Ok(Some(name.to_string()))
}

/// Who asked for each live code and who tried it. In memory: after a restart nobody counts as the
/// one who asked, which only makes the limit stricter. The total is kept in the database.
#[derive(Default)]
pub struct LoginGuesses(Mutex<HashMap<[u8; 32], CodeGuesses>>);

struct CodeGuesses {
    since: Instant,
    asked_by: Option<[u8; 32]>,
    wrong: HashMap<[u8; 32], i32>,
}

impl LoginGuesses {
    fn entry<T>(&self, code_hash: &[u8; 32], f: impl FnOnce(&mut CodeGuesses) -> T) -> T {
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        f(map.entry(*code_hash).or_insert_with(|| CodeGuesses {
            since: Instant::now(),
            asked_by: None,
            wrong: HashMap::new(),
        }))
    }

    fn asked(&self, code_hash: &[u8; 32], network: &[u8; 32]) {
        self.entry(code_hash, |g| {
            g.since = Instant::now();
            g.asked_by = Some(*network);
            g.wrong.clear();
        });
    }

    /// Whether `network` may try the code, which has seen `total` wrong tries so far.
    fn may_try(&self, code_hash: &[u8; 32], network: &[u8; 32], total: i32) -> bool {
        self.entry(code_hash, |g| {
            let wrong = |n: &[u8; 32]| g.wrong.get(n).copied().unwrap_or(0);
            if g.asked_by.as_ref() == Some(network) {
                return wrong(network) < MAX_CODE_ATTEMPTS && total < 2 * MAX_CODE_ATTEMPTS;
            }
            let others = total - g.asked_by.as_ref().map_or(0, wrong);
            wrong(network) < MAX_CODE_ATTEMPTS_OTHER_NETWORK && others < MAX_CODE_ATTEMPTS
        })
    }

    fn failed(&self, code_hash: &[u8; 32], network: &[u8; 32]) {
        self.entry(code_hash, |g| *g.wrong.entry(*network).or_insert(0) += 1);
    }

    pub fn sweep(&self, now: Instant) {
        let ttl = Duration::from_secs(CODE_TTL_MIN as u64 * 60);
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|_, g| now.duration_since(g.since) <= ttl);
    }
}

// ---- database ----

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub email_norm: String,
    pub display_name: Option<String>,
    pub avatar_color: String,
    /// `th` or `en` when the address is a confirmed newsletter subscriber.
    pub newsletter: Option<String>,
    /// Keep reading history and use it for recommendations.
    pub personalize: bool,
    /// May open the site statistics.
    pub owner: bool,
}

impl User {
    /// Names the account without its address: a page sends it back to say which account it shows.
    fn tag(&self, secret: &[u8]) -> String {
        let mac = crypto::hmac_parts(secret, &[b"account-ref-v1", &self.id.to_be_bytes()]);
        hex::encode(&mac[..8])
    }

    /// Refuses a change asked by a page that shows another account than the signed-in one.
    fn require_shown(&self, secret: &[u8], shown: Option<&str>) -> ApiResult<()> {
        match shown {
            Some(t) if t != self.tag(secret) => Err(ApiError::Conflict("account_changed")),
            _ => Ok(()),
        }
    }

    fn json(&self, secret: &[u8]) -> serde_json::Value {
        json!({
            "ref": self.tag(secret),
            "email": self.email,
            "display_name": self.display_name,
            "avatar_color": self.avatar_color,
            "newsletter": self.newsletter.as_deref().unwrap_or("off"),
            "personalize": self.personalize,
            "owner": self.owner,
        })
    }
}

enum CodeRequest {
    Send,
    /// A code was sent moments ago and is still the valid one; seconds until the next.
    Cooldown(i32),
    DailyLimit,
}

/// Stores the code without making it valid: that is `code_sent`, once the email was accepted.
/// Expired by an hour, not by `now()`: a check that started a moment earlier has an older clock.
async fn store_code(
    pool: &PgPool,
    email_norm: &str,
    hash: &[u8; 32],
) -> Result<CodeRequest, sqlx::Error> {
    // One statement, so concurrent requests for an address cannot both send.
    let stored = sqlx::query(
        "INSERT INTO login_codes AS c
           (email_norm, code_hash, expires_at, attempts, sent_at, window_started_at, sent_count)
         VALUES ($1, $2, now() - interval '1 hour', 0, now(), now(), 1)
         ON CONFLICT (email_norm) DO UPDATE
           SET code_hash = EXCLUDED.code_hash, expires_at = EXCLUDED.expires_at,
               attempts = 0, sent_at = now(),
               window_started_at = CASE WHEN c.window_started_at < now() - interval '24 hours'
                                        THEN now() ELSE c.window_started_at END,
               sent_count = CASE WHEN c.window_started_at < now() - interval '24 hours'
                                 THEN 1 ELSE c.sent_count + 1 END
         WHERE c.sent_at <= now() - make_interval(secs => $3)
           AND (c.window_started_at < now() - interval '24 hours' OR c.sent_count < $4)",
    )
    .bind(email_norm)
    .bind(&hash[..])
    .bind(f64::from(CODE_COOLDOWN_SECS))
    .bind(MAX_CODES_PER_DAY)
    .execute(pool)
    .await?
    .rows_affected();
    if stored == 1 {
        return Ok(CodeRequest::Send);
    }
    let wait: Option<i32> = sqlx::query_scalar(
        "SELECT ceil(extract(epoch FROM sent_at - now()) + $2)::int
           FROM login_codes WHERE email_norm = $1",
    )
    .bind(email_norm)
    .bind(f64::from(CODE_COOLDOWN_SECS))
    .fetch_optional(pool)
    .await?;
    Ok(match wait {
        Some(s) if s <= 0 => CodeRequest::DailyLimit,
        Some(s) => CodeRequest::Cooldown(s),
        None => CodeRequest::Cooldown(1),
    })
}

/// The email was accepted: from now on the code works. A code that nobody received can never be
/// tried, so a failed delivery may be repeated freely.
async fn code_sent(pool: &PgPool, email_norm: &str, hash: &[u8; 32]) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE login_codes SET expires_at = now() + make_interval(mins => $3)
          WHERE email_norm = $1 AND code_hash = $2",
    )
    .bind(email_norm)
    .bind(&hash[..])
    .bind(CODE_TTL_MIN)
    .execute(pool)
    .await?;
    Ok(())
}

/// After a failed delivery: drop the undelivered code and allow an immediate retry. It counts
/// towards the daily limit unless the email certainly did not go out.
async fn code_not_sent(pool: &PgPool, email_norm: &str, certain: bool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE login_codes SET expires_at = now() - interval '1 hour', sent_at = now() - interval '1 day',
                sent_count = sent_count - CASE WHEN $2 AND sent_count > 0 THEN 1 ELSE 0 END
          WHERE email_norm = $1",
    )
    .bind(email_norm)
    .bind(certain)
    .execute(pool)
    .await?;
    Ok(())
}

/// Checks a code. On success the code is consumed, the account is created if needed and a
/// session is stored; returns false for a wrong, used, expired or exhausted code.
async fn sign_in(
    pool: &PgPool,
    guesses: &LoginGuesses,
    network: &[u8; 32],
    email: &str,
    email_norm: &str,
    hash: &[u8; 32],
    session_hash: &[u8; 32],
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    // The row lock also keeps tries on one code in order for `guesses`.
    let stored: Option<([u8; 32], i32)> = sqlx::query_as(
        "SELECT code_hash, attempts FROM login_codes
          WHERE email_norm = $1 AND expires_at > now()
            FOR UPDATE",
    )
    .bind(email_norm)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((stored, attempts)) = stored else {
        return Ok(false);
    };
    if !guesses.may_try(&stored, network, attempts) {
        return Ok(false);
    }
    if !crypto::ct_eq(&stored, hash) {
        guesses.failed(&stored, network);
        sqlx::query("UPDATE login_codes SET attempts = attempts + 1 WHERE email_norm = $1")
            .bind(email_norm)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        return Ok(false);
    }
    sqlx::query("DELETE FROM login_codes WHERE email_norm = $1")
        .bind(email_norm)
        .execute(&mut *tx)
        .await?;
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (email, email_norm) VALUES ($1, $2)
         ON CONFLICT (email_norm) DO UPDATE SET last_login_at = now()
         RETURNING id",
    )
    .bind(email)
    .bind(email_norm)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at)
         VALUES ($1, $2, now() + make_interval(days => $3))",
    )
    .bind(&session_hash[..])
    .bind(user_id)
    .bind(SESSION_DAYS)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

async fn user_by_session(
    pool: &PgPool,
    token_hash: &[u8; 32],
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as(
        "SELECT u.id, u.email, u.email_norm, u.display_name, u.avatar_color, n.lang AS newsletter,
                u.personalize,
                EXISTS (SELECT 1 FROM site_owners o WHERE o.email_norm = u.email_norm) AS owner
           FROM sessions s
           JOIN users u ON u.id = s.user_id
           LEFT JOIN subscribers n ON n.email_norm = u.email_norm AND n.status = 'confirmed'
          WHERE s.token_hash = $1 AND s.expires_at > now()",
    )
    .bind(&token_hash[..])
    .fetch_optional(pool)
    .await
}

/// Extends a session at most once a day. Returns true when the cookie should be re-issued.
async fn extend_session(pool: &PgPool, token_hash: &[u8; 32]) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "UPDATE sessions SET last_seen_at = now(), expires_at = now() + make_interval(days => $2)
          WHERE token_hash = $1 AND last_seen_at < now() - interval '1 day'",
    )
    .bind(&token_hash[..])
    .bind(SESSION_DAYS)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

async fn delete_session(pool: &PgPool, token_hash: &[u8; 32]) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
        .bind(&token_hash[..])
        .execute(pool)
        .await?;
    Ok(())
}

/// Removes expired sessions and codes whose 24 h window is over.
pub async fn cleanup(pool: &PgPool) -> Result<(u64, u64), sqlx::Error> {
    let sessions = sqlx::query("DELETE FROM sessions WHERE expires_at < now()")
        .execute(pool)
        .await?
        .rows_affected();
    let codes = sqlx::query(
        "DELETE FROM login_codes
          WHERE expires_at < now() AND window_started_at < now() - interval '24 hours'",
    )
    .execute(pool)
    .await?
    .rows_affected();
    Ok((sessions, codes))
}

// ---- handlers ----

/// The signed-in user, if any.
pub(crate) async fn current_user(st: &AppState, headers: &HeaderMap) -> ApiResult<Option<User>> {
    let Some(token) = session_token(st, headers) else {
        return Ok(None);
    };
    Ok(user_by_session(&st.db, &crypto::token_hash(&token)).await?)
}

/// The signed-in user, if any, and the cookie to set again when the session was extended.
pub(crate) async fn active_user(
    st: &AppState,
    headers: &HeaderMap,
) -> ApiResult<(Option<User>, Option<HeaderValue>)> {
    let Some(token) = session_token(st, headers) else {
        return Ok((None, None));
    };
    let hash = crypto::token_hash(&token);
    let user = user_by_session(&st.db, &hash).await?;
    let cookie = match user {
        Some(_) if extend_session(&st.db, &hash).await? => Some(new_cookie(st, &token)),
        _ => None,
    };
    Ok((user, cookie))
}

pub(crate) fn set_cookie(resp: Response, cookie: Option<HeaderValue>) -> Response {
    match cookie {
        Some(c) => with_cookie(resp, c),
        None => resp,
    }
}

/// Which account the page shows (`ref` of the user object); left out by older pages.
#[derive(Deserialize)]
pub(crate) struct Shown {
    #[serde(rename = "for")]
    pub(crate) account: Option<String>,
}

/// The signed-in user for a change asked by a page showing `shown`, or 401 / 409.
pub(crate) async fn require_account(
    st: &AppState,
    headers: &HeaderMap,
    shown: Result<Query<Shown>, QueryRejection>,
) -> ApiResult<User> {
    let user = current_user(st, headers)
        .await?
        .ok_or(ApiError::Unauthorized)?;
    let Query(shown) = shown.map_err(|_| ApiError::BadRequest("invalid_query"))?;
    user.require_shown(&st.cfg.hash_secret, shown.account.as_deref())?;
    Ok(user)
}

/// The signed-in user, or 401.
async fn require_user(st: &AppState, headers: &HeaderMap) -> ApiResult<(User, [u8; 32])> {
    let token = session_token(st, headers).ok_or(ApiError::Unauthorized)?;
    let hash = crypto::token_hash(&token);
    let user = user_by_session(&st.db, &hash)
        .await?
        .ok_or(ApiError::Unauthorized)?;
    Ok((user, hash))
}

#[derive(Deserialize)]
struct CodeBody {
    email: String,
    lang: Option<String>,
}

async fn request_code(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    body: Result<Json<CodeBody>, JsonRejection>,
) -> ApiResult<Response> {
    require_same_origin(&st, &headers)?;
    let keys = rate_keys(&st, &v);
    if !st.limits.login_code.allow(&keys) {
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
    // In a task of its own: when the reader disconnects this handler is dropped, and that must not
    // happen between the email going out and its code becoming valid.
    let retry_after = tokio::spawn(send_code(st, keys, email, email_norm, lang))
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "login code task failed");
            ApiError::Internal
        })??;
    Ok((
        StatusCode::ACCEPTED,
        Json(json!({ "ok": true, "retry_after": retry_after })),
    )
        .into_response())
}

/// Stores and emails a new code; seconds until the next one may be asked for.
async fn send_code(
    st: AppState,
    keys: RateKeys,
    email: String,
    email_norm: String,
    lang: &'static str,
) -> ApiResult<i32> {
    let code = random_code();
    let hash = code_hash(&st.cfg.hash_secret, &email_norm, &code);
    // Reserved before the code is stored: a refused request must not replace a code in use.
    let asker = crypto::hmac_parts(
        &st.cfg.hash_secret,
        &[b"login-asker-v1", email_norm.as_bytes(), keys.network()],
    );
    let per_network = &st.limits.login_code_network;
    if !per_network.check(&asker, Instant::now()) {
        return Err(ApiError::TooManyRequests);
    }
    if let Err(e) = st.limits.mail.take(MailKind::LoginCode, keys.network()) {
        per_network.give_back(&asker);
        return Err(e.into());
    }
    let give_back = || {
        per_network.give_back(&asker);
        st.limits
            .mail
            .give_back(MailKind::LoginCode, keys.network());
    };
    match store_code(&st.db, &email_norm, &hash).await? {
        CodeRequest::DailyLimit => {
            give_back();
            Err(ApiError::TooManyRequests)
        }
        CodeRequest::Cooldown(s) => {
            give_back();
            Ok(s)
        }
        CodeRequest::Send => {
            st.limits.login_guesses.asked(&hash, keys.network());
            // Awaited, like the newsletter confirmation: every address gets the same
            // treatment here, so timing reveals nothing and the reader learns of a failure.
            let msg = mailer::login_code_email(&email, lang, &code, CODE_TTL_MIN);
            match tokio::time::timeout(mailer::SEND_TIMEOUT, st.mailer.send(&msg)).await {
                Ok(Ok(SendOutcome::Sent)) => {
                    code_sent(&st.db, &email_norm, &hash).await?;
                    tracing::info!("login code sent");
                }
                other => {
                    let not_sent = match other {
                        Ok(Err(e)) => {
                            tracing::error!(error = %e, "login code email failed");
                            e.not_sent()
                        }
                        Err(_) => {
                            tracing::error!("login code email timed out");
                            false
                        }
                        Ok(Ok(_)) => true,
                    };
                    if not_sent {
                        give_back();
                    }
                    code_not_sent(&st.db, &email_norm, not_sent).await?;
                    return Err(ApiError::Unavailable("email_unavailable"));
                }
            }
            Ok(CODE_COOLDOWN_SECS)
        }
    }
}

#[derive(Deserialize)]
struct VerifyBody {
    email: String,
    code: String,
}

async fn verify_code(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    body: Result<Json<VerifyBody>, JsonRejection>,
) -> ApiResult<Response> {
    require_same_origin(&st, &headers)?;
    let keys = rate_keys(&st, &v);
    if !st.limits.login_verify.allow(&keys) {
        return Err(ApiError::TooManyRequests);
    }
    let Json(body) = body.map_err(body_error)?;
    let (email, email_norm) =
        normalize_email(&body.email).ok_or(ApiError::BadRequest("invalid_email"))?;
    let code: String = body.code.chars().filter(|c| !c.is_whitespace()).collect();
    if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ApiError::BadRequest("invalid_code"));
    }
    let token = crypto::random_token();
    let session_hash = crypto::token_hash(&token);
    let hash = code_hash(&st.cfg.hash_secret, &email_norm, &code);
    let guesses = &st.limits.login_guesses;
    if !sign_in(
        &st.db,
        guesses,
        keys.network(),
        &email,
        &email_norm,
        &hash,
        &session_hash,
    )
    .await?
    {
        return Err(ApiError::BadRequest("invalid_code"));
    }
    // Replace, rather than orphan, a session this browser already had.
    if let Some(old) = session_token(&st, &headers) {
        delete_session(&st.db, &crypto::token_hash(&old)).await?;
    }
    let user = user_by_session(&st.db, &session_hash)
        .await?
        .ok_or(ApiError::Internal)?;
    tracing::info!("signed in");
    let resp = Json(json!({ "user": user.json(&st.cfg.hash_secret) })).into_response();
    Ok(with_cookie(resp, new_cookie(&st, &token)))
}

#[derive(Deserialize)]
struct LogoutBody {
    /// Also sign out every other device.
    #[serde(default)]
    all: bool,
}

async fn logout(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    q: Result<Query<Shown>, QueryRejection>,
    body: Result<Json<LogoutBody>, JsonRejection>,
) -> ApiResult<Response> {
    require_same_origin(&st, &headers)?;
    allow(&st, &st.limits.account, &v)?;
    let Json(body) = body.map_err(body_error)?;
    if let Some(token) = session_token(&st, &headers) {
        let hash = crypto::token_hash(&token);
        if body.all
            && let Some(user) = user_by_session(&st.db, &hash).await?
        {
            let Query(q) = q.map_err(|_| ApiError::BadRequest("invalid_query"))?;
            user.require_shown(&st.cfg.hash_secret, q.account.as_deref())?;
            sqlx::query("DELETE FROM sessions WHERE user_id = $1")
                .bind(user.id)
                .execute(&st.db)
                .await?;
        }
        delete_session(&st.db, &hash).await?;
    }
    let resp = Json(json!({ "ok": true })).into_response();
    Ok(with_cookie(resp, cleared_cookie(&st)))
}

/// `{"user": null}` rather than 401 when signed out: asking is not an error.
async fn get_me(State(st): State<AppState>, headers: HeaderMap, v: Visitor) -> ApiResult<Response> {
    allow(&st, &st.limits.account, &v)?;
    let Some(token) = session_token(&st, &headers) else {
        return Ok(Json(json!({ "user": null })).into_response());
    };
    let hash = crypto::token_hash(&token);
    let Some(user) = user_by_session(&st.db, &hash).await? else {
        let resp = Json(json!({ "user": null })).into_response();
        return Ok(with_cookie(resp, cleared_cookie(&st)));
    };
    let resp = Json(json!({ "user": user.json(&st.cfg.hash_secret) })).into_response();
    if extend_session(&st.db, &hash).await? {
        return Ok(with_cookie(resp, new_cookie(&st, &token)));
    }
    Ok(resp)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileBody {
    /// Empty string clears the name.
    display_name: Option<String>,
    avatar_color: Option<String>,
    /// `off`, `th` or `en`.
    newsletter: Option<String>,
    /// Turning this off also deletes the stored reading history.
    personalize: Option<bool>,
}

/// What the form showed before the reader changed it. In the query, not the body, so that a page
/// can send it to an API that does not know it yet.
#[derive(Deserialize)]
struct ProfileQuery {
    newsletter_was: Option<String>,
    #[serde(rename = "for")]
    account: Option<String>,
}

async fn patch_me(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    q: Result<Query<ProfileQuery>, QueryRejection>,
    body: Result<Json<ProfileBody>, JsonRejection>,
) -> ApiResult<Json<serde_json::Value>> {
    require_same_origin(&st, &headers)?;
    allow(&st, &st.limits.account, &v)?;
    let (user, session) = require_user(&st, &headers).await?;
    let Query(q) = q.map_err(|_| ApiError::BadRequest("invalid_query"))?;
    user.require_shown(&st.cfg.hash_secret, q.account.as_deref())?;
    let Json(body) = body.map_err(body_error)?;
    let name = body
        .display_name
        .as_deref()
        .map(clean_name)
        .transpose()
        .map_err(|()| ApiError::BadRequest("invalid_name"))?;
    if let Some(c) = body.avatar_color.as_deref()
        && !AVATAR_COLORS.contains(&c)
    {
        return Err(ApiError::BadRequest("invalid_color"));
    }
    if let Some(n) = body.newsletter.as_deref()
        && !matches!(n, "off" | "th" | "en")
    {
        return Err(ApiError::BadRequest("invalid_newsletter"));
    }

    let mut tx = st.db.begin().await?;
    // Also locks the row: the account cannot be deleted while the rest is written.
    let updated = sqlx::query(
        "UPDATE users SET display_name = CASE WHEN $2 THEN $3 ELSE display_name END,
                          avatar_color = COALESCE($4, avatar_color),
                          personalize = COALESCE($5, personalize)
          WHERE id = $1",
    )
    .bind(user.id)
    .bind(name.is_some())
    .bind(name.flatten())
    .bind(body.avatar_color)
    .bind(body.personalize)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if updated == 0 {
        // Deleted from another tab since `require_user`: write nothing.
        return Err(ApiError::Unauthorized);
    }
    if body.personalize == Some(false) {
        recommend::clear_reads(&mut *tx, user.id).await?;
    }
    if body.newsletter.is_some()
        && let Some(was) = q.newsletter_was.as_deref()
    {
        let now: Option<String> = sqlx::query_scalar(
            "SELECT lang FROM subscribers WHERE email_norm = $1 AND status = 'confirmed' FOR UPDATE",
        )
        .bind(&user.email_norm)
        .fetch_optional(&mut *tx)
        .await?;
        if now.as_deref().unwrap_or("off") != was {
            return Err(ApiError::Conflict("newsletter_changed"));
        }
    }
    match body.newsletter.as_deref() {
        None => {}
        // A sign-up still waiting for its confirmation link already shows as off; leave it alone.
        Some("off") => {
            sqlx::query(
                "UPDATE subscribers
                    SET status = 'unsubscribed', unsubscribed_at = now(),
                        confirm_token_hash = NULL, confirm_expires_at = NULL
                  WHERE email_norm = $1 AND status = 'confirmed'",
            )
            .bind(&user.email_norm)
            .execute(&mut *tx)
            .await?;
        }
        // Signing in proved ownership of the address, so no second confirmation email.
        Some(lang) => {
            sqlx::query(
                "INSERT INTO subscribers
                   (email, email_norm, lang, status, confirmed_at, unsubscribe_nonce)
                 VALUES ($1, $2, $3, 'confirmed', now(), $4)
                 ON CONFLICT (email_norm) DO UPDATE
                   SET lang = EXCLUDED.lang, status = 'confirmed',
                       confirmed_at = CASE WHEN subscribers.status = 'confirmed'
                                           THEN subscribers.confirmed_at ELSE now() END",
            )
            .bind(&user.email)
            .bind(&user.email_norm)
            .bind(lang)
            .bind(&crypto::random_bytes::<16>()[..])
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await?;
    let user = user_by_session(&st.db, &session)
        .await?
        .ok_or(ApiError::Unauthorized)?;
    Ok(Json(json!({ "user": user.json(&st.cfg.hash_secret) })))
}

#[derive(Deserialize)]
struct DeleteBody {
    /// Must repeat the account's address, so a stray request cannot delete an account.
    email: String,
}

/// Deletes the account, all its sessions, its reading history and its newsletter subscription.
async fn delete_me(
    State(st): State<AppState>,
    headers: HeaderMap,
    v: Visitor,
    body: Result<Json<DeleteBody>, JsonRejection>,
) -> ApiResult<Response> {
    require_same_origin(&st, &headers)?;
    allow(&st, &st.limits.account, &v)?;
    let (user, _) = require_user(&st, &headers).await?;
    let Json(body) = body.map_err(body_error)?;
    if normalize_email(&body.email).map(|(_, n)| n).as_deref() != Some(&user.email_norm) {
        return Err(ApiError::BadRequest("email_mismatch"));
    }
    let mut tx = st.db.begin().await?;
    // The account first: its row lock makes a settings change from another tab either finish
    // before this, or find the account gone.
    for sql in [
        "DELETE FROM users WHERE email_norm = $1",
        "DELETE FROM subscribers WHERE email_norm = $1",
        "DELETE FROM login_codes WHERE email_norm = $1",
    ] {
        sqlx::query(sql)
            .bind(&user.email_norm)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    tracing::info!("account deleted");
    let resp = Json(json!({ "ok": true })).into_response();
    Ok(with_cookie(resp, cleared_cookie(&st)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(clean_name("  สมชาย ใจดี "), Ok(Some("สมชาย ใจดี".into())));
        assert_eq!(clean_name("   "), Ok(None));
        assert_eq!(
            clean_name(&"ก".repeat(50)).map(|n| n.is_some()),
            Ok(true),
            "limit counts characters, not bytes"
        );
        assert!(clean_name(&"a".repeat(51)).is_err());
        assert!(clean_name("a\nb").is_err());
        assert!(clean_name("a\u{202E}b").is_err());
    }

    #[test]
    fn codes_are_six_digits() {
        for _ in 0..200 {
            let c = random_code();
            assert!(c.len() == 6 && c.bytes().all(|b| b.is_ascii_digit()));
        }
    }

    #[test]
    fn cookie_attributes() {
        let c = session_cookie("https://kuzop.com", "tok", 60);
        assert_eq!(
            c.to_str().unwrap(),
            "__Host-kuzop_session=tok; Path=/; Max-Age=60; HttpOnly; SameSite=Lax; Secure"
        );
        let c = session_cookie("http://127.0.0.1:8098", "tok", 60);
        assert!(!c.to_str().unwrap().contains("Secure"));
    }
}
