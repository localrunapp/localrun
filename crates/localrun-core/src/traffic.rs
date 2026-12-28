use std::collections::{BTreeMap, HashMap, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;

use crate::{lock, now};

const MINUTE: u64 = 60_000;
const RECENT_KEPT: usize = 50;
/// Limits of each minute, for addresses that receive a scan or an attack.
const NAMES_KEPT: usize = 100;
const VISITORS_KEPT: usize = 10_000;

/// A request that came through a tunnel.
#[derive(Clone, Debug, Serialize)]
pub struct Request {
    pub id: u64,
    /// Milliseconds since 1970.
    pub at: u64,
    pub method: String,
    /// Without the query, which often holds secrets.
    pub path: String,
    pub status: u16,
    pub milliseconds: u64,
}

/// What the proxy knows about who made a request.
#[derive(Default)]
pub(crate) struct Visitor {
    pub ip: Option<String>,
    /// Two letters.
    pub country: Option<String>,
    pub agent: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Count {
    pub name: String,
    pub requests: u64,
}

/// Connections count as requests when the protocol is not HTTP.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Traffic {
    pub requests: u64,
    pub visitors: u64,
    /// Answers with a code of 500 or more.
    pub errors: u64,
    pub bytes_received: u64,
    pub bytes_sent: u64,
    pub average_milliseconds: u64,
    /// Requests over time, oldest first.
    pub series: Vec<u64>,
    /// How long each part of the series is.
    pub series_minutes: u64,
    /// Milliseconds since 1970.
    pub series_start: u64,
    pub paths: Vec<Count>,
    pub countries: Vec<Count>,
    /// `phone`, `computer` or `program`.
    pub devices: Vec<Count>,
    pub statuses: Vec<Count>,
    /// Since LocalRun started, newest first.
    pub recent: Vec<Request>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Kind {
    Visitor,
    Path,
    Country,
    Device,
    Status,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Visitor => "visitor",
            Self::Path => "path",
            Self::Country => "country",
            Self::Device => "device",
            Self::Status => "status",
        }
    }
}

/// What came in a minute.
#[derive(Debug, Default)]
pub(crate) struct Minute {
    pub requests: u64,
    pub errors: u64,
    pub received: u64,
    pub sent: u64,
    pub milliseconds: u64,
    pub counts: HashMap<(Kind, String), u64>,
    names: HashMap<Kind, usize>,
}

impl Minute {
    fn count(&mut self, kind: Kind, name: String) {
        if let Some(requests) = self.counts.get_mut(&(kind, name.clone())) {
            *requests += 1;
            return;
        }
        let names = self.names.entry(kind).or_default();
        let limit = if kind == Kind::Visitor {
            VISITORS_KEPT
        } else {
            NAMES_KEPT
        };
        if *names < limit {
            *names += 1;
            self.counts.insert((kind, name), 1);
        }
    }
}

#[derive(Default)]
struct Pending {
    minutes: BTreeMap<u64, Minute>,
    recent: VecDeque<Request>,
    last_id: u64,
}

/// Counts what comes through the tunnels of an app until it is saved.
#[derive(Default)]
pub(crate) struct Counter {
    pending: Mutex<Pending>,
    /// Mixed with the addresses of the visitors, which are not kept.
    salt: String,
}

impl Counter {
    pub fn new(salt: &str) -> Self {
        Self {
            salt: salt.into(),
            ..Self::default()
        }
    }

    pub fn request(
        &self,
        visitor: &Visitor,
        method: &str,
        path: &str,
        status: u16,
        took: Duration,
    ) {
        let at = now();
        let milliseconds = took.as_millis() as u64;
        let mut pending = lock(&self.pending);
        let minute = pending.minutes.entry(at / MINUTE).or_default();
        minute.requests += 1;
        minute.milliseconds += milliseconds;
        if status >= 500 {
            minute.errors += 1;
        }
        if let Some(ip) = &visitor.ip {
            minute.count(Kind::Visitor, self.disguise(ip));
        }
        minute.count(Kind::Path, path.into());
        if let Some(country) = &visitor.country {
            minute.count(Kind::Country, country.clone());
        }
        minute.count(Kind::Device, device(&visitor.agent).into());
        minute.count(Kind::Status, status.to_string());
        pending.last_id += 1;
        let request = Request {
            id: pending.last_id,
            at,
            method: method.into(),
            path: path.into(),
            status,
            milliseconds,
        };
        pending.recent.push_front(request);
        pending.recent.truncate(RECENT_KEPT);
    }

    /// For protocols without requests.
    pub fn connection(&self) {
        self.minute(|minute| minute.requests += 1);
    }

    pub fn failure(&self) {
        self.minute(|minute| minute.errors += 1);
    }

    pub fn received(&self, bytes: usize) {
        self.minute(|minute| minute.received += bytes as u64);
    }

    pub fn sent(&self, bytes: usize) {
        self.minute(|minute| minute.sent += bytes as u64);
    }

    /// What was not saved yet.
    pub fn take(&self) -> Vec<(u64, Minute)> {
        std::mem::take(&mut lock(&self.pending).minutes)
            .into_iter()
            .collect()
    }

    pub fn recent(&self) -> Vec<Request> {
        lock(&self.pending).recent.iter().cloned().collect()
    }

    fn minute(&self, change: impl FnOnce(&mut Minute)) {
        change(
            lock(&self.pending)
                .minutes
                .entry(now() / MINUTE)
                .or_default(),
        );
    }

    fn disguise(&self, ip: &str) -> String {
        let mut hasher = DefaultHasher::new();
        (&self.salt, ip).hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }
}

fn device(agent: &str) -> &'static str {
    let agent = agent.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| agent.contains(word));
    if !agent.starts_with("mozilla/") || has(&["bot", "crawl", "spider", "headless"]) {
        "program"
    } else if has(&["mobile", "android", "iphone", "ipad"]) {
        "phone"
    } else {
        "computer"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visitor(ip: &str) -> Visitor {
        Visitor {
            ip: Some(ip.into()),
            country: Some("CL".into()),
            agent: "Mozilla/5.0 (iPhone) Mobile".into(),
        }
    }

    #[test]
    fn counts_until_it_is_taken() {
        let counter = Counter::new("salt");
        for (ip, status) in [("1.1.1.1", 200), ("1.1.1.1", 500), ("2.2.2.2", 200)] {
            counter.request(
                &visitor(ip),
                "GET",
                "/pay",
                status,
                Duration::from_millis(10),
            );
        }
        let taken = counter.take();
        // The clock may move to another minute in between
        let total =
            |value: fn(&Minute) -> u64| taken.iter().map(|(_, minute)| value(minute)).sum::<u64>();
        assert_eq!(
            (
                total(|minute| minute.requests),
                total(|minute| minute.errors)
            ),
            (3, 1)
        );
        assert_eq!(total(|minute| minute.milliseconds), 30);
        let paths = total(|minute| minute.counts[&(Kind::Path, "/pay".into())]);
        assert_eq!(paths, 3);
        let names = taken.iter().flat_map(|(_, minute)| minute.counts.keys());
        assert!(names.clone().all(|(_, name)| !name.contains("1.1.1.1")));
        assert!(counter.take().is_empty());
        assert_eq!(counter.recent().len(), 3);
    }

    #[test]
    fn tells_programs_from_people() {
        assert_eq!(device("Stripe/1.0 (+https://stripe.com)"), "program");
        assert_eq!(device("Mozilla/5.0 (compatible; Googlebot/2.1)"), "program");
        assert_eq!(
            device("Mozilla/5.0 (Macintosh; Intel Mac OS X)"),
            "computer"
        );
        assert_eq!(device(""), "program");
    }

    #[test]
    fn limits_the_names_it_keeps() {
        let mut minute = Minute::default();
        for number in 0..NAMES_KEPT + 10 {
            minute.count(Kind::Path, number.to_string());
        }
        minute.count(Kind::Path, "0".into());
        assert_eq!(minute.counts.len(), NAMES_KEPT);
        assert_eq!(minute.counts[&(Kind::Path, "0".into())], 2);
    }
}
