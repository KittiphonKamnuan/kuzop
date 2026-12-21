//! Exercises the Resend HTTP client against a local mock server (no real email is sent).

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use kuzop_api::Mailer;
use kuzop_api::mailer::{MailError, SendOutcome, newsletter_email};
use serde_json::Value;

type Seen = Arc<Mutex<Vec<(HeaderMap, Value)>>>;

async fn start_mock(status: StatusCode) -> (String, Seen) {
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route(
            "/emails",
            post(
                move |State(seen): State<Seen>, headers: HeaderMap, body: String| async move {
                    let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
                    seen.lock().unwrap().push((headers, v));
                    (status, "{\"id\":\"mock\"}")
                },
            ),
        )
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (format!("http://{addr}"), seen)
}

#[tokio::test]
async fn sends_expected_request() {
    let (base, seen) = start_mock(StatusCode::OK).await;
    let mailer = Mailer::resend(
        "re_test_dummy".into(),
        "kuzop <newsletter@kuzop.com>".into(),
        base,
    )
    .unwrap();
    let mut email = newsletter_email(
        "reader@example.com",
        "en",
        "A title",
        "https://kuzop.com/en/posts/x/",
        "https://kuzop.com/api/newsletter/unsubscribe?token=t&lang=en",
    );
    email.idempotency_key = Some("newsletter-x-1".into());
    assert_eq!(mailer.send(&email).await.unwrap(), SendOutcome::Sent);

    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    let (h, body) = &seen[0];
    assert_eq!(h["authorization"], "Bearer re_test_dummy");
    assert_eq!(h["idempotency-key"], "newsletter-x-1");
    assert_eq!(body["from"], "kuzop <newsletter@kuzop.com>");
    assert_eq!(body["to"][0], "reader@example.com");
    assert_eq!(body["subject"], "A title");
    assert_eq!(
        body["headers"]["List-Unsubscribe"],
        "<https://kuzop.com/api/newsletter/unsubscribe?token=t&lang=en>"
    );
    assert_eq!(
        body["headers"]["List-Unsubscribe-Post"],
        "List-Unsubscribe=One-Click"
    );
    assert!(body.get("reply_to").is_none());
}

#[tokio::test]
async fn maps_errors() {
    let (base, _) = start_mock(StatusCode::TOO_MANY_REQUESTS).await;
    let mailer = Mailer::resend("k".into(), "f <f@kuzop.com>".into(), base).unwrap();
    let email = newsletter_email("a@example.com", "th", "t", "https://x/", "https://x/u");
    assert!(matches!(
        mailer.send(&email).await,
        Err(MailError::RateLimited)
    ));

    let (base, _) = start_mock(StatusCode::UNPROCESSABLE_ENTITY).await;
    let mailer = Mailer::resend("k".into(), "f <f@kuzop.com>".into(), base).unwrap();
    assert!(matches!(
        mailer.send(&email).await,
        Err(MailError::Status(422, _))
    ));
}
