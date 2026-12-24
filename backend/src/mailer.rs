//! Outgoing email via the Resend HTTP API.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;

/// Below the request timeout, so a slow provider still gets a proper error response.
pub const SEND_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutgoingEmail {
    pub to: String,
    pub subject: String,
    pub html: String,
    pub text: String,
    pub headers: Vec<(String, String)>,
    pub idempotency_key: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SendOutcome {
    Sent,
    Disabled,
}

#[derive(Debug)]
pub enum MailError {
    /// Provider asked us to slow down (HTTP 429).
    RateLimited,
    /// The provider was not reached.
    Http(String),
    /// The connection failed later on; the email may have been accepted.
    Unknown(String),
    Status(u16, String),
}

impl std::fmt::Display for MailError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MailError::RateLimited => write!(f, "rate limited by email provider"),
            MailError::Http(e) | MailError::Unknown(e) => write!(f, "email request failed: {e}"),
            MailError::Status(s, body) => write!(f, "email provider returned {s}: {body}"),
        }
    }
}

impl std::error::Error for MailError {}

impl MailError {
    /// The email certainly did not go out.
    pub fn not_sent(&self) -> bool {
        !matches!(self, MailError::Unknown(_))
    }
}

#[derive(Clone)]
pub enum Mailer {
    /// No API key configured: nothing is sent.
    Disabled,
    Resend {
        client: reqwest::Client,
        api_key: Arc<str>,
        from: Arc<str>,
        api_base: Arc<str>,
    },
    /// Captures emails in memory. Intended for tests.
    Memory(Arc<Mutex<Vec<OutgoingEmail>>>),
}

impl Mailer {
    pub fn resend(api_key: String, from: String, api_base: String) -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .connect_timeout(Duration::from_secs(5))
            .user_agent(concat!("kuzop-api/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| format!("cannot build HTTP client: {e}"))?;
        Ok(Mailer::Resend {
            client,
            api_key: api_key.into(),
            from: from.into(),
            api_base: api_base.into(),
        })
    }

    pub fn from_config(cfg: &crate::config::Config) -> Result<Self, String> {
        match &cfg.resend_api_key {
            Some(key) => Self::resend(
                key.clone(),
                cfg.resend_from.clone(),
                cfg.resend_api_base.clone(),
            ),
            None => Ok(Mailer::Disabled),
        }
    }

    pub fn is_enabled(&self) -> bool {
        !matches!(self, Mailer::Disabled)
    }

    pub async fn send(&self, email: &OutgoingEmail) -> Result<SendOutcome, MailError> {
        match self {
            Mailer::Disabled => {
                tracing::warn!("email sending disabled (RESEND_API_KEY not set); not sending");
                Ok(SendOutcome::Disabled)
            }
            Mailer::Memory(store) => {
                store
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(email.clone());
                Ok(SendOutcome::Sent)
            }
            Mailer::Resend {
                client,
                api_key,
                from,
                api_base,
            } => {
                let headers: serde_json::Map<String, serde_json::Value> = email
                    .headers
                    .iter()
                    .map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone())))
                    .collect();
                let mut body = json!({
                    "from": &**from,
                    "to": [&email.to],
                    "subject": &email.subject,
                    "html": &email.html,
                    "text": &email.text,
                });
                if !headers.is_empty() {
                    body["headers"] = serde_json::Value::Object(headers);
                }
                let mut req = client
                    .post(format!("{api_base}/emails"))
                    .bearer_auth(&**api_key)
                    .json(&body);
                if let Some(k) = &email.idempotency_key {
                    req = req.header("Idempotency-Key", k);
                }
                let resp = req.send().await.map_err(|e| {
                    let reached = !e.is_connect();
                    let e = e.without_url().to_string();
                    if reached {
                        MailError::Unknown(e)
                    } else {
                        MailError::Http(e)
                    }
                })?;
                let status = resp.status();
                if status.is_success() {
                    return Ok(SendOutcome::Sent);
                }
                if status.as_u16() == 429 {
                    return Err(MailError::RateLimited);
                }
                let text = resp.text().await.unwrap_or_default();
                Err(MailError::Status(
                    status.as_u16(),
                    text.chars().take(300).collect(),
                ))
            }
        }
    }
}

pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn layout(lang: &str, body_html: &str, footer_html: &str) -> String {
    format!(
        "<!doctype html><html lang=\"{lang}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"></head>\
<body style=\"margin:0;padding:24px;background:#ffffff;color:#242424;font-family:-apple-system,'Segoe UI',Sarabun,Roboto,sans-serif;line-height:1.6\">\
<div style=\"max-width:560px;margin:0 auto\">{body_html}<hr style=\"border:none;border-top:1px solid #e6e6e6;margin:32px 0 16px\">\
<p style=\"font-size:13px;color:#6b6b6b\">{footer_html}</p></div></body></html>"
    )
}

fn button(href: &str, label: &str) -> String {
    format!(
        "<p><a href=\"{}\" style=\"display:inline-block;padding:10px 20px;background:#1a8917;color:#ffffff;border-radius:20px;text-decoration:none\">{}</a></p>",
        html_escape(href),
        html_escape(label)
    )
}

pub fn confirmation_email(to: &str, lang: &str, confirm_url: &str) -> OutgoingEmail {
    let (subject, intro, cta, ignore) = if lang == "en" {
        (
            "Confirm your kuzop newsletter subscription",
            "Please confirm that you want to receive new articles from kuzop.com by email.",
            "Confirm subscription",
            "If you did not request this, you can ignore this email and you will not be subscribed.",
        )
    } else {
        (
            "ยืนยันการรับจดหมายข่าว kuzop",
            "กรุณายืนยันว่าต้องการรับบทความใหม่จาก kuzop.com ทางอีเมล",
            "ยืนยันการสมัคร",
            "หากคุณไม่ได้สมัคร ไม่ต้องทำอะไร อีเมลนี้จะไม่ถูกเพิ่มในรายชื่อ",
        )
    };
    let html = layout(
        lang,
        &format!("<p>{}</p>{}", html_escape(intro), button(confirm_url, cta)),
        &html_escape(ignore),
    );
    let text = format!("{intro}\n\n{cta}: {confirm_url}\n\n{ignore}\n");
    OutgoingEmail {
        to: to.to_string(),
        subject: subject.to_string(),
        html,
        text,
        headers: Vec::new(),
        idempotency_key: None,
    }
}

pub fn login_code_email(to: &str, lang: &str, code: &str, ttl_min: i32) -> OutgoingEmail {
    let (subject, intro, valid, ignore) = if lang == "en" {
        (
            format!("{code} is your kuzop sign-in code"),
            "Enter this code on kuzop.com to sign in:",
            format!("The code works once and expires in {ttl_min} minutes."),
            "If you did not try to sign in, ignore this email. Never share this code with anyone.",
        )
    } else {
        (
            format!("{code} คือรหัสเข้าสู่ระบบ kuzop"),
            "กรอกรหัสนี้ที่ kuzop.com เพื่อเข้าสู่ระบบ:",
            format!("รหัสใช้ได้ครั้งเดียว และหมดอายุใน {ttl_min} นาที"),
            "หากคุณไม่ได้ขอเข้าสู่ระบบ ไม่ต้องทำอะไร และอย่าบอกรหัสนี้กับใคร",
        )
    };
    let html = layout(
        lang,
        &format!(
            "<p>{}</p><p style=\"font-size:32px;font-weight:600;letter-spacing:6px;margin:16px 0\">{}</p><p>{}</p>",
            html_escape(intro),
            html_escape(code),
            html_escape(&valid)
        ),
        &html_escape(ignore),
    );
    OutgoingEmail {
        to: to.to_string(),
        subject,
        html,
        text: format!("{intro}\n\n{code}\n\n{valid}\n\n{ignore}\n"),
        headers: Vec::new(),
        idempotency_key: None,
    }
}

pub fn newsletter_email(
    to: &str,
    lang: &str,
    title: &str,
    story_url: &str,
    unsubscribe_url: &str,
) -> OutgoingEmail {
    let (lead, cta, unsub) = if lang == "en" {
        ("New on kuzop.com:", "Read the article", "Unsubscribe")
    } else {
        ("บทความใหม่บน kuzop.com:", "อ่านบทความ", "ยกเลิกการรับจดหมายข่าว")
    };
    let html = layout(
        lang,
        &format!(
            "<p style=\"color:#6b6b6b\">{}</p><h1 style=\"font-size:24px;line-height:1.3\">{}</h1>{}",
            html_escape(lead),
            html_escape(title),
            button(story_url, cta)
        ),
        &format!(
            "<a href=\"{}\" style=\"color:#6b6b6b\">{}</a>",
            html_escape(unsubscribe_url),
            html_escape(unsub)
        ),
    );
    let text = format!("{lead}\n{title}\n\n{cta}: {story_url}\n\n{unsub}: {unsubscribe_url}\n");
    OutgoingEmail {
        to: to.to_string(),
        subject: title.to_string(),
        html,
        text,
        headers: vec![
            (
                "List-Unsubscribe".to_string(),
                format!("<{unsubscribe_url}>"),
            ),
            (
                "List-Unsubscribe-Post".to_string(),
                "List-Unsubscribe=One-Click".to_string(),
            ),
        ],
        idempotency_key: None,
    }
}

/// Literal placeholder stored in digest drafts; replaced per recipient at send time.
pub const UNSUBSCRIBE_PLACEHOLDER: &str = "%%UNSUBSCRIBE_URL%%";

/// One story in a digest: (title, absolute URL).
pub struct DigestItem {
    pub title: String,
    pub url: String,
}

/// Renders a digest body (subject, html, text) for one language. The unsubscribe link
/// is left as [`UNSUBSCRIBE_PLACEHOLDER`].
pub fn digest_body(lang: &str, items: &[DigestItem]) -> (String, String, String) {
    let (subject, lead, cta, unsub) = if lang == "en" {
        let subject = match items {
            [one] => one.title.clone(),
            _ => format!("{} new articles on kuzop.com", items.len()),
        };
        (subject, "New on kuzop.com:", "Read", "Unsubscribe")
    } else {
        let subject = match items {
            [one] => one.title.clone(),
            _ => format!("บทความใหม่ {} เรื่องบน kuzop.com", items.len()),
        };
        (
            subject,
            "บทความใหม่บน kuzop.com:",
            "อ่าน",
            "ยกเลิกการรับจดหมายข่าว",
        )
    };
    let mut list_html = String::new();
    let mut list_text = String::new();
    for it in items {
        list_html.push_str(&format!(
            "<h2 style=\"font-size:20px;line-height:1.3;margin:24px 0 8px\"><a href=\"{}\" style=\"color:#242424;text-decoration:none\">{}</a></h2>{}",
            html_escape(&it.url),
            html_escape(&it.title),
            button(&it.url, cta)
        ));
        list_text.push_str(&format!("- {}\n  {}\n\n", it.title, it.url));
    }
    let html = layout(
        lang,
        &format!(
            "<p style=\"color:#6b6b6b\">{}</p>{}",
            html_escape(lead),
            list_html
        ),
        &format!(
            "<a href=\"{UNSUBSCRIBE_PLACEHOLDER}\" style=\"color:#6b6b6b\">{}</a>",
            html_escape(unsub)
        ),
    );
    let text = format!("{lead}\n\n{list_text}{unsub}: {UNSUBSCRIBE_PLACEHOLDER}\n");
    (subject, html, text)
}

/// Fills a stored digest body for one recipient, adding List-Unsubscribe headers.
pub fn personalize_digest(
    to: &str,
    subject: &str,
    html: &str,
    text: &str,
    unsubscribe_url: &str,
) -> OutgoingEmail {
    OutgoingEmail {
        to: to.to_string(),
        subject: subject.to_string(),
        html: html.replace(UNSUBSCRIBE_PLACEHOLDER, &html_escape(unsubscribe_url)),
        text: text.replace(UNSUBSCRIBE_PLACEHOLDER, unsubscribe_url),
        headers: vec![
            (
                "List-Unsubscribe".to_string(),
                format!("<{unsubscribe_url}>"),
            ),
            (
                "List-Unsubscribe-Post".to_string(),
                "List-Unsubscribe=One-Click".to_string(),
            ),
        ],
        idempotency_key: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes() {
        assert_eq!(
            html_escape("<a href=\"x\">&'"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;"
        );
    }

    #[test]
    fn newsletter_has_unsubscribe_headers() {
        let e = newsletter_email(
            "a@b.co",
            "en",
            "T <script>",
            "https://kuzop.com/en/posts/x/",
            "https://kuzop.com/api/newsletter/unsubscribe?token=t",
        );
        assert!(e.headers.iter().any(|(k, v)| k == "List-Unsubscribe"
            && v == "<https://kuzop.com/api/newsletter/unsubscribe?token=t>"));
        assert!(
            e.headers
                .iter()
                .any(|(k, v)| k == "List-Unsubscribe-Post" && v == "List-Unsubscribe=One-Click")
        );
        assert!(!e.html.contains("<script>"));
    }

    #[test]
    fn confirmation_is_localized() {
        assert!(
            confirmation_email("a@b.co", "th", "https://x/c")
                .subject
                .contains("ยืนยัน")
        );
        assert!(
            confirmation_email("a@b.co", "en", "https://x/c")
                .subject
                .starts_with("Confirm")
        );
    }

    #[test]
    fn digest_placeholder_is_replaced_and_escaped() {
        let items = [
            DigestItem {
                title: "One <b>".into(),
                url: "https://kuzop.com/posts/one/".into(),
            },
            DigestItem {
                title: "Two".into(),
                url: "https://kuzop.com/posts/two/".into(),
            },
        ];
        let (subject, html, text) = digest_body("en", &items);
        assert_eq!(subject, "2 new articles on kuzop.com");
        assert!(html.contains(UNSUBSCRIBE_PLACEHOLDER) && text.contains(UNSUBSCRIBE_PLACEHOLDER));
        assert!(!html.contains("<b>"));
        let e = personalize_digest(
            "a@b.co",
            &subject,
            &html,
            &text,
            "https://kuzop.com/api/newsletter/unsubscribe?token=t&lang=en",
        );
        assert!(
            !e.html.contains(UNSUBSCRIBE_PLACEHOLDER) && !e.text.contains(UNSUBSCRIBE_PLACEHOLDER)
        );
        assert!(e.html.contains("token=t&amp;lang=en"));
        assert!(e.text.contains("token=t&lang=en"));
        assert_eq!(
            e.headers[0].1,
            "<https://kuzop.com/api/newsletter/unsubscribe?token=t&lang=en>"
        );
        let (th_subject, _, _) = digest_body("th", &items[..1]);
        assert_eq!(th_subject, "One <b>");
    }
}
