//! kuzop-api: engagement backend (views, claps, newsletter, accounts, recommendations) for kuzop.com.

pub mod account;
pub mod config;
pub mod crypto;
pub mod db;
pub mod mailer;
pub mod newsletter;
pub mod origin;
pub mod popular;
pub mod ratelimit;
pub mod recommend;
pub mod routes;
pub mod stories;
pub mod traffic;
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
    pub popular: Arc<popular::PopularCache>,
}

impl AppState {
    pub fn new(db: PgPool, cfg: Config, stories: StoryStore, mailer: Mailer) -> Self {
        let limits = Limits::new(cfg.mail_max_per_hour, cfg.mail_max_per_day);
        Self {
            db,
            cfg: Arc::new(cfg),
            stories,
            limits: Arc::new(limits),
            mailer,
            popular: Arc::new(popular::PopularCache::default()),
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
    let stories = state.stories.clone();
    tokio::spawn(async move {
        // Picks up stories added by the reloader (it re-reads STORIES_FILE every 5 minutes).
        let mut t = tokio::time::interval(Duration::from_secs(300));
        loop {
            t.tick().await;
            match db::sync_catalog(&pool, &stories.ids()).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(new_stories = n, "story catalog updated"),
                Err(e) => tracing::error!(error = %e, "story catalog sync failed"),
            }
        }
    });
    let pool = state.db.clone();
    let lapsed = state.cfg.cleanup_lapsed_resubscribes;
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
            if lapsed {
                match db::restore_unsubscribed(&pool).await {
                    Ok(n) => tracing::info!(subscribers = n, "lapsed resubscribes undone"),
                    Err(e) => tracing::error!(error = %e, "lapsed resubscribe cleanup failed"),
                }
            }
            match account::cleanup(&pool).await {
                Ok((s, c)) => tracing::info!(sessions = s, login_codes = c, "account cleanup done"),
                Err(e) => tracing::error!(error = %e, "account cleanup failed"),
            }
            if let Err(e) = recommend::cleanup(&pool).await {
                tracing::error!(error = %e, "reading history cleanup failed");
            }
            if let Err(e) = traffic::cleanup(&pool).await {
                tracing::error!(error = %e, "visit cleanup failed");
            }
        }
    });
}
