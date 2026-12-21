//! kuzop-api: engagement backend (views, claps, newsletter) for kuzop.com.

pub mod config;
pub mod crypto;
pub mod db;
pub mod mailer;
pub mod newsletter;
pub mod origin;
pub mod ratelimit;
pub mod routes;
pub mod stories;
pub mod visitor;

use std::sync::Arc;
use std::time::Duration;

use sqlx::PgPool;

pub use config::Config;
pub use mailer::Mailer;
pub use ratelimit::Limits;
pub use stories::StoryStore;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub cfg: Arc<Config>,
    pub stories: StoryStore,
    pub limits: Arc<Limits>,
    pub mailer: Mailer,
}

impl AppState {
    pub fn new(db: PgPool, cfg: Config, stories: StoryStore, mailer: Mailer) -> Self {
        Self {
            db,
            cfg: Arc::new(cfg),
            stories,
            limits: Arc::new(Limits::default()),
            mailer,
        }
    }
}

/// Periodic maintenance: rate limiter sweeps every minute, DB cleanup every hour.
pub fn spawn_maintenance(state: &AppState) {
    let limits = state.limits.clone();
    tokio::spawn(async move {
        let mut t = tokio::time::interval(Duration::from_secs(60));
        loop {
            t.tick().await;
            limits.sweep();
        }
    });
    let pool = state.db.clone();
    tokio::spawn(async move {
        let mut t = tokio::time::interval(Duration::from_secs(3600));
        loop {
            t.tick().await;
            match db::cleanup(&pool).await {
                Ok((v, s)) => {
                    tracing::info!(view_rows = v, pending_subscribers = s, "cleanup done")
                }
                Err(e) => tracing::error!(error = %e, "cleanup failed"),
            }
        }
    });
}
