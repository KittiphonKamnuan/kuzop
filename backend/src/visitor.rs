//! Client identification: trusted-proxy aware client IP, hashed visitor keys, bot detection.
//!
//! Raw IP addresses never leave this module except as input to keyed hashes.

use std::net::{IpAddr, SocketAddr};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use ipnet::IpNet;

use crate::AppState;
use crate::crypto::hmac_parts;

const MAX_UA_LEN: usize = 512;

/// Information about the requesting client, available to handlers.
#[derive(Clone, Debug)]
pub struct Visitor {
    pub ip: IpAddr,
    pub user_agent: String,
}

impl FromRequestParts<AppState> for Visitor {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0.ip());
        let ip = client_ip(&parts.headers, peer, &state.cfg.trusted_proxies)
            .unwrap_or(IpAddr::from([0, 0, 0, 0]));
        let user_agent = parts
            .headers
            .get(axum::http::header::USER_AGENT)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.chars().take(MAX_UA_LEN).collect())
            .unwrap_or_default();
        Ok(Visitor { ip, user_agent })
    }
}

fn normalize(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6
            .to_ipv4_mapped()
            .map(IpAddr::V4)
            .unwrap_or(IpAddr::V6(v6)),
        v4 => v4,
    }
}

fn is_trusted(ip: IpAddr, trusted: &[IpNet]) -> bool {
    trusted.iter().any(|n| n.contains(&ip))
}

/// Determines the client IP. Forwarding headers are honoured only when the TCP peer
/// is a trusted proxy: `CF-Connecting-IP` first, then the right-most untrusted
/// `X-Forwarded-For` entry. Otherwise the peer address is used.
pub fn client_ip(headers: &HeaderMap, peer: Option<IpAddr>, trusted: &[IpNet]) -> Option<IpAddr> {
    let peer = peer.map(normalize);
    let p = peer?;
    if !is_trusted(p, trusted) {
        return Some(p);
    }
    if let Some(ip) = headers
        .get("cf-connecting-ip")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<IpAddr>().ok())
    {
        return Some(normalize(ip));
    }
    let mut xff: Vec<IpAddr> = Vec::new();
    for v in headers.get_all("x-forwarded-for") {
        let Ok(s) = v.to_str() else { continue };
        for part in s.split(',') {
            match part.trim().parse::<IpAddr>() {
                Ok(ip) => xff.push(normalize(ip)),
                // A malformed hop makes everything left of it untrustworthy.
                Err(_) => xff.clear(),
            }
        }
    }
    for ip in xff.iter().rev() {
        if !is_trusted(*ip, trusted) {
            return Some(*ip);
        }
    }
    Some(p)
}

pub fn utc_day(now: SystemTime) -> u64 {
    now.duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0)
}

fn ip_bytes(ip: IpAddr) -> Vec<u8> {
    match ip {
        IpAddr::V4(v) => v.octets().to_vec(),
        IpAddr::V6(v) => v.octets().to_vec(),
    }
}

/// Daily-rotating visitor key used for view de-duplication.
pub fn view_key(secret: &[u8], day: u64, v: &Visitor) -> [u8; 32] {
    hmac_parts(
        secret,
        &[
            b"view-v1",
            &day.to_be_bytes(),
            &ip_bytes(v.ip),
            v.user_agent.as_bytes(),
        ],
    )
}

/// Stable visitor key used for the per-story clap cap and per-visitor rate limits.
pub fn visitor_key(secret: &[u8], v: &Visitor) -> [u8; 32] {
    hmac_parts(
        secret,
        &[b"visitor-v1", &ip_bytes(v.ip), v.user_agent.as_bytes()],
    )
}

/// Per-IP key used only for in-memory rate limit buckets.
pub fn ip_key(secret: &[u8], ip: IpAddr) -> [u8; 32] {
    hmac_parts(secret, &[b"ip-v1", &ip_bytes(ip)])
}

const BOT_MARKERS: &[&str] = &[
    "bot",
    "crawl",
    "spider",
    "slurp",
    "scrape",
    "curl",
    "wget",
    "httpie",
    "python-",
    "python/",
    "aiohttp",
    "httpx",
    "go-http-client",
    "java/",
    "okhttp",
    "apache-httpclient",
    "libwww",
    "node-fetch",
    "axios",
    "undici",
    "headless",
    "phantomjs",
    "puppeteer",
    "playwright",
    "selenium",
    "lighthouse",
    "pagespeed",
    "preview",
    "facebookexternalhit",
    "embedly",
    "whatsapp",
    "monitor",
    "uptime",
    "pingdom",
    "feedfetcher",
    "postman",
    "insomnia",
];

/// Obvious non-human user agents (including an empty UA).
pub fn is_bot(ua: &str) -> bool {
    let ua = ua.trim();
    if ua.len() < 8 {
        return true;
    }
    let lower = ua.to_ascii_lowercase();
    BOT_MARKERS.iter().any(|m| lower.contains(m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::parse_cidrs;
    use axum::http::HeaderValue;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn untrusted_peer_ignores_headers() {
        let mut h = HeaderMap::new();
        h.insert("cf-connecting-ip", HeaderValue::from_static("1.2.3.4"));
        h.insert("x-forwarded-for", HeaderValue::from_static("5.6.7.8"));
        let trusted = parse_cidrs("10.0.0.0/8").unwrap();
        assert_eq!(
            client_ip(&h, Some(ip("9.9.9.9")), &trusted),
            Some(ip("9.9.9.9"))
        );
    }

    #[test]
    fn trusted_peer_uses_cf_then_xff() {
        let trusted = parse_cidrs("10.0.0.0/8,172.16.0.0/12").unwrap();
        let mut h = HeaderMap::new();
        h.insert("cf-connecting-ip", HeaderValue::from_static("1.2.3.4"));
        assert_eq!(
            client_ip(&h, Some(ip("10.0.0.2")), &trusted),
            Some(ip("1.2.3.4"))
        );

        let mut h = HeaderMap::new();
        h.insert(
            "x-forwarded-for",
            HeaderValue::from_static("6.6.6.6, 5.6.7.8, 172.17.0.3"),
        );
        assert_eq!(
            client_ip(&h, Some(ip("10.0.0.2")), &trusted),
            Some(ip("5.6.7.8"))
        );

        let h = HeaderMap::new();
        assert_eq!(
            client_ip(&h, Some(ip("10.0.0.2")), &trusted),
            Some(ip("10.0.0.2"))
        );
    }

    #[test]
    fn mapped_v6_is_normalized() {
        assert_eq!(
            client_ip(&HeaderMap::new(), Some(ip("::ffff:1.2.3.4")), &[]),
            Some(ip("1.2.3.4"))
        );
    }

    #[test]
    fn bot_detection() {
        assert!(is_bot(""));
        assert!(is_bot("curl/8.5.0"));
        assert!(is_bot("Mozilla/5.0 (compatible; Googlebot/2.1)"));
        assert!(is_bot("python-requests/2.31"));
        assert!(!is_bot(
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0 Safari/537.36"
        ));
        assert!(!is_bot(
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148"
        ));
    }

    #[test]
    fn keys_differ_by_day_and_domain() {
        let v = Visitor {
            ip: ip("1.2.3.4"),
            user_agent: "Mozilla/5.0 test".into(),
        };
        let s = b"secret";
        assert_ne!(view_key(s, 1, &v), view_key(s, 2, &v));
        assert_ne!(view_key(s, 1, &v), visitor_key(s, &v));
        let v2 = Visitor {
            user_agent: "Mozilla/5.0 other".into(),
            ..v.clone()
        };
        assert_ne!(visitor_key(s, &v), visitor_key(s, &v2));
        assert_eq!(ip_key(s, v.ip), ip_key(s, v2.ip));
    }
}
