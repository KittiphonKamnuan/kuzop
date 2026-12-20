//! Hashing and token helpers.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

/// HMAC-SHA256 over length-prefixed parts (so part boundaries are unambiguous).
pub fn hmac_parts(secret: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    // HMAC accepts keys of any length, so this cannot fail.
    let mut mac = match HmacSha256::new_from_slice(secret) {
        Ok(m) => m,
        Err(_) => unreachable!("HMAC accepts any key length"),
    };
    for p in parts {
        mac.update(&(p.len() as u64).to_be_bytes());
        mac.update(p);
    }
    let out = mac.finalize().into_bytes();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(out.as_slice());
    arr
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let out = Sha256::digest(data);
    let mut arr = [0u8; 32];
    arr.copy_from_slice(out.as_slice());
    arr
}

pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    rand::fill(&mut b[..]);
    b
}

/// 256-bit random URL-safe token.
pub fn random_token() -> String {
    URL_SAFE_NO_PAD.encode(random_bytes::<32>())
}

/// Hash of a confirmation token as stored in the database.
pub fn token_hash(token: &str) -> [u8; 32] {
    sha256(token.as_bytes())
}

pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn unsub_mac(secret: &[u8], id: i64, nonce: &[u8]) -> [u8; 32] {
    hmac_parts(secret, &[b"unsubscribe-v1", &id.to_be_bytes(), nonce])
}

/// Unsubscribe token = base64url(id || HMAC(secret, id, nonce)). Never stored.
pub fn make_unsubscribe_token(secret: &[u8], id: i64, nonce: &[u8]) -> String {
    let mut buf = Vec::with_capacity(40);
    buf.extend_from_slice(&id.to_be_bytes());
    buf.extend_from_slice(&unsub_mac(secret, id, nonce));
    URL_SAFE_NO_PAD.encode(buf)
}

/// Splits a token into (subscriber id, mac) without verifying it.
pub fn parse_unsubscribe_token(token: &str) -> Option<(i64, [u8; 32])> {
    if token.len() > 64 {
        return None;
    }
    let raw = URL_SAFE_NO_PAD.decode(token).ok()?;
    if raw.len() != 40 {
        return None;
    }
    let id = i64::from_be_bytes(raw[..8].try_into().ok()?);
    let mut mac = [0u8; 32];
    mac.copy_from_slice(&raw[8..]);
    Some((id, mac))
}

pub fn verify_unsubscribe_mac(secret: &[u8], id: i64, nonce: &[u8], mac: &[u8; 32]) -> bool {
    ct_eq(&unsub_mac(secret, id, nonce), mac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_parts_is_boundary_safe() {
        let s = b"secret";
        assert_ne!(hmac_parts(s, &[b"ab", b"c"]), hmac_parts(s, &[b"a", b"bc"]));
        assert_eq!(hmac_parts(s, &[b"x"]), hmac_parts(s, &[b"x"]));
        assert_ne!(hmac_parts(s, &[b"x"]), hmac_parts(b"other", &[b"x"]));
    }

    #[test]
    fn tokens_are_random_and_urlsafe() {
        let a = random_token();
        let b = random_token();
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
        assert!(
            a.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        );
    }

    #[test]
    fn unsubscribe_token_roundtrip() {
        let secret = b"0123456789abcdef0123456789abcdef";
        let nonce = [7u8; 16];
        let t = make_unsubscribe_token(secret, 42, &nonce);
        let (id, mac) = parse_unsubscribe_token(&t).unwrap();
        assert_eq!(id, 42);
        assert!(verify_unsubscribe_mac(secret, id, &nonce, &mac));
        assert!(!verify_unsubscribe_mac(secret, id, &[8u8; 16], &mac));
        assert!(!verify_unsubscribe_mac(b"wrong", id, &nonce, &mac));
        assert!(parse_unsubscribe_token("garbage!").is_none());
        assert!(parse_unsubscribe_token("").is_none());
    }
}
