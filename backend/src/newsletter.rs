//! `send-newsletter` CLI: email confirmed subscribers about a story.

use std::time::Duration;

use sqlx::PgPool;

use crate::config::Config;
use crate::crypto;
use crate::db;
use crate::mailer::{self, MailError, Mailer, SendOutcome};
use crate::stories::StoryMeta;

pub const AUTOSEND_OFF: &str = "NEWSLETTER_AUTOSEND is not true; refusing to send (dry run only). Set NEWSLETTER_AUTOSEND=true for this one command to send.";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub recipients: usize,
    pub th: usize,
    pub en: usize,
    pub sent: usize,
    pub failed: usize,
    /// Unsubscribed or deleted their account while the send was running.
    pub skipped: usize,
    /// Left out: a digest they got already had the story.
    pub in_digest: usize,
    pub dry_run: bool,
}

pub fn story_url(cfg: &Config, story: &StoryMeta, lang: &str) -> String {
    let path = if lang == "en" {
        story
            .url_en
            .clone()
            .unwrap_or_else(|| format!("/en/posts/{}/", story.id))
    } else {
        story
            .url_th
            .clone()
            .unwrap_or_else(|| format!("/posts/{}/", story.id))
    };
    if path.starts_with("https://") || path.starts_with("http://") {
        path
    } else {
        format!("{}/{}", cfg.site_url, path.trim_start_matches('/'))
    }
}

pub fn story_title(story: &StoryMeta, lang: &str) -> String {
    let (primary, other) = if lang == "en" {
        (&story.title_en, &story.title_th)
    } else {
        (&story.title_th, &story.title_en)
    };
    primary
        .clone()
        .or_else(|| other.clone())
        .unwrap_or_else(|| story.id.clone())
}

pub fn unsubscribe_url(cfg: &Config, r: &db::Recipient) -> String {
    let token = crypto::make_unsubscribe_token(&cfg.hash_secret, r.id, &r.unsubscribe_nonce);
    format!(
        "{}/api/newsletter/unsubscribe?token={}&lang={}",
        cfg.site_url, token, r.lang
    )
}

/// Sends (or, when `dry_run`, only reports) the newsletter for `story`.
/// Each subscriber receives a given story at most once (tracked in `newsletter_sends`).
pub async fn send(
    pool: &PgPool,
    cfg: &Config,
    mailer: &Mailer,
    story: &StoryMeta,
    dry_run: bool,
    pause: Duration,
) -> Result<Summary, String> {
    let ids: Vec<String> = std::iter::once(&story.id)
        .chain(&story.former)
        .cloned()
        .collect();
    // The story's addresses as digests showed them, now and under its former ids.
    let urls = |lang: &str| -> Vec<String> {
        let former = story.former.iter().map(|id| {
            let old = StoryMeta {
                id: id.clone(),
                ..Default::default()
            };
            story_url(cfg, &old, lang)
        });
        std::iter::once(story_url(cfg, story, lang))
            .chain(former)
            .collect()
    };
    let (mut recipients, mut in_digest) = (Vec::new(), 0);
    for (r, had) in db::pending_recipients(pool, &ids, &urls("th"), &urls("en"))
        .await
        .map_err(|e| format!("database error: {e}"))?
    {
        // A language without a version of the story gets nothing: its link would not exist.
        if !crate::popular::available_in(story, &r.lang) {
            continue;
        }
        if had {
            in_digest += 1;
        } else {
            recipients.push(r);
        }
    }
    let mut s = Summary {
        in_digest,
        recipients: recipients.len(),
        th: recipients.iter().filter(|r| r.lang == "th").count(),
        en: recipients.iter().filter(|r| r.lang == "en").count(),
        dry_run,
        ..Default::default()
    };
    if dry_run {
        return Ok(s);
    }
    if !cfg.newsletter_autosend {
        return Err(AUTOSEND_OFF.into());
    }
    if !mailer.is_enabled() {
        return Err(
            "RESEND_API_KEY is not set; refusing to send (use the default dry run to preview)"
                .into(),
        );
    }
    for r in &recipients {
        if !db::is_confirmed(pool, r.id)
            .await
            .map_err(|e| format!("database error: {e}"))?
        {
            s.skipped += 1;
            continue;
        }
        let mut email = mailer::newsletter_email(
            &r.email,
            &r.lang,
            &story_title(story, &r.lang),
            &story_url(cfg, story, &r.lang),
            &unsubscribe_url(cfg, r),
        );
        email.idempotency_key = Some(format!("newsletter-{}-{}", story.id, r.id));
        let mut result = mailer.send(&email).await;
        if matches!(result, Err(MailError::RateLimited)) {
            tokio::time::sleep(Duration::from_secs(2)).await;
            result = mailer.send(&email).await;
        }
        match result {
            Ok(SendOutcome::Sent) => {
                db::mark_sent(pool, &story.id, r.id).await.map_err(|e| {
                    format!("database error after sending to subscriber {}: {e}", r.id)
                })?;
                s.sent += 1;
            }
            Ok(SendOutcome::Disabled) => s.failed += 1,
            Err(e) => {
                tracing::error!(subscriber_id = r.id, error = %e, "newsletter send failed");
                s.failed += 1;
            }
        }
        if !pause.is_zero() {
            tokio::time::sleep(pause).await;
        }
    }
    Ok(s)
}

/// Result of building a digest draft.
#[derive(Debug, PartialEq, Eq)]
pub struct DraftOutcome {
    pub id: i64,
    pub story_ids: Vec<String>,
    pub th_stories: usize,
    pub en_stories: usize,
}

fn digest_for(cfg: &Config, stories: &[StoryMeta], lang: &str) -> Option<db::DraftBody> {
    let items: Vec<mailer::DigestItem> = stories
        .iter()
        .filter(|m| crate::popular::available_in(m, lang))
        .map(|m| mailer::DigestItem {
            title: story_title(m, lang),
            url: story_url(cfg, m, lang),
        })
        .collect();
    if items.is_empty() {
        return None;
    }
    let (subject, html, text) = mailer::digest_body(lang, &items);
    Some(db::DraftBody {
        subject,
        html,
        text,
    })
}

/// Builds a digest draft of stories that are new since the catalog baseline and not
/// in any sent digest or sent on their own, plus `include` (explicit ids). Returns `None` when there is
/// nothing new. Never sends anything.
pub async fn create_digest_draft(
    pool: &PgPool,
    cfg: &Config,
    store: &crate::StoryStore,
    include: &[String],
) -> Result<Option<DraftOutcome>, String> {
    let dbe = |e: sqlx::Error| format!("database error: {e}");
    db::sync_catalog(pool, &store.ids()).await.map_err(dbe)?;
    let catalog = store.catalog();
    let former: Vec<(String, String)> = catalog
        .stories
        .values()
        .flat_map(|m| m.former.iter().map(|old| (m.id.clone(), old.clone())))
        .collect();
    let mut ids = db::unsent_new_stories(pool, &former).await.map_err(dbe)?;
    for id in include {
        if store.get(id).is_none() {
            return Err(format!("unknown story id '{id}' (not in STORIES_FILE)"));
        }
        if !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    // Stories removed from the site since they were first seen are dropped.
    let metas: Vec<StoryMeta> = ids.iter().filter_map(|id| store.get(id)).collect();
    if metas.is_empty() {
        return Ok(None);
    }
    let th = digest_for(cfg, &metas, "th");
    let en = digest_for(cfg, &metas, "en");
    let story_ids: Vec<String> = metas.iter().map(|m| m.id.clone()).collect();
    let id = db::create_draft(pool, &story_ids, th.as_ref(), en.as_ref())
        .await
        .map_err(dbe)?;
    Ok(Some(DraftOutcome {
        id,
        th_stories: metas
            .iter()
            .filter(|m| crate::popular::available_in(m, "th"))
            .count(),
        en_stories: metas
            .iter()
            .filter(|m| crate::popular::available_in(m, "en"))
            .count(),
        story_ids,
    }))
}

/// Preview HTML for one language with a dummy unsubscribe link.
pub fn preview_html(cfg: &Config, draft: &db::Draft, lang: &str) -> Option<String> {
    draft.body(lang).map(|b| {
        let url = format!(
            "{}/api/newsletter/unsubscribe?token=PREVIEW&lang={lang}",
            cfg.site_url
        );
        mailer::personalize_digest(
            "preview@example.invalid",
            &b.subject,
            &b.html,
            &b.text,
            &url,
        )
        .html
    })
}

/// Sends a stored draft to confirmed subscribers (each at most once). Dry run unless
/// `dry_run` is false AND `NEWSLETTER_AUTOSEND=true`. Subscribers whose language has
/// no stories in the draft are skipped.
pub async fn send_draft(
    pool: &PgPool,
    cfg: &Config,
    mailer: &Mailer,
    store: &crate::StoryStore,
    draft_id: i64,
    dry_run: bool,
    pause: Duration,
) -> Result<Summary, String> {
    let dbe = |e: sqlx::Error| format!("database error: {e}");
    let draft = db::get_draft(pool, draft_id)
        .await
        .map_err(dbe)?
        .ok_or_else(|| format!("draft {draft_id} not found"))?;
    if draft.status == "superseded" || draft.status == "sent" {
        return Err(format!(
            "draft {draft_id} is {}; create a new draft",
            draft.status
        ));
    }
    let ids = store.with_former(&draft.story_ids);
    let already = db::sent_since_draft(pool, draft_id, &ids)
        .await
        .map_err(dbe)?;
    if !already.is_empty() {
        return Err(format!(
            "already sent with send-newsletter since draft {draft_id} was made: {}; create a new draft",
            already.join(", ")
        ));
    }
    let recipients: Vec<db::Recipient> = db::draft_recipients(pool, draft_id)
        .await
        .map_err(dbe)?
        .into_iter()
        .filter(|r| draft.body(&r.lang).is_some())
        .collect();
    let mut s = Summary {
        recipients: recipients.len(),
        th: recipients.iter().filter(|r| r.lang == "th").count(),
        en: recipients.iter().filter(|r| r.lang == "en").count(),
        dry_run,
        ..Default::default()
    };
    if dry_run {
        return Ok(s);
    }
    if !cfg.newsletter_autosend {
        return Err(AUTOSEND_OFF.into());
    }
    if !mailer.is_enabled() {
        return Err("RESEND_API_KEY is not set; refusing to send".into());
    }
    db::set_draft_status(pool, draft_id, "sending")
        .await
        .map_err(dbe)?;
    for r in &recipients {
        let Some(body) = draft.body(&r.lang) else {
            continue;
        };
        if !db::is_confirmed(pool, r.id).await.map_err(dbe)? {
            s.skipped += 1;
            continue;
        }
        let mut email = mailer::personalize_digest(
            &r.email,
            &body.subject,
            &body.html,
            &body.text,
            &unsubscribe_url(cfg, r),
        );
        email.idempotency_key = Some(format!("digest-{draft_id}-{}", r.id));
        let mut result = mailer.send(&email).await;
        if matches!(result, Err(MailError::RateLimited)) {
            tokio::time::sleep(Duration::from_secs(2)).await;
            result = mailer.send(&email).await;
        }
        match result {
            Ok(SendOutcome::Sent) => {
                db::mark_draft_sent(pool, draft_id, r.id)
                    .await
                    .map_err(dbe)?;
                s.sent += 1;
            }
            Ok(SendOutcome::Disabled) => s.failed += 1,
            Err(e) => {
                tracing::error!(subscriber_id = r.id, error = %e, "digest send failed");
                s.failed += 1;
            }
        }
        if !pause.is_zero() {
            tokio::time::sleep(pause).await;
        }
    }
    if s.failed == 0 {
        db::set_draft_status(pool, draft_id, "sent")
            .await
            .map_err(dbe)?;
    }
    Ok(s)
}
