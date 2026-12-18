//! Daily counters for users, apps and providers, plus provider health.
//! Everything resets at midnight UTC and can be saved to a small JSON file.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

pub const DAY: i64 = 86_400;

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn day_of(t: i64) -> i64 {
    t.div_euclid(DAY)
}

/// Seconds until the daily counters reset.
pub fn secs_to_reset(t: i64) -> i64 {
    (day_of(t) + 1) * DAY - t
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Counter {
    pub requests: u64,
    pub tokens: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Limits {
    pub requests: Option<u64>,
    pub tokens: Option<u64>,
    pub rpm: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denied {
    /// Index of the scope that ran out, and whether it was the per-minute limit.
    Daily(usize),
    Minute(usize),
}

#[derive(Debug, Clone, Default)]
pub struct Health {
    pub cooldown_until: i64,
    pub failures: u32,
    pub last_error: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
struct Snapshot {
    day: i64,
    users: HashMap<String, Counter>,
    providers: HashMap<String, Counter>,
    #[serde(default)]
    alerted: HashSet<String>,
}

#[derive(Default)]
struct Inner {
    day: i64,
    users: HashMap<String, Counter>,
    providers: HashMap<String, Counter>,
    minute: HashMap<String, (i64, u32)>,
    health: HashMap<String, Health>,
    alerted: HashSet<String>,
    dirty: bool,
}

impl Inner {
    fn roll(&mut self, t: i64) {
        let d = day_of(t);
        if d != self.day {
            self.day = d;
            self.users.clear();
            self.providers.clear();
            self.alerted.clear();
            self.dirty = true;
        }
    }

    fn minute_count(&self, id: &str, t: i64) -> u32 {
        match self.minute.get(id) {
            Some((m, n)) if *m == t / 60 => *n,
            _ => 0,
        }
    }

    fn bump_minute(&mut self, id: &str, t: i64) {
        let m = t / 60;
        let e = self.minute.entry(id.to_string()).or_insert((m, 0));
        if e.0 != m {
            *e = (m, 0);
        }
        e.1 += 1;
    }
}

pub struct Usage {
    inner: Mutex<Inner>,
}

impl Default for Usage {
    fn default() -> Self {
        Self::new(now())
    }
}

impl Usage {
    pub fn new(t: i64) -> Self {
        Self { inner: Mutex::new(Inner { day: day_of(t), ..Default::default() }) }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Check every scope (user, app...) and, only if all pass, count one request in each.
    pub fn reserve(&self, scopes: &[(String, Limits)], t: i64) -> Result<(), Denied> {
        let mut g = self.lock();
        g.roll(t);
        for (i, (id, lim)) in scopes.iter().enumerate() {
            let c = g.users.get(id).copied().unwrap_or_default();
            if lim.requests.is_some_and(|l| c.requests >= l) || lim.tokens.is_some_and(|l| c.tokens >= l) {
                return Err(Denied::Daily(i));
            }
            if lim.rpm.is_some_and(|l| g.minute_count(id, t) >= l) {
                return Err(Denied::Minute(i));
            }
        }
        for (id, lim) in scopes {
            g.users.entry(id.clone()).or_default().requests += 1;
            if lim.rpm.is_some() {
                g.bump_minute(id, t);
            }
        }
        g.dirty = true;
        Ok(())
    }

    /// Give a request back (for example when no provider could answer it).
    pub fn release(&self, scopes: &[(String, Limits)]) {
        let mut g = self.lock();
        for (id, _) in scopes {
            if let Some(c) = g.users.get_mut(id) {
                c.requests = c.requests.saturating_sub(1);
            }
        }
    }

    pub fn add_tokens(&self, ids: &[String], provider: &str, tokens: u64, t: i64) {
        let mut g = self.lock();
        g.roll(t);
        for id in ids {
            g.users.entry(id.clone()).or_default().tokens += tokens;
        }
        g.providers.entry(provider.to_string()).or_default().tokens += tokens;
        g.dirty = true;
    }

    pub fn user(&self, id: &str) -> Counter {
        self.lock().users.get(id).copied().unwrap_or_default()
    }

    pub fn provider(&self, name: &str) -> Counter {
        self.lock().providers.get(name).copied().unwrap_or_default()
    }

    /// Can this provider take one more request right now?
    pub fn provider_ready(&self, name: &str, lim: Limits, t: i64) -> bool {
        let mut g = self.lock();
        g.roll(t);
        if g.health.get(name).is_some_and(|h| h.cooldown_until > t) {
            return false;
        }
        let c = g.providers.get(name).copied().unwrap_or_default();
        if lim.requests.is_some_and(|l| c.requests >= l) || lim.tokens.is_some_and(|l| c.tokens >= l) {
            return false;
        }
        let key = format!("provider:{name}");
        !lim.rpm.is_some_and(|l| g.minute_count(&key, t) >= l)
    }

    pub fn provider_reserve(&self, name: &str, t: i64) {
        let mut g = self.lock();
        g.roll(t);
        g.providers.entry(name.to_string()).or_default().requests += 1;
        g.bump_minute(&format!("provider:{name}"), t);
        g.dirty = true;
    }

    pub fn provider_ok(&self, name: &str) {
        let mut g = self.lock();
        let h = g.health.entry(name.to_string()).or_default();
        h.failures = 0;
    }

    /// Record a failure. `cooldown` forces a pause (429 or a bad key);
    /// otherwise three failures in a row pause the provider for 30 seconds.
    pub fn provider_failed(&self, name: &str, error: String, cooldown: Option<i64>, t: i64) {
        let mut g = self.lock();
        let h = g.health.entry(name.to_string()).or_default();
        h.failures += 1;
        h.last_error = Some(error);
        let pause = cooldown.or(if h.failures >= 3 { Some(30) } else { None });
        if let Some(p) = pause {
            h.cooldown_until = h.cooldown_until.max(t + p);
        }
    }

    pub fn health(&self, name: &str) -> Health {
        self.lock().health.get(name).cloned().unwrap_or_default()
    }

    /// Returns true the first time a given alert key is raised today.
    pub fn first_alert_today(&self, key: &str, t: i64) -> bool {
        let mut g = self.lock();
        g.roll(t);
        let fresh = g.alerted.insert(key.to_string());
        if fresh {
            g.dirty = true;
        }
        fresh
    }

    /// Callers seen today, busiest first. The app-wide counter ("<key>|app") and the
    /// speech-and-images counter ("<caller>#media") share the map but are not callers.
    pub fn top_users(&self, n: usize) -> (usize, Vec<(String, Counter)>) {
        let g = self.lock();
        let mut v: Vec<_> =
            g.users.iter().filter(|(k, _)| !k.ends_with("|app") && !k.ends_with("#media")).map(|(k, c)| (k.clone(), *c)).collect();
        v.sort_by(|a, b| b.1.tokens.cmp(&a.1.tokens).then(b.1.requests.cmp(&a.1.requests)));
        let total = v.len();
        v.truncate(n);
        (total, v)
    }

    /// JSON snapshot if something changed since the last call.
    pub fn take_snapshot(&self) -> Option<String> {
        let mut g = self.lock();
        if !g.dirty {
            return None;
        }
        g.dirty = false;
        let snap = Snapshot {
            day: g.day,
            users: g.users.clone(),
            providers: g.providers.clone(),
            alerted: g.alerted.clone(),
        };
        serde_json::to_string(&snap).ok()
    }

    /// Restore today's counters. Yesterday's file is ignored.
    pub fn restore(&self, json: &str, t: i64) -> bool {
        let Ok(snap) = serde_json::from_str::<Snapshot>(json) else { return false };
        if snap.day != day_of(t) {
            return false;
        }
        let mut g = self.lock();
        g.day = snap.day;
        g.users = snap.users;
        g.providers = snap.providers;
        g.alerted = snap.alerted;
        true
    }
}

/// Write the snapshot next to its final place, then rename, so a crash never leaves half a file.
pub fn save(usage: &Usage, path: &str) -> std::io::Result<()> {
    let Some(json) = usage.take_snapshot() else { return Ok(()) };
    if let Some(dir) = std::path::Path::new(path).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)?;
        }
    }
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1_800_000_000;

    fn lim(r: u64, t: u64) -> Limits {
        Limits { requests: Some(r), tokens: Some(t), rpm: None }
    }

    #[test]
    fn app_counter_is_not_a_user() {
        let u = Usage::new(T);
        let s = vec![("backend|app-server".to_string(), lim(10, 1000)), ("backend|app".to_string(), lim(100, 10000))];
        u.reserve(&s, T).unwrap();
        let (total, top) = u.top_users(10);
        assert_eq!(total, 1);
        assert_eq!(top[0].0, "backend|app-server");
    }

    #[test]
    fn daily_request_cap() {
        let u = Usage::new(T);
        let s = vec![("u1".to_string(), lim(2, 1000))];
        assert!(u.reserve(&s, T).is_ok());
        assert!(u.reserve(&s, T).is_ok());
        assert_eq!(u.reserve(&s, T), Err(Denied::Daily(0)));
    }

    #[test]
    fn token_cap_and_midnight_reset() {
        let u = Usage::new(T);
        let s = vec![("u1".to_string(), lim(100, 50))];
        u.reserve(&s, T).unwrap();
        u.add_tokens(&["u1".into()], "p", 60, T);
        assert_eq!(u.reserve(&s, T), Err(Denied::Daily(0)));
        let tomorrow = T + secs_to_reset(T);
        assert!(u.reserve(&s, tomorrow).is_ok());
        assert_eq!(u.user("u1"), Counter { requests: 1, tokens: 0 });
    }

    #[test]
    fn all_scopes_must_pass_and_nothing_is_counted_on_denial() {
        let u = Usage::new(T);
        let s = vec![("user".to_string(), lim(10, 1000)), ("app".to_string(), lim(1, 1000))];
        u.reserve(&s, T).unwrap();
        assert_eq!(u.reserve(&s, T), Err(Denied::Daily(1)));
        assert_eq!(u.user("user").requests, 1);
    }

    #[test]
    fn per_minute_limit() {
        let u = Usage::new(T);
        let s = vec![("u".to_string(), Limits { rpm: Some(2), ..Default::default() })];
        let t0 = (T / 60) * 60;
        u.reserve(&s, t0).unwrap();
        u.reserve(&s, t0 + 1).unwrap();
        assert_eq!(u.reserve(&s, t0 + 2), Err(Denied::Minute(0)));
        assert!(u.reserve(&s, t0 + 61).is_ok());
    }

    #[test]
    fn provider_cooldown_and_breaker() {
        let u = Usage::new(T);
        let l = Limits::default();
        u.provider_failed("p", "429".into(), Some(60), T);
        assert!(!u.provider_ready("p", l, T + 10));
        assert!(u.provider_ready("p", l, T + 61));
        u.provider_failed("q", "500".into(), None, T);
        u.provider_failed("q", "500".into(), None, T);
        assert!(u.provider_ready("q", l, T));
        u.provider_failed("q", "500".into(), None, T);
        assert!(!u.provider_ready("q", l, T + 1));
    }

    #[test]
    fn provider_daily_quota() {
        let u = Usage::new(T);
        let l = Limits { requests: Some(1), ..Default::default() };
        assert!(u.provider_ready("p", l, T));
        u.provider_reserve("p", T);
        assert!(!u.provider_ready("p", l, T));
    }

    #[test]
    fn snapshot_roundtrip_same_day_only() {
        let u = Usage::new(T);
        u.reserve(&[("u".into(), Limits::default())], T).unwrap();
        let json = u.take_snapshot().unwrap();
        assert!(u.take_snapshot().is_none());
        let v = Usage::new(T);
        assert!(v.restore(&json, T));
        assert_eq!(v.user("u").requests, 1);
        let w = Usage::new(T + DAY);
        assert!(!w.restore(&json, T + DAY));
    }
}
