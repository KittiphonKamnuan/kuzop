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

/// Applies counter deltas to the lifetime totals and to today's (UTC) aggregate.
/// Returns the new lifetime (views, claps).
async fn bump_stats(
    tx: &mut Transaction<'_, Postgres>,
    story_id: &str,
    views: i64,
    claps: i64,
    clappers: i64,
) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query(
        "INSERT INTO story_daily (day, story_id, views, claps, clappers)
         VALUES ((now() AT TIME ZONE 'UTC')::date, $1, $2, $3, $4)
         ON CONFLICT (day, story_id) DO UPDATE
           SET views = story_daily.views + EXCLUDED.views,
               claps = story_daily.claps + EXCLUDED.claps,
               clappers = story_daily.clappers + EXCLUDED.clappers",
    )
    .bind(story_id)
    .bind(views)
    .bind(claps)
    .bind(clappers)
    .execute(&mut **tx)
    .await?;
    sqlx::query_as::<_, (i64, i64)>(
        "INSERT INTO story_stats (story_id, views, claps, clappers) VALUES ($1, $2, $3, $4)
         ON CONFLICT (story_id) DO UPDATE
           SET views = story_stats.views + EXCLUDED.views,
               claps = story_stats.claps + EXCLUDED.claps,
               clappers = story_stats.clappers + EXCLUDED.clappers,
               updated_at = now()
         RETURNING views, claps",
    )
    .bind(story_id)
    .bind(views)
    .bind(claps)
    .bind(clappers)
    .fetch_one(&mut **tx)
    .await
}

async fn totals_in(
    tx: &mut Transaction<'_, Postgres>,
    story_id: &str,
) -> Result<(i64, i64), sqlx::Error> {
    Ok(
        sqlx::query_as::<_, (i64, i64)>("SELECT views, claps FROM story_stats WHERE story_id = $1")
            .bind(story_id)
            .fetch_optional(&mut **tx)
            .await?
            .unwrap_or((0, 0)),
    )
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

/// Counts a view unless this daily visitor hash already viewed the story.
/// Returns the story's lifetime (views, claps) after the update.
pub async fn record_view(
    pool: &PgPool,
    story_id: &str,
    visitor_hash: &[u8; 32],
) -> Result<(i64, i64), sqlx::Error> {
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
    let totals = if inserted == 1 {
        bump_stats(&mut tx, story_id, 1, 0, 0).await?
    } else {
        totals_in(&mut tx, story_id).await?
    };
    tx.commit().await?;
    Ok(totals)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClapResult {
    pub views: i64,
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
    let (views, total) = if added > 0 {
        sqlx::query(
            "UPDATE clap_visitors SET claps = claps + $3, updated_at = now()
             WHERE story_id = $1 AND visitor_hash = $2",
        )
        .bind(story_id)
        .bind(&visitor_hash[..])
        .bind(added)
        .execute(&mut *tx)
        .await?;
        let new_clapper = i64::from(current == 0);
        bump_stats(&mut tx, story_id, 0, i64::from(added), new_clapper).await?
    } else {
        totals_in(&mut tx, story_id).await?
    };
    tx.commit().await?;
    Ok(ClapResult {
        views,
        total,
        mine: current + added,
        added,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Window {
    Days7,
    Days30,
    All,
}

/// (story_id, views, claps, clappers) aggregated over a window, highest activity first.
/// Bounded by `cap` rows; language filtering happens in the caller.
pub async fn popular(
    pool: &PgPool,
    window: Window,
    cap: i64,
) -> Result<Vec<(String, i64, i64, i64)>, sqlx::Error> {
    match window {
        Window::All => {
            sqlx::query_as(
                "SELECT story_id, views, claps, clappers FROM story_stats
                  WHERE views > 0 OR clappers > 0
                  ORDER BY (views + 5 * clappers) DESC, views DESC, story_id LIMIT $1",
            )
            .bind(cap)
            .fetch_all(pool)
            .await
        }
        Window::Days7 | Window::Days30 => {
            let days: i32 = if window == Window::Days7 { 7 } else { 30 };
            sqlx::query_as(
                "SELECT story_id, views, claps, clappers FROM (
                   SELECT story_id, sum(views)::bigint AS views, sum(claps)::bigint AS claps,
                          sum(clappers)::bigint AS clappers
                     FROM story_daily
                    WHERE day > (now() AT TIME ZONE 'UTC')::date - $2
                    GROUP BY story_id
                 ) w
                 WHERE views > 0 OR clappers > 0
                 ORDER BY (views + 5 * clappers) DESC, views DESC, story_id LIMIT $1",
            )
            .bind(cap)
            .bind(days)
            .fetch_all(pool)
            .await
        }
    }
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
    /// Nothing to do: a confirmation was sent very recently.
    Nothing,
}

/// Starts or repeats a subscription. An address that is already confirmed keeps its status and
/// language but gets the email too: otherwise a failed or slow send would tell a stranger which
/// addresses are subscribed.
pub async fn subscribe(
    pool: &PgPool,
    email: &str,
    email_norm: &str,
    lang: &str,
    confirm_token_hash: &[u8; 32],
    unsubscribe_nonce: &[u8; 16],
) -> Result<SubscribeAction, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let existing = sqlx::query_as::<_, (i64, bool)>(
        "SELECT id,
                (confirm_sent_at IS NULL
                 OR status = 'unsubscribed'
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
        Some((_, false)) => SubscribeAction::Nothing,
        Some((id, true)) => {
            sqlx::query(
                "UPDATE subscribers
                    SET status = CASE WHEN status = 'confirmed' THEN status ELSE 'pending' END,
                        lang = CASE WHEN status = 'confirmed' THEN lang ELSE $2 END,
                        confirm_token_hash = $3,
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

/// After a failed delivery: allow an immediate retry.
pub async fn confirmation_not_sent(
    pool: &PgPool,
    confirm_token_hash: &[u8; 32],
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE subscribers SET confirm_sent_at = NULL WHERE confirm_token_hash = $1")
        .bind(&confirm_token_hash[..])
        .execute(pool)
        .await?;
    Ok(())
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

/// Confirmed subscribers that have not yet received the story, and how many more are left out
/// because a digest they got had it. `ids` are all ids the story has or had; `urls_th` and
/// `urls_en` are its addresses as a digest in that language would show them.
pub async fn pending_recipients(
    pool: &PgPool,
    ids: &[String],
    urls_th: &[String],
    urls_en: &[String],
) -> Result<Vec<(Recipient, bool)>, sqlx::Error> {
    // A digest can list a story that only the other language has, so the text is checked: the
    // address is on a line of its own there.
    let rows = sqlx::query_as::<_, (i64, String, String, Vec<u8>, bool)>(
        "SELECT s.id, s.email, s.lang, s.unsubscribe_nonce,
                EXISTS (SELECT 1 FROM newsletter_draft_sends ds
                          JOIN newsletter_drafts d ON d.id = ds.draft_id,
                               unnest(CASE WHEN s.lang = 'en' THEN $3::text[] ELSE $2::text[] END) AS u(url)
                         WHERE ds.subscriber_id = s.id AND d.story_ids && $1::text[]
                           AND strpos(CASE WHEN s.lang = 'en' THEN d.text_en ELSE d.text_th END,
                                      chr(10) || '  ' || u.url || chr(10)) > 0) AS in_digest
           FROM subscribers s
          WHERE s.status = 'confirmed'
            AND NOT EXISTS (SELECT 1 FROM newsletter_sends n
                             WHERE n.story_id = ANY($1::text[]) AND n.subscriber_id = s.id)
          ORDER BY s.id",
    )
    .bind(ids)
    .bind(urls_th)
    .bind(urls_en)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, email, lang, unsubscribe_nonce, in_digest)| {
            let r = Recipient {
                id,
                email,
                lang,
                unsubscribe_nonce,
            };
            (r, in_digest)
        })
        .collect())
}

/// Whether a recipient is still subscribed; asked right before each email of a long send.
pub async fn is_confirmed(pool: &PgPool, subscriber_id: i64) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM subscribers WHERE id = $1 AND status = 'confirmed')",
    )
    .bind(subscriber_id)
    .fetch_one(pool)
    .await
}

/// Does nothing when the subscriber was deleted meanwhile.
pub async fn mark_sent(
    pool: &PgPool,
    story_id: &str,
    subscriber_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO newsletter_sends (story_id, subscriber_id)
         SELECT $1, id FROM subscribers WHERE id = $2 FOR KEY SHARE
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
          WHERE status = 'pending' AND confirmed_at IS NULL AND unsubscribed_at IS NULL
            AND confirm_expires_at < now() - interval '5 days'",
    )
    .execute(pool)
    .await?
    .rows_affected();
    Ok((views, subs))
}

/// Someone who had unsubscribed was signed up again, but the link was never opened: put the
/// unsubscribe record back. Deleting the row would forget that the person had opted out.
pub async fn restore_unsubscribed(pool: &PgPool) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query(
        "UPDATE subscribers
            SET status = 'unsubscribed', unsubscribed_at = COALESCE(unsubscribed_at, now()),
                confirm_token_hash = NULL, confirm_expires_at = NULL
          WHERE status = 'pending'
            AND (confirmed_at IS NOT NULL OR unsubscribed_at IS NOT NULL)
            AND confirm_expires_at < now() - interval '5 days'",
    )
    .execute(pool)
    .await?
    .rows_affected())
}

/// Records story ids from STORIES_FILE. The very first sync marks every id as
/// baseline (published before digests existed); later new ids are candidates.
/// Returns the number of newly seen ids.
pub async fn sync_catalog(pool: &PgPool, ids: &[String]) -> Result<u64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    // Serialize concurrent syncs (server reloader and CLI) so the baseline decision is atomic.
    sqlx::query("LOCK TABLE story_catalog IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *tx)
        .await?;
    let empty: bool = sqlx::query_scalar("SELECT NOT EXISTS (SELECT 1 FROM story_catalog)")
        .fetch_one(&mut *tx)
        .await?;
    let n = sqlx::query(
        "INSERT INTO story_catalog (story_id, baseline)
         SELECT unnest($1::text[]), $2
         ON CONFLICT (story_id) DO NOTHING",
    )
    .bind(ids)
    .bind(empty)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(n)
}

/// Non-baseline catalog ids not included in any sent digest nor sent on their own with
/// `send-newsletter`, oldest first. `former` pairs a story id with an id it had before: what
/// happened under that one counts too.
pub async fn unsent_new_stories(
    pool: &PgPool,
    former: &[(String, String)],
) -> Result<Vec<String>, sqlx::Error> {
    let (now, old): (Vec<&str>, Vec<&str>) =
        former.iter().map(|(a, b)| (a.as_str(), b.as_str())).unzip();
    sqlx::query_scalar(
        "SELECT c.story_id FROM story_catalog c
          WHERE NOT c.baseline
            AND NOT EXISTS (
              SELECT 1 FROM (SELECT c.story_id AS id
                             UNION ALL
                             SELECT f.old FROM unnest($1::text[], $2::text[]) AS f(now, old)
                              WHERE f.now = c.story_id) k
               WHERE EXISTS (SELECT 1 FROM story_catalog b
                              WHERE b.story_id = k.id AND b.baseline)
                  OR EXISTS (SELECT 1 FROM newsletter_drafts d
                              WHERE d.status IN ('sending', 'sent') AND k.id = ANY(d.story_ids))
                  OR EXISTS (SELECT 1 FROM newsletter_sends n WHERE n.story_id = k.id))
          ORDER BY c.first_seen_at, c.story_id",
    )
    .bind(now)
    .bind(old)
    .fetch_all(pool)
    .await
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DraftBody {
    pub subject: String,
    pub html: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    pub id: i64,
    pub status: String,
    pub story_ids: Vec<String>,
    pub th: Option<DraftBody>,
    pub en: Option<DraftBody>,
}

impl Draft {
    pub fn body(&self, lang: &str) -> Option<&DraftBody> {
        if lang == "en" {
            self.en.as_ref()
        } else {
            self.th.as_ref()
        }
    }
}

/// Stores a new draft and marks older unsent drafts as superseded. Returns its id.
pub async fn create_draft(
    pool: &PgPool,
    story_ids: &[String],
    th: Option<&DraftBody>,
    en: Option<&DraftBody>,
) -> Result<i64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE newsletter_drafts SET status = 'superseded' WHERE status = 'draft'")
        .execute(&mut *tx)
        .await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO newsletter_drafts
           (story_ids, subject_th, html_th, text_th, subject_en, html_en, text_en)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(story_ids)
    .bind(th.map(|b| b.subject.as_str()))
    .bind(th.map(|b| b.html.as_str()))
    .bind(th.map(|b| b.text.as_str()))
    .bind(en.map(|b| b.subject.as_str()))
    .bind(en.map(|b| b.html.as_str()))
    .bind(en.map(|b| b.text.as_str()))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(id)
}

type DraftRow = (
    i64,
    String,
    Vec<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

pub async fn get_draft(pool: &PgPool, id: i64) -> Result<Option<Draft>, sqlx::Error> {
    let row: Option<DraftRow> = sqlx::query_as(
        "SELECT id, status, story_ids, subject_th, html_th, text_th, subject_en, html_en, text_en
           FROM newsletter_drafts WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    fn body(s: Option<String>, h: Option<String>, t: Option<String>) -> Option<DraftBody> {
        match (s, h, t) {
            (Some(subject), Some(html), Some(text)) => Some(DraftBody {
                subject,
                html,
                text,
            }),
            _ => None,
        }
    }
    Ok(
        row.map(|(id, status, story_ids, st, ht, tt, se, he, te)| Draft {
            id,
            status,
            story_ids,
            th: body(st, ht, tt),
            en: body(se, he, te),
        }),
    )
}

/// Stories of an unsent draft that went out on their own after the draft was made. `ids` are all
/// ids those stories have or had.
pub async fn sent_since_draft(
    pool: &PgPool,
    id: i64,
    ids: &[String],
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT DISTINCT n.story_id
           FROM newsletter_drafts d
           JOIN newsletter_sends n ON n.story_id = ANY($2::text[]) AND n.sent_at > d.created_at
          WHERE d.id = $1 AND d.status = 'draft'
          ORDER BY n.story_id",
    )
    .bind(id)
    .bind(ids)
    .fetch_all(pool)
    .await
}

pub async fn set_draft_status(pool: &PgPool, id: i64, status: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE newsletter_drafts
            SET status = $2, sent_at = CASE WHEN $2 = 'sent' THEN now() ELSE sent_at END
          WHERE id = $1",
    )
    .bind(id)
    .bind(status)
    .execute(pool)
    .await?;
    Ok(())
}

/// Confirmed subscribers that have not yet received the given draft.
pub async fn draft_recipients(pool: &PgPool, draft_id: i64) -> Result<Vec<Recipient>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (i64, String, String, Vec<u8>)>(
        "SELECT s.id, s.email, s.lang, s.unsubscribe_nonce
           FROM subscribers s
          WHERE s.status = 'confirmed'
            AND NOT EXISTS (SELECT 1 FROM newsletter_draft_sends n
                             WHERE n.draft_id = $1 AND n.subscriber_id = s.id)
          ORDER BY s.id",
    )
    .bind(draft_id)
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

/// Does nothing when the subscriber was deleted meanwhile.
pub async fn mark_draft_sent(
    pool: &PgPool,
    draft_id: i64,
    subscriber_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO newsletter_draft_sends (draft_id, subscriber_id)
         SELECT $1, id FROM subscribers WHERE id = $2 FOR KEY SHARE
         ON CONFLICT DO NOTHING",
    )
    .bind(draft_id)
    .bind(subscriber_id)
    .execute(pool)
    .await?;
    Ok(())
}
