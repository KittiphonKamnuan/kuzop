use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Duration;

use clap::{Parser, Subcommand};
use kuzop_api::{AppState, Config, Mailer, StoryStore, db, newsletter, routes};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "kuzop-api", version, about = "Engagement API for kuzop.com")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run the HTTP server (default).
    Serve,
    /// Apply database migrations and exit.
    Migrate,
    /// Email confirmed subscribers about a story. Dry run unless --send is given.
    SendNewsletter {
        /// Story id (must exist in STORIES_FILE).
        #[arg(long)]
        story: String,
        /// Actually send. Without this flag only a summary is printed.
        #[arg(long)]
        send: bool,
        /// Pause between emails in milliseconds (Resend default limit is 2 req/s).
        #[arg(long, default_value_t = 600)]
        pause_ms: u64,
    },
    /// Probe GET /api/health on the local server (for container HEALTHCHECK).
    Healthcheck {
        #[arg(long, env = "HEALTHCHECK_ADDR", default_value = "127.0.0.1:8080")]
        addr: SocketAddr,
    },
}

fn healthcheck(addr: SocketAddr) -> ExitCode {
    use std::io::{Read, Write};
    let probe = || -> std::io::Result<bool> {
        let timeout = Duration::from_secs(3);
        let mut s = std::net::TcpStream::connect_timeout(&addr, timeout)?;
        s.set_read_timeout(Some(timeout))?;
        s.set_write_timeout(Some(timeout))?;
        write!(
            s,
            "GET /api/health HTTP/1.1\r\nHost: {addr}\r\nUser-Agent: kuzop-api-healthcheck\r\nConnection: close\r\n\r\n"
        )?;
        let mut buf = String::new();
        s.take(4096).read_to_string(&mut buf)?;
        Ok(buf.starts_with("HTTP/1.1 200"))
    };
    match probe() {
        Ok(true) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

fn init_tracing(json: bool) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn,tower_http=info"));
    let builder = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false);
    if json {
        builder
            .json()
            .flatten_event(true)
            .with_current_span(true)
            .with_span_list(false)
            .init();
    } else {
        builder.init();
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(Command::Healthcheck { addr }) = cli.command {
        return healthcheck(addr);
    }
    let cfg = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("configuration error: {e}");
            return ExitCode::from(2);
        }
    };
    init_tracing(cfg.log_json);
    let result = match cli.command.unwrap_or(Command::Serve) {
        Command::Serve => serve(cfg).await,
        Command::Migrate => migrate_only(cfg).await,
        Command::SendNewsletter {
            story,
            send,
            pause_ms,
        } => send_newsletter(cfg, &story, !send, Duration::from_millis(pause_ms)).await,
        Command::Healthcheck { .. } => Ok(()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!(error = %e, "fatal");
            ExitCode::FAILURE
        }
    }
}

async fn connect_and_migrate(cfg: &Config) -> Result<sqlx::PgPool, String> {
    let pool = db::connect(&cfg.database_url)
        .await
        .map_err(|e| format!("cannot connect to database: {e}"))?;
    db::migrate(&pool)
        .await
        .map_err(|e| format!("migration failed: {e}"))?;
    Ok(pool)
}

async fn migrate_only(cfg: Config) -> Result<(), String> {
    connect_and_migrate(&cfg).await?;
    tracing::info!("migrations applied");
    Ok(())
}

async fn serve(cfg: Config) -> Result<(), String> {
    let stories = StoryStore::load(&cfg.stories_file)?;
    tracing::info!(stories = stories.len(), "stories loaded");
    let mailer = Mailer::from_config(&cfg)?;
    if !mailer.is_enabled() {
        tracing::warn!("email sending disabled (RESEND_API_KEY not set)");
    }
    let pool = connect_and_migrate(&cfg).await?;
    let bind = cfg.bind_addr;
    let state = AppState::new(pool.clone(), cfg, stories.clone(), mailer);
    stories.spawn_reloader();
    kuzop_api::spawn_maintenance(&state);

    let app = routes::router(state);
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .map_err(|e| format!("cannot bind {bind}: {e}"))?;
    tracing::info!(%bind, "listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .map_err(|e| format!("server error: {e}"))?;
    pool.close().await;
    tracing::info!("shut down cleanly");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {}
        _ = term => {}
    }
    tracing::info!("shutdown signal received; draining connections");
}

async fn send_newsletter(
    cfg: Config,
    story_id: &str,
    dry_run: bool,
    pause: Duration,
) -> Result<(), String> {
    let stories = StoryStore::load(&cfg.stories_file)?;
    let story = stories
        .get(story_id)
        .ok_or_else(|| format!("unknown story id '{story_id}' (not in STORIES_FILE)"))?;
    let mailer = Mailer::from_config(&cfg)?;
    let pool = connect_and_migrate(&cfg).await?;
    for lang in ["th", "en"] {
        println!(
            "[{lang}] subject: {}\n[{lang}] url:     {}",
            newsletter::story_title(&story, lang),
            newsletter::story_url(&cfg, &story, lang)
        );
    }
    let s = newsletter::send(&pool, &cfg, &mailer, &story, dry_run, pause).await?;
    if s.dry_run {
        println!(
            "DRY RUN: would email {} confirmed subscribers (th: {}, en: {}). Re-run with --send to send.",
            s.recipients, s.th, s.en
        );
    } else {
        println!(
            "sent: {}, failed: {}, of {} recipients",
            s.sent, s.failed, s.recipients
        );
        if s.failed > 0 {
            return Err(format!(
                "{} emails failed; re-run to retry only those",
                s.failed
            ));
        }
    }
    Ok(())
}
