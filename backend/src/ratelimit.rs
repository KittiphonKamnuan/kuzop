//! In-memory fixed-window rate limiting keyed by hashed visitor / IP keys.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

type Key = [u8; 32];

#[derive(Clone, Copy)]
struct Window {
    start: Instant,
    count: u32,
}

pub struct RateLimiter {
    limit: u32,
    period: Duration,
    max_keys: usize,
    map: Mutex<HashMap<Key, Window>>,
}

impl RateLimiter {
    pub fn new(limit: u32, period: Duration) -> Self {
        Self {
            limit,
            period,
            max_keys: 100_000,
            map: Mutex::new(HashMap::new()),
        }
    }

    /// Records a hit; returns false when the key is over its limit for the current window.
    pub fn check(&self, key: &Key, now: Instant) -> bool {
        let mut map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        if map.len() >= self.max_keys && !map.contains_key(key) {
            let period = self.period;
            map.retain(|_, w| now.duration_since(w.start) < period);
            if map.len() >= self.max_keys {
                // Bound memory under a key flood: start over rather than grow without limit.
                map.clear();
            }
        }
        let w = map.entry(*key).or_insert(Window {
            start: now,
            count: 0,
        });
        if now.duration_since(w.start) >= self.period {
            *w = Window {
                start: now,
                count: 0,
            };
        }
        if w.count >= self.limit {
            return false;
        }
        w.count += 1;
        true
    }

    /// Drops expired windows.
    pub fn sweep(&self, now: Instant) {
        let mut map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        let period = self.period;
        map.retain(|_, w| now.duration_since(w.start) < period);
    }

    pub fn len(&self) -> usize {
        self.map.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// A per-visitor bucket plus a looser per-IP bucket (many visitors can share an IP).
pub struct Policy {
    pub visitor: RateLimiter,
    pub ip: RateLimiter,
}

impl Policy {
    pub fn new(per_visitor: u32, per_ip: u32, period: Duration) -> Self {
        Self {
            visitor: RateLimiter::new(per_visitor, period),
            ip: RateLimiter::new(per_ip, period),
        }
    }

    pub fn allow(&self, visitor: &Key, ip: &Key) -> bool {
        let now = Instant::now();
        let v = self.visitor.check(visitor, now);
        let i = self.ip.check(ip, now);
        v && i
    }

    pub fn sweep(&self) {
        let now = Instant::now();
        self.visitor.sweep(now);
        self.ip.sweep(now);
    }
}

pub struct Limits {
    pub views: Policy,
    pub claps: Policy,
    pub subscribe: Policy,
    pub stats: Policy,
    pub links: Policy,
    pub login_code: Policy,
    pub login_verify: Policy,
    pub account: Policy,
    pub recommend: Policy,
}

impl Default for Limits {
    fn default() -> Self {
        const MIN: Duration = Duration::from_secs(60);
        const HOUR: Duration = Duration::from_secs(3600);
        Self {
            views: Policy::new(60, 240, MIN),
            claps: Policy::new(30, 120, MIN),
            subscribe: Policy::new(5, 20, HOUR),
            stats: Policy::new(120, 480, MIN),
            links: Policy::new(20, 60, MIN),
            login_code: Policy::new(10, 40, HOUR),
            login_verify: Policy::new(10, 40, MIN),
            account: Policy::new(60, 240, MIN),
            recommend: Policy::new(60, 240, MIN),
        }
    }
}

impl Limits {
    pub fn sweep(&self) {
        for p in [
            &self.views,
            &self.claps,
            &self.subscribe,
            &self.stats,
            &self.links,
            &self.login_code,
            &self.login_verify,
            &self.account,
            &self.recommend,
        ] {
            p.sweep();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_and_resets() {
        let rl = RateLimiter::new(3, Duration::from_secs(10));
        let k = [1u8; 32];
        let t0 = Instant::now();
        assert!(rl.check(&k, t0));
        assert!(rl.check(&k, t0));
        assert!(rl.check(&k, t0));
        assert!(!rl.check(&k, t0));
        assert!(rl.check(&[2u8; 32], t0));
        assert!(rl.check(&k, t0 + Duration::from_secs(10)));
        rl.sweep(t0 + Duration::from_secs(25));
        assert!(rl.is_empty());
    }

    #[test]
    fn memory_is_bounded() {
        let mut rl = RateLimiter::new(1, Duration::from_secs(60));
        rl.max_keys = 10;
        let t0 = Instant::now();
        for i in 0..50u8 {
            let mut k = [0u8; 32];
            k[0] = i;
            rl.check(&k, t0);
        }
        assert!(rl.len() <= 10);
    }
}
