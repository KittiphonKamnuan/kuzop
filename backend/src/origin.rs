//! Same-origin enforcement for state-changing requests (CSRF / drive-by spam protection).

use axum::http::HeaderMap;

fn origin_allowed(origin: &str, allowed: &[String]) -> bool {
    let origin = origin.trim();
    allowed.iter().any(|a| {
        if origin == a {
            return true;
        }
        // Loopback dev entries without a port match any port (e.g. `zola serve` on :1111).
        let loopback = a == "http://127.0.0.1" || a == "http://localhost" || a == "http://[::1]";
        loopback
            && origin
                .strip_prefix(a.as_str())
                .and_then(|rest| rest.strip_prefix(':'))
                .is_some_and(|port| {
                    !port.is_empty() && port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit())
                })
    })
}

/// A state-changing request is accepted when its `Origin` is allowed, or, when the
/// browser sent no `Origin`, when `Sec-Fetch-Site` says `same-origin`.
/// Requests carrying neither header are rejected.
pub fn is_same_origin(headers: &HeaderMap, allowed: &[String]) -> bool {
    if let Some(origin) = headers.get(axum::http::header::ORIGIN) {
        return origin.to_str().is_ok_and(|o| origin_allowed(o, allowed));
    }
    headers
        .get("sec-fetch-site")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("same-origin"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn allowed() -> Vec<String> {
        vec!["https://kuzop.com".into(), "http://127.0.0.1".into()]
    }

    fn h(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut m = HeaderMap::new();
        for (k, v) in pairs {
            m.insert(*k, HeaderValue::from_static(v));
        }
        m
    }

    #[test]
    fn origin_rules() {
        let a = allowed();
        assert!(is_same_origin(&h(&[("origin", "https://kuzop.com")]), &a));
        assert!(is_same_origin(&h(&[("origin", "http://127.0.0.1")]), &a));
        assert!(is_same_origin(
            &h(&[("origin", "http://127.0.0.1:1111")]),
            &a
        ));
        assert!(!is_same_origin(
            &h(&[("origin", "http://127.0.0.1:abc")]),
            &a
        ));
        assert!(!is_same_origin(
            &h(&[("origin", "http://127.0.0.1.evil.com")]),
            &a
        ));
        assert!(!is_same_origin(
            &h(&[("origin", "https://kuzop.com:8443")]),
            &a
        ));
        assert!(!is_same_origin(
            &h(&[("origin", "https://kuzop.com.evil.com")]),
            &a
        ));
        assert!(!is_same_origin(&h(&[("origin", "https://evil.com")]), &a));
        assert!(!is_same_origin(&h(&[("origin", "null")]), &a));
        // Origin wins over Sec-Fetch-Site.
        assert!(!is_same_origin(
            &h(&[
                ("origin", "https://evil.com"),
                ("sec-fetch-site", "same-origin")
            ]),
            &a
        ));
    }

    #[test]
    fn fetch_metadata_fallback() {
        let a = allowed();
        assert!(is_same_origin(&h(&[("sec-fetch-site", "same-origin")]), &a));
        assert!(!is_same_origin(&h(&[("sec-fetch-site", "cross-site")]), &a));
        assert!(!is_same_origin(&h(&[("sec-fetch-site", "same-site")]), &a));
        assert!(!is_same_origin(&HeaderMap::new(), &a));
    }
}
