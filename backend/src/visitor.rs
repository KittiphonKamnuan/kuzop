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
use crate::ratelimit::RateKeys;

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
            .map(|v| String::from_utf8_lossy(v.as_bytes()))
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

/// Stable visitor key used for the per-story clap cap (stored) and per-visitor rate limits.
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

/// The first `bits` bits of an IPv6 address; IPv4 addresses are returned unchanged.
fn v6_prefix(ip: IpAddr, bits: u32) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => IpAddr::V6((u128::from(v6) & (u128::MAX << (128 - bits))).into()),
        v4 => v4,
    }
}

/// Rate limit buckets of a visitor. IPv6 is grouped by /64 and /48, because a single line can
/// change its address within those at will. Used in memory only, never stored.
pub fn rate_keys(secret: &[u8], v: &Visitor) -> RateKeys {
    let line = Visitor {
        ip: v6_prefix(v.ip, 64),
        user_agent: v.user_agent.clone(),
    };
    RateKeys {
        visitor: visitor_key(secret, &line),
        ip: ip_key(secret, line.ip),
        wide: v
            .ip
            .is_ipv6()
            .then(|| hmac_parts(secret, &[b"net48-v1", &ip_bytes(v6_prefix(v.ip, 48))])),
    }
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

    #[test]
    fn ipv6_buckets_are_networks() {
        let k = |a: &str| {
            rate_keys(
                b"secret",
                &Visitor {
                    ip: ip(a),
                    user_agent: "Mozilla/5.0 test".into(),
                },
            )
        };
        let a = k("2001:db8:1:1::1");
        let same64 = k("2001:db8:1:1:ffff::2");
        let same48 = k("2001:db8:1:2::1");
        let far = k("2001:db8:2:1::1");
        assert!(a.visitor == same64.visitor && a.ip == same64.ip && a.wide == same64.wide);
        assert!(a.ip != same48.ip && a.visitor != same48.visitor && a.wide == same48.wide);
        assert!(a.wide != far.wide);
        let v4 = k("1.2.3.4");
        assert!(v4.wide.is_none() && v4.ip != k("1.2.3.5").ip);
    }

    #[test]
    fn stored_identities_never_change() {
        let v = |a: &str| Visitor {
            ip: ip(a),
            user_agent: "Mozilla/5.0 test".into(),
        };
        assert_eq!(
            rate_keys(b"s", &v("1.2.3.4")).visitor,
            visitor_key(b"s", &v("1.2.3.4"))
        );
        // Claps and views still tell full IPv6 addresses apart, as rows already stored do.
        let (a, b) = (v("2001:db8::1"), v("2001:db8::2"));
        assert_ne!(visitor_key(b"s", &a), visitor_key(b"s", &b));
        assert_ne!(view_key(b"s", 1, &a), view_key(b"s", 1, &b));
        // Pinned: a changed value would reset every reader's claps.
        assert_eq!(
            hex::encode(visitor_key(b"s", &v("1.2.3.4"))),
            "ec317e1772050af8a783697aee370875cc8292433349b281af60426e52ac53af"
        );
        assert_eq!(
            hex::encode(view_key(b"s", 1, &a)),
            "8e1278e03f7bad7d1830556210616ffaf149f5bc5bbd21c78548b79ea0de08f2"
        );
    }
}
