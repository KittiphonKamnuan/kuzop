//! Configuration from environment variables.

use std::net::SocketAddr;
use std::path::PathBuf;

use ipnet::IpNet;

pub const DEFAULT_RESEND_FROM: &str = "kuzop <newsletter@kuzop.com>";
pub const DEFAULT_RESEND_API_BASE: &str = "https://api.resend.com";
/// Below the provider's smallest plan (100 a day).
pub const DEFAULT_MAIL_MAX_PER_HOUR: u32 = 40;
pub const DEFAULT_MAIL_MAX_PER_DAY: u32 = 90;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: SocketAddr,
    pub hash_secret: Vec<u8>,
    pub resend_api_key: Option<String>,
    pub resend_from: String,
    pub resend_api_base: String,
    /// Site origin without trailing slash, e.g. `https://kuzop.com`.
    pub site_url: String,
    pub stories_file: PathBuf,
    pub trusted_proxies: Vec<IpNet>,
    pub allowed_origins: Vec<String>,
    pub log_json: bool,
    /// Kill switch for real newsletter sending. Default false: send commands only dry-run.
    pub newsletter_autosend: bool,
    /// Site-wide caps on the emails visitors trigger (sign-in codes, newsletter confirmations).
    pub mail_max_per_hour: u32,
    pub mail_max_per_day: u32,
    /// Returns never-confirmed resubscribes to `unsubscribed`. Changes stored rows, so opt-in.
    pub cleanup_lapsed_resubscribes: bool,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("database_url", &"<redacted>")
            .field("bind_addr", &self.bind_addr)
            .field("hash_secret", &"<redacted>")
            .field(
                "resend_api_key",
                &self.resend_api_key.as_ref().map(|_| "<redacted>"),
            )
            .field("resend_from", &self.resend_from)
            .field("resend_api_base", &self.resend_api_base)
            .field("site_url", &self.site_url)
            .field("stories_file", &self.stories_file)
            .field("trusted_proxies", &self.trusted_proxies)
            .field("allowed_origins", &self.allowed_origins)
            .field("log_json", &self.log_json)
            .field("newsletter_autosend", &self.newsletter_autosend)
            .field("mail_max_per_hour", &self.mail_max_per_hour)
            .field("mail_max_per_day", &self.mail_max_per_day)
            .field(
                "cleanup_lapsed_resubscribes",
                &self.cleanup_lapsed_resubscribes,
            )
            .finish()
    }
}

fn non_empty(v: Option<String>) -> Option<String> {
    v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Reads `NAME`, or the contents of the file named by `NAME_FILE` (docker secrets).
fn secret<L, R>(lookup: &L, read_file: &R, name: &str) -> Result<Option<String>, String>
where
    L: Fn(&str) -> Option<String>,
    R: Fn(&str) -> std::io::Result<String>,
{
    if let Some(v) = non_empty(lookup(name)) {
        return Ok(Some(v));
    }
    let file_var = format!("{name}_FILE");
    match non_empty(lookup(&file_var)) {
        Some(path) => {
            let content =
                read_file(&path).map_err(|e| format!("{file_var}: cannot read file: {e}"))?;
            Ok(non_empty(Some(content)))
        }
        None => Ok(None),
    }
}

/// An on/off setting; off when unset.
fn flag<L: Fn(&str) -> Option<String>>(
    lookup: &L,
    name: &str,
    default: bool,
) -> Result<bool, String> {
    match non_empty(lookup(name))
        .map(|v| v.to_ascii_lowercase())
        .as_deref()
    {
        None => Ok(default),
        Some("false") | Some("0") | Some("no") => Ok(false),
        Some("true") | Some("1") | Some("yes") => Ok(true),
        Some(other) => Err(format!("{name}: invalid boolean '{other}'")),
    }
}

fn number<L: Fn(&str) -> Option<String>>(
    lookup: &L,
    name: &str,
    default: u32,
) -> Result<u32, String> {
    match non_empty(lookup(name)) {
        None => Ok(default),
        Some(v) => v
            .parse()
            .map_err(|_| format!("{name}: invalid number '{v}'")),
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        Self::from_lookup(|k| std::env::var(k).ok(), |p| std::fs::read_to_string(p))
    }

    pub fn from_lookup<L, R>(lookup: L, read_file: R) -> Result<Self, String>
    where
        L: Fn(&str) -> Option<String>,
        R: Fn(&str) -> std::io::Result<String>,
    {
        let database_url = secret(&lookup, &read_file, "DATABASE_URL")?
            .ok_or("DATABASE_URL (or DATABASE_URL_FILE) is required")?;

        let bind_addr = non_empty(lookup("BIND_ADDR"))
            .unwrap_or_else(|| "0.0.0.0:8080".to_string())
            .parse::<SocketAddr>()
            .map_err(|e| format!("BIND_ADDR: {e}"))?;

        let hash_secret = secret(&lookup, &read_file, "HASH_SALT_SECRET")?
            .ok_or("HASH_SALT_SECRET (or HASH_SALT_SECRET_FILE) is required")?;
        if hash_secret.len() < 32 {
            return Err("HASH_SALT_SECRET must be at least 32 characters".into());
        }

        let resend_api_key = secret(&lookup, &read_file, "RESEND_API_KEY")?;
        let resend_from =
            non_empty(lookup("RESEND_FROM")).unwrap_or_else(|| DEFAULT_RESEND_FROM.to_string());
        let resend_api_base = non_empty(lookup("RESEND_API_BASE"))
            .unwrap_or_else(|| DEFAULT_RESEND_API_BASE.to_string())
            .trim_end_matches('/')
            .to_string();
        if !(resend_api_base.starts_with("https://") || resend_api_base.starts_with("http://")) {
            return Err("RESEND_API_BASE must be an http(s) URL".into());
        }

        let site_url = non_empty(lookup("SITE_URL"))
            .unwrap_or_else(|| "https://kuzop.com".to_string())
            .trim_end_matches('/')
            .to_string();
        if !(site_url.starts_with("https://") || site_url.starts_with("http://")) {
            return Err("SITE_URL must be an http(s) URL".into());
        }

        let stories_file =
            PathBuf::from(non_empty(lookup("STORIES_FILE")).ok_or("STORIES_FILE is required")?);

        let trusted_proxies = parse_cidrs(&lookup("TRUSTED_PROXY").unwrap_or_default())?;

        let allowed_origins = match non_empty(lookup("ALLOWED_ORIGINS")) {
            Some(list) => list
                .split(',')
                .map(|s| s.trim().trim_end_matches('/').to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            // Loopback pages may write only to a local http site, never to the real one.
            None if site_url.starts_with("http://") => {
                vec![site_url.clone(), "http://127.0.0.1".to_string()]
            }
            None => vec![site_url.clone()],
        };

        let log_json = matches!(
            non_empty(lookup("LOG_FORMAT")).as_deref(),
            Some("json") | Some("JSON")
        );

        let newsletter_autosend = flag(&lookup, "NEWSLETTER_AUTOSEND", false)?;
        let mail_max_per_hour = number(&lookup, "MAIL_MAX_PER_HOUR", DEFAULT_MAIL_MAX_PER_HOUR)?;
        let mail_max_per_day = number(&lookup, "MAIL_MAX_PER_DAY", DEFAULT_MAIL_MAX_PER_DAY)?;
        let cleanup_lapsed_resubscribes = flag(&lookup, "CLEANUP_LAPSED_RESUBSCRIBES", true)?;

        Ok(Self {
            database_url,
            bind_addr,
            hash_secret: hash_secret.into_bytes(),
            resend_api_key,
            resend_from,
            resend_api_base,
            site_url,
            stories_file,
            trusted_proxies,
            allowed_origins,
            log_json,
            newsletter_autosend,
            mail_max_per_hour,
            mail_max_per_day,
            cleanup_lapsed_resubscribes,
        })
    }
}

/// Parses a comma/space separated list of CIDRs or bare IPs.
pub fn parse_cidrs(s: &str) -> Result<Vec<IpNet>, String> {
    s.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .map(|p| {
            p.parse::<IpNet>()
                .or_else(|_| p.parse::<std::net::IpAddr>().map(IpNet::from))
                .map_err(|_| format!("TRUSTED_PROXY: invalid CIDR or IP '{p}'"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cfg(vars: &[(&str, &str)]) -> Result<Config, String> {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Config::from_lookup(
            |k| map.get(k).cloned(),
            |p| {
                if p == "/run/secrets/resend" {
                    Ok("re_from_file\n".to_string())
                } else {
                    Err(std::io::Error::new(std::io::ErrorKind::NotFound, "nope"))
                }
            },
        )
    }

    const BASE: [(&str, &str); 3] = [
        ("DATABASE_URL", "postgres://x"),
        ("HASH_SALT_SECRET", "0123456789abcdef0123456789abcdef"),
        ("STORIES_FILE", "/data/stories.json"),
    ];

    #[test]
    fn defaults() {
        let c = cfg(&BASE).unwrap();
        assert_eq!(c.bind_addr.to_string(), "0.0.0.0:8080");
        assert_eq!(c.site_url, "https://kuzop.com");
        assert_eq!(c.resend_from, DEFAULT_RESEND_FROM);
        assert_eq!(c.resend_api_base, DEFAULT_RESEND_API_BASE);
        assert!(c.resend_api_key.is_none());
        assert!(c.trusted_proxies.is_empty());
        assert_eq!(c.allowed_origins, vec!["https://kuzop.com"]);
        assert_eq!((c.mail_max_per_hour, c.mail_max_per_day), (40, 90));
        assert!(c.cleanup_lapsed_resubscribes);
        assert!(!c.log_json);
        assert!(!c.newsletter_autosend);
        assert!(!format!("{c:?}").contains("0123456789abcdef"));
    }

    #[test]
    fn secret_from_file_and_cidrs() {
        let mut v = BASE.to_vec();
        v.push(("RESEND_API_KEY_FILE", "/run/secrets/resend"));
        v.push(("TRUSTED_PROXY", "172.16.0.0/12, 127.0.0.1"));
        v.push(("LOG_FORMAT", "json"));
        v.push(("NEWSLETTER_AUTOSEND", "true"));
        let c = cfg(&v).unwrap();
        assert_eq!(c.resend_api_key.as_deref(), Some("re_from_file"));
        assert_eq!(c.trusted_proxies.len(), 2);
        assert!(c.log_json);
        assert!(c.newsletter_autosend);
    }

    #[test]
    fn loopback_origins_only_for_local_sites_or_on_request() {
        let with = |k, v| {
            let mut vars = BASE.to_vec();
            vars.push((k, v));
            cfg(&vars).unwrap().allowed_origins
        };
        assert_eq!(
            with("SITE_URL", "http://127.0.0.1:1111"),
            vec!["http://127.0.0.1:1111", "http://127.0.0.1"]
        );
        assert_eq!(
            with("ALLOWED_ORIGINS", "https://kuzop.com, http://127.0.0.1"),
            vec!["https://kuzop.com", "http://127.0.0.1"]
        );
    }

    #[test]
    fn rejects_bad_values() {
        assert!(cfg(&BASE[..2]).is_err());
        let mut short = BASE.to_vec();
        short[1] = ("HASH_SALT_SECRET", "short");
        assert!(cfg(&short).is_err());
        let mut bad = BASE.to_vec();
        bad.push(("TRUSTED_PROXY", "not-an-ip"));
        assert!(cfg(&bad).is_err());
        let mut bad_bool = BASE.to_vec();
        bad_bool.push(("NEWSLETTER_AUTOSEND", "maybe"));
        assert!(cfg(&bad_bool).is_err());
        let mut bad_number = BASE.to_vec();
        bad_number.push(("MAIL_MAX_PER_DAY", "-1"));
        assert!(cfg(&bad_number).is_err());
        let mut missing_file = BASE.to_vec();
        missing_file.push(("RESEND_API_KEY_FILE", "/missing"));
        assert!(cfg(&missing_file).is_err());
    }
}
