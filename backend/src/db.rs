//! Database access. All counter updates run in transactions with row locks or
//! upserts so concurrent requests cannot lose or double-count updates.

use std::collections::HashMap;
use std::time::Duration;

use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{Postgres, Transaction};

pub const MAX_CLAPS_PER_VISITOR: i32 = 50;
const CONFIRM_TTL_HOURS: i32 = 48;
/// Minimum gap between confirmation emails to the same address (anti mail-bombing).
const CONFIRM_RESEND_COOLDOWN_MIN: i32 = 10;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

pub async fn connect(url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect(url)
        .await
}

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    MIGRATOR.run(pool).await
}

pub async fn ping(pool: &PgPool) -> bool {
    matches!(
        tokio::time::timeout(
            Duration::from_secs(2),
            sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(pool)
        )
        .await,
        Ok(Ok(1))
    )
}

async fn bump_stats(
    tx: &mut Transaction<'_, Postgres>,
    story_id: &str,
    views: i64,
    claps: i64,
) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as::<_, (i64, i64)>(
        "INSERT INTO story_stats (story_id, views, claps) VALUES ($1, $2, $3)
         ON CONFLICT (story_id) DO UPDATE
           SET views = story_stats.views + EXCLUDED.views,
               claps = story_stats.claps + EXCLUDED.claps,
               updated_at = now()
         RETURNING views, claps",
    )
    .bind(story_id)
    .bind(views)
    .bind(claps)
    .fetch_one(&mut **tx)
    .await
}

pub async fn story_totals(pool: &PgPool, story_id: &str) -> Result<(i64, i64), sqlx::Error> {
    Ok(
        sqlx::query_as::<_, (i64, i64)>("SELECT views, claps FROM story_stats WHERE story_id = $1")
            .bind(story_id)
            .fetch_optional(pool)
            .await?
            .unwrap_or((0, 0)),
    )
}

/// Counts a view unless this daily visitor hash already viewed the story. Returns total views.
pub async fn record_view(
    pool: &PgPool,
    story_id: &str,
    visitor_hash: &[u8; 32],
) -> Result<i64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let inserted = sqlx::query(
        "INSERT INTO view_dedupe (story_id, visitor_hash) VALUES ($1, $2)
         ON CONFLICT (story_id, visitor_hash) DO NOTHING",
    )
    .bind(story_id)
    .bind(&visitor_hash[..])
    .execute(&mut *tx)
    .await?
    .rows_affected();
    let views = if inserted == 1 {
        bump_stats(&mut tx, story_id, 1, 0).await?.0
    } else {
        sqlx::query_scalar::<_, i64>("SELECT views FROM story_stats WHERE story_id = $1")
            .bind(story_id)
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or(0)
    };
    tx.commit().await?;
    Ok(views)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClapResult {
    pub total: i64,
    pub mine: i32,
    pub added: i32,
}

/// Adds up to `count` claps, never letting one visitor exceed 50 per story.
pub async fn add_claps(
    pool: &PgPool,
    story_id: &str,
    visitor_hash: &[u8; 32],
    count: i32,
) -> Result<ClapResult, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO clap_visitors (story_id, visitor_hash) VALUES ($1, $2)
         ON CONFLICT (story_id, visitor_hash) DO NOTHING",
    )
    .bind(story_id)
    .bind(&visitor_hash[..])
    .execute(&mut *tx)
    .await?;
    let current: i32 = sqlx::query_scalar(
        "SELECT claps FROM clap_visitors WHERE story_id = $1 AND visitor_hash = $2 FOR UPDATE",
    )
    .bind(story_id)
    .bind(&visitor_hash[..])
    .fetch_one(&mut *tx)
    .await?;
    let added = count.clamp(0, (MAX_CLAPS_PER_VISITOR - current).max(0));
    let total = if added > 0 {
        sqlx::query(
            "UPDATE clap_visitors SET claps = claps + $3, updated_at = now()
             WHERE story_id = $1 AND visitor_hash = $2",
        )
        .bind(story_id)
        .bind(&visitor_hash[..])
        .bind(added)
        .execute(&mut *tx)
        .await?;
        bump_stats(&mut tx, story_id, 0, i64::from(added)).await?.1
    } else {
        sqlx::query_scalar::<_, i64>("SELECT claps FROM story_stats WHERE story_id = $1")
            .bind(story_id)
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or(0)
    };
    tx.commit().await?;
    Ok(ClapResult {
        total,
        mine: current + added,
        added,
    })
}

pub async fn stats(
    pool: &PgPool,
    ids: &[String],
) -> Result<HashMap<String, (i64, i64)>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, i64, i64)>(
        "SELECT story_id, views, claps FROM story_stats WHERE story_id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(id, v, c)| (id, (v, c))).collect())
}

#[derive(Debug, PartialEq, Eq)]
pub enum SubscribeAction {
    /// A (new) confirmation email should be sent; carries the subscriber's lang.
    SendConfirmation,
    /// Nothing to do (already confirmed, or a confirmation was sent very recently).
    Nothing,
}

pub async fn subscribe(
    pool: &PgPool,
    email: &str,
    email_norm: &str,
    lang: &str,
    confirm_token_hash: &[u8; 32],
    unsubscribe_nonce: &[u8; 16],
) -> Result<SubscribeAction, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let existing = sqlx::query_as::<_, (i64, String, bool)>(
        "SELECT id, status,
                (confirm_sent_at IS NULL
                 OR confirm_sent_at < now() - make_interval(mins => $2)) AS may_resend
         FROM subscribers WHERE email_norm = $1 FOR UPDATE",
    )
    .bind(email_norm)
    .bind(CONFIRM_RESEND_COOLDOWN_MIN)
    .fetch_optional(&mut *tx)
    .await?;

    let action = match existing {
        None => {
            let inserted = sqlx::query(
                "INSERT INTO subscribers
                   (email, email_norm, lang, status, confirm_token_hash, confirm_expires_at,
                    confirm_sent_at, unsubscribe_nonce)
                 VALUES ($1, $2, $3, 'pending', $4, now() + make_interval(hours => $5), now(), $6)
                 ON CONFLICT (email_norm) DO NOTHING",
            )
            .bind(email)
            .bind(email_norm)
            .bind(lang)
            .bind(&confirm_token_hash[..])
            .bind(CONFIRM_TTL_HOURS)
            .bind(&unsubscribe_nonce[..])
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if inserted == 1 {
                SubscribeAction::SendConfirmation
            } else {
                // Lost a race with a concurrent request for the same address.
                SubscribeAction::Nothing
            }
        }
        Some((_, status, _)) if status == "confirmed" => SubscribeAction::Nothing,
        Some((_, _, false)) => SubscribeAction::Nothing,
        Some((id, _, true)) => {
            sqlx::query(
                "UPDATE subscribers
                    SET status = 'pending', lang = $2, confirm_token_hash = $3,
                        confirm_expires_at = now() + make_interval(hours => $4),
                        confirm_sent_at = now()
                  WHERE id = $1",
            )
            .bind(id)
            .bind(lang)
            .bind(&confirm_token_hash[..])
            .bind(CONFIRM_TTL_HOURS)
            .execute(&mut *tx)
            .await?;
            SubscribeAction::SendConfirmation
        }
    };
    tx.commit().await?;
    Ok(action)
}

/// Confirms a pending subscriber by token hash. Clicking the link again before it
/// expires still succeeds (mail scanners often pre-fetch links). Returns the lang.
pub async fn confirm(pool: &PgPool, token_hash: &[u8; 32]) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "UPDATE subscribers
            SET status = 'confirmed', confirmed_at = COALESCE(
                  CASE WHEN status = 'confirmed' THEN confirmed_at END, now())
          WHERE confirm_token_hash = $1
            AND status IN ('pending', 'confirmed')
            AND confirm_expires_at > now()
          RETURNING lang",
    )
    .bind(&token_hash[..])
    .fetch_optional(pool)
    .await
}

/// Unsubscribes the subscriber identified by a verified unsubscribe token. Returns the lang.
pub async fn unsubscribe(
    pool: &PgPool,
    secret: &[u8],
    id: i64,
    mac: &[u8; 32],
) -> Result<Option<String>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row = sqlx::query_as::<_, (Vec<u8>, String)>(
        "SELECT unsubscribe_nonce, lang FROM subscribers WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((nonce, lang)) = row else {
        return Ok(None);
    };
    if !crate::crypto::verify_unsubscribe_mac(secret, id, &nonce, mac) {
        return Ok(None);
    }
    sqlx::query(
        "UPDATE subscribers
            SET status = 'unsubscribed', unsubscribed_at = now(),
                confirm_token_hash = NULL, confirm_expires_at = NULL
          WHERE id = $1 AND status <> 'unsubscribed'",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(lang))
}

#[derive(Debug, Clone)]
pub struct Recipient {
    pub id: i64,
    pub email: String,
    pub lang: String,
    pub unsubscribe_nonce: Vec<u8>,
}

/// Confirmed subscribers that have not yet received the given story.
pub async fn pending_recipients(
    pool: &PgPool,
    story_id: &str,
) -> Result<Vec<Recipient>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (i64, String, String, Vec<u8>)>(
        "SELECT s.id, s.email, s.lang, s.unsubscribe_nonce
           FROM subscribers s
          WHERE s.status = 'confirmed'
            AND NOT EXISTS (SELECT 1 FROM newsletter_sends n
                             WHERE n.story_id = $1 AND n.subscriber_id = s.id)
          ORDER BY s.id",
    )
    .bind(story_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, email, lang, unsubscribe_nonce)| Recipient {
            id,
            email,
            lang,
            unsubscribe_nonce,
        })
        .collect())
}

pub async fn mark_sent(
    pool: &PgPool,
    story_id: &str,
    subscriber_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO newsletter_sends (story_id, subscriber_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(story_id)
    .bind(subscriber_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Removes expired de-duplication rows and never-confirmed subscribers.
pub async fn cleanup(pool: &PgPool) -> Result<(u64, u64), sqlx::Error> {
    let views = sqlx::query("DELETE FROM view_dedupe WHERE seen_at < now() - interval '48 hours'")
        .execute(pool)
        .await?
        .rows_affected();
    let subs = sqlx::query(
        "DELETE FROM subscribers
          WHERE status = 'pending' AND confirmed_at IS NULL
            AND confirm_expires_at < now() - interval '5 days'",
    )
    .execute(pool)
    .await?
    .rows_affected();
    Ok((views, subs))
}
