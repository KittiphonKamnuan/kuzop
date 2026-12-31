//! In-memory fixed-window rate limiting keyed by hashed visitor / IP keys.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::account::{LoginGuesses, MAX_CODES_PER_NETWORK};

type Key = [u8; 32];

const MIN: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(3600);
const DAY: Duration = Duration::from_secs(86_400);

/// So that nobody can keep filling a stranger's inbox through the sign-up form.
pub const MAX_CONFIRMATIONS_PER_DAY: u32 = 5;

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
        take_all(&[(self, key)], now).is_ok()
    }

    /// Undoes one hit, for something that was reserved but did not happen.
    pub fn give_back(&self, key: &Key) {
        let mut map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(w) = map.get_mut(key) {
            w.count = w.count.saturating_sub(1);
        }
    }

    fn has_room(&self, map: &HashMap<Key, Window>, key: &Key, now: Instant) -> bool {
        let used = match map.get(key) {
            Some(w) if now.duration_since(w.start) < self.period => w.count,
            _ => 0,
        };
        used < self.limit
    }

    fn add(&self, map: &mut HashMap<Key, Window>, key: &Key, now: Instant) {
        if map.len() >= self.max_keys && !map.contains_key(key) {
            let period = self.period;
            map.retain(|_, w| now.duration_since(w.start) < period);
            if map.len() >= self.max_keys {
                // Bound memory under a key flood: start over rather than grow without limit.
                map.clear();
            }
        }
        let fresh = Window {
            start: now,
            count: 0,
        };
        let w = map.entry(*key).or_insert(fresh);
        if now.duration_since(w.start) >= self.period {
            *w = fresh;
        }
        w.count += 1;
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

/// Records a hit in every bucket, or in none of them when one is full; the error is the index
/// of the first full one. Each limiter may appear once, and callers sharing limiters must list
/// them in the same order (all locks are held together).
fn take_all(buckets: &[(&RateLimiter, &Key)], now: Instant) -> Result<(), usize> {
    let mut maps: Vec<_> = buckets
        .iter()
        .map(|(l, _)| l.map.lock().unwrap_or_else(|e| e.into_inner()))
        .collect();
    for (i, (l, key)) in buckets.iter().enumerate() {
        if !l.has_room(&maps[i], key, now) {
            return Err(i);
        }
    }
    for (i, (l, key)) in buckets.iter().enumerate() {
        l.add(&mut maps[i], key, now);
    }
    Ok(())
}

/// Bucket keys of one request, see [`crate::visitor::rate_keys`].
pub struct RateKeys {
    pub visitor: Key,
    /// The IPv4 address, or the IPv6 /64 (one customer line has at least that many addresses).
    pub ip: Key,
    /// The IPv6 /48; `None` for IPv4.
    pub wide: Option<Key>,
}

impl RateKeys {
    /// The largest network that is still likely to be one customer.
    pub fn network(&self) -> &Key {
        self.wide.as_ref().unwrap_or(&self.ip)
    }
}

/// How much more an IPv6 /48 may do than one /64 in it.
const WIDE_FACTOR: u32 = 4;

/// A per-visitor bucket plus looser per-IP and per-IPv6-/48 buckets (many visitors can share an IP).
pub struct Policy {
    pub visitor: RateLimiter,
    pub ip: RateLimiter,
    pub wide: RateLimiter,
}

impl Policy {
    pub fn new(per_visitor: u32, per_ip: u32, period: Duration) -> Self {
        Self {
            visitor: RateLimiter::new(per_visitor, period),
            ip: RateLimiter::new(per_ip, period),
            wide: RateLimiter::new(per_ip * WIDE_FACTOR, period),
        }
    }

    /// A refused request uses up nothing, so one visitor over the limit does not
    /// block the others behind the same address.
    pub fn allow(&self, k: &RateKeys) -> bool {
        let mut buckets = vec![(&self.visitor, &k.visitor), (&self.ip, &k.ip)];
        if let Some(wide) = &k.wide {
            buckets.push((&self.wide, wide));
        }
        take_all(&buckets, Instant::now()).is_ok()
    }

    pub fn sweep(&self) {
        let now = Instant::now();
        self.visitor.sweep(now);
        self.ip.sweep(now);
        self.wide.sweep(now);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MailKind {
    LoginCode,
    Confirmation,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MailRefused {
    /// This network had its share.
    Network,
    /// The whole site reached its cap.
    Site,
}

/// Caps the emails that visitors can trigger, so nobody can use up the provider's quota.
/// Confirmations get at most half of it, which keeps sign-in working when they run out,
/// and one network at most a quarter. Kept in memory: a restart starts over.
pub struct MailBudget {
    net_hour: RateLimiter,
    net_day: RateLimiter,
    confirm_hour: RateLimiter,
    confirm_day: RateLimiter,
    hour: RateLimiter,
    day: RateLimiter,
}

/// The one key of the site-wide buckets.
const SITE: Key = [0; 32];

impl MailBudget {
    pub fn new(per_hour: u32, per_day: u32) -> Self {
        Self {
            net_hour: RateLimiter::new(per_hour.div_ceil(4), HOUR),
            net_day: RateLimiter::new(per_day.div_ceil(4), DAY),
            confirm_hour: RateLimiter::new(per_hour.div_ceil(2), HOUR),
            confirm_day: RateLimiter::new(per_day.div_ceil(2), DAY),
            hour: RateLimiter::new(per_hour, HOUR),
            day: RateLimiter::new(per_day, DAY),
        }
    }

    fn buckets<'a>(&'a self, kind: MailKind, network: &'a Key) -> Vec<(&'a RateLimiter, &'a Key)> {
        let mut b = vec![(&self.net_hour, network), (&self.net_day, network)];
        if kind == MailKind::Confirmation {
            b.extend([(&self.confirm_hour, &SITE), (&self.confirm_day, &SITE)]);
        }
        b.extend([(&self.hour, &SITE), (&self.day, &SITE)]);
        b
    }

    /// Reserves one email.
    pub fn take(&self, kind: MailKind, network: &Key) -> Result<(), MailRefused> {
        take_all(&self.buckets(kind, network), Instant::now()).map_err(|i| {
            if i < 2 {
                MailRefused::Network
            } else {
                tracing::warn!("outgoing email cap reached (MAIL_MAX_PER_HOUR, MAIL_MAX_PER_DAY)");
                MailRefused::Site
            }
        })
    }

    /// Returns a reservation when no email went out.
    pub fn give_back(&self, kind: MailKind, network: &Key) {
        for (l, key) in self.buckets(kind, network) {
            l.give_back(key);
        }
    }

    fn sweep(&self) {
        let now = Instant::now();
        for l in [
            &self.net_hour,
            &self.net_day,
            &self.confirm_hour,
            &self.confirm_day,
            &self.hour,
            &self.day,
        ] {
            l.sweep(now);
        }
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
    /// Codes one network may request for one address per day.
    pub login_code_network: RateLimiter,
    pub login_guesses: LoginGuesses,
    /// Confirmation emails to one address per day.
    pub confirm_address: RateLimiter,
    pub mail: MailBudget,
}

impl Limits {
    pub fn new(mails_per_hour: u32, mails_per_day: u32) -> Self {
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
            login_code_network: RateLimiter::new(MAX_CODES_PER_NETWORK, DAY),
            login_guesses: LoginGuesses::default(),
            confirm_address: RateLimiter::new(MAX_CONFIRMATIONS_PER_DAY, DAY),
            mail: MailBudget::new(mails_per_hour, mails_per_day),
        }
    }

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
        self.login_code_network.sweep(Instant::now());
        self.login_guesses.sweep(Instant::now());
        self.confirm_address.sweep(Instant::now());
        self.mail.sweep();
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

    fn keys(visitor: u8, ip: u8, wide: Option<u8>) -> RateKeys {
        RateKeys {
            visitor: [visitor; 32],
            ip: [ip; 32],
            wide: wide.map(|w| [w; 32]),
        }
    }

    #[test]
    fn refused_requests_use_up_nothing() {
        let p = Policy::new(2, 3, MIN);
        let allowed = (0..20).filter(|_| p.allow(&keys(1, 9, None))).count();
        assert_eq!(allowed, 2);
        assert!(p.allow(&keys(2, 9, None)), "the shared bucket has room");
        assert!(!p.allow(&keys(2, 9, None)), "3 per address");
        assert!(p.allow(&keys(2, 8, None)), "own bucket was not charged");
    }

    #[test]
    fn wide_networks_have_their_own_cap() {
        let p = Policy::new(5, 5, MIN);
        let allowed = (0..100u8).filter(|i| p.allow(&keys(*i, *i, Some(1))));
        assert_eq!(allowed.count(), 20);
        assert!(p.allow(&keys(200, 200, Some(2))));
    }

    #[test]
    fn mail_budget_shares() {
        let take = |b: &MailBudget, kind, net: u8| b.take(kind, &[net; 32]);
        let b = MailBudget::new(8, 100);
        for net in [1, 1, 2, 2] {
            assert_eq!(take(&b, MailKind::Confirmation, net), Ok(()));
        }
        assert_eq!(
            take(&b, MailKind::LoginCode, 1),
            Err(MailRefused::Network),
            "a quarter per network"
        );
        assert_eq!(
            take(&b, MailKind::Confirmation, 3),
            Err(MailRefused::Site),
            "half for confirmations"
        );
        for net in [3, 3, 4, 4] {
            assert_eq!(take(&b, MailKind::LoginCode, net), Ok(()));
        }
        assert_eq!(take(&b, MailKind::LoginCode, 5), Err(MailRefused::Site));
        b.give_back(MailKind::LoginCode, &[4; 32]);
        assert_eq!(take(&b, MailKind::LoginCode, 5), Ok(()));
        assert_eq!(
            take(&MailBudget::new(0, 0), MailKind::LoginCode, 1),
            Err(MailRefused::Network)
        );
    }
}
