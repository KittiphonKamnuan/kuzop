//! `send-newsletter` CLI: email confirmed subscribers about a story.

use std::time::Duration;

use sqlx::PgPool;

use crate::config::Config;
use crate::crypto;
use crate::db;
use crate::mailer::{self, MailError, Mailer, SendOutcome};
use crate::stories::StoryMeta;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub recipients: usize,
    pub th: usize,
    pub en: usize,
    pub sent: usize,
    pub failed: usize,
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
    let recipients = db::pending_recipients(pool, &story.id)
        .await
        .map_err(|e| format!("database error: {e}"))?;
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
    if !mailer.is_enabled() {
        return Err(
            "RESEND_API_KEY is not set; refusing to send (use the default dry run to preview)"
                .into(),
        );
    }
    for r in &recipients {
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
