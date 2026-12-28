use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{BuildHasher, RandomState};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;

use crate::{lock, now};

const MINUTE: u64 = 60_000;
const MINUTES_SHOWN: usize = 60;
const RECENT_KEPT: usize = 50;
const TOP_SHOWN: usize = 6;
/// Limits for addresses that receive a scan or an attack.
const NAMES_KEPT: usize = 500;
const VISITORS_KEPT: usize = 100_000;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Device {
    Phone,
    Computer,
    /// Programs, such as webhooks and crawlers.
    Program,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Count {
    pub name: String,
    pub requests: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Traffic {
    pub requests: u64,
    pub visitors: usize,
    /// Answers with a code of 500 or more.
    pub errors: u64,
    pub bytes_received: u64,
    pub bytes_sent: u64,
    pub average_milliseconds: u64,
    /// Requests of each of the last 60 minutes, oldest first.
    pub per_minute: Vec<u64>,
    pub paths: Vec<Count>,
    pub countries: Vec<Count>,
    pub devices: Vec<(Device, u64)>,
    pub statuses: Vec<Count>,
    /// Newest first.
    pub recent: Vec<Request>,
}

#[derive(Default)]
struct Totals {
    requests: u64,
    errors: u64,
    bytes_received: u64,
    bytes_sent: u64,
    milliseconds: u64,
    minutes: VecDeque<(u64, u64)>,
    visitors: HashSet<u64>,
    paths: HashMap<String, u64>,
    countries: HashMap<String, u64>,
    devices: HashMap<Device, u64>,
    statuses: HashMap<String, u64>,
    recent: VecDeque<Request>,
}

/// Counts in memory what comes through a tunnel. The addresses of the visitors are not kept, only a number made from them.
#[derive(Default)]
pub(crate) struct Counter {
    totals: Mutex<Totals>,
    hasher: RandomState,
}

impl Counter {
    pub fn request(
        &self,
        visitor: &Visitor,
        method: &str,
        path: &str,
        status: u16,
        took: Duration,
    ) {
        self.request_at(now(), visitor, method, path, status, took);
    }

    fn request_at(
        &self,
        at: u64,
        visitor: &Visitor,
        method: &str,
        path: &str,
        status: u16,
        took: Duration,
    ) {
        let milliseconds = took.as_millis() as u64;
        let mut totals = lock(&self.totals);
        totals.requests += 1;
        totals.milliseconds += milliseconds;
        if status >= 500 {
            totals.errors += 1;
        }
        let minute = at / MINUTE;
        match totals.minutes.back_mut() {
            Some((last, requests)) if *last == minute => *requests += 1,
            _ => totals.minutes.push_back((minute, 1)),
        }
        if totals.minutes.len() > MINUTES_SHOWN {
            totals.minutes.pop_front();
        }
        if let Some(ip) = &visitor.ip {
            if totals.visitors.len() < VISITORS_KEPT {
                totals.visitors.insert(self.hasher.hash_one(ip));
            }
        }
        count(&mut totals.paths, path);
        if let Some(country) = &visitor.country {
            count(&mut totals.countries, country);
        }
        *totals.devices.entry(device(&visitor.agent)).or_default() += 1;
        count(&mut totals.statuses, &status.to_string());
        let request = Request {
            id: totals.requests,
            at,
            method: method.into(),
            path: path.into(),
            status,
            milliseconds,
        };
        totals.recent.push_front(request);
        totals.recent.truncate(RECENT_KEPT);
    }

    pub fn received(&self, bytes: usize) {
        lock(&self.totals).bytes_received += bytes as u64;
    }

    pub fn sent(&self, bytes: usize) {
        lock(&self.totals).bytes_sent += bytes as u64;
    }

    pub fn traffic(&self) -> Traffic {
        self.traffic_at(now())
    }

    fn traffic_at(&self, at: u64) -> Traffic {
        let totals = lock(&self.totals);
        let first = (at / MINUTE + 1).saturating_sub(MINUTES_SHOWN as u64);
        let mut per_minute = vec![0; MINUTES_SHOWN];
        for (minute, requests) in &totals.minutes {
            let shown = minute
                .checked_sub(first)
                .and_then(|index| per_minute.get_mut(index as usize));
            if let Some(shown) = shown {
                *shown = *requests;
            }
        }
        let mut devices: Vec<_> = totals
            .devices
            .iter()
            .map(|(&key, &value)| (key, value))
            .collect();
        devices.sort_by_key(|(_, requests)| std::cmp::Reverse(*requests));
        Traffic {
            requests: totals.requests,
            visitors: totals.visitors.len(),
            errors: totals.errors,
            bytes_received: totals.bytes_received,
            bytes_sent: totals.bytes_sent,
            average_milliseconds: totals
                .milliseconds
                .checked_div(totals.requests)
                .unwrap_or(0),
            per_minute,
            paths: top(&totals.paths),
            countries: top(&totals.countries),
            devices,
            statuses: top(&totals.statuses),
            recent: totals.recent.iter().cloned().collect(),
        }
    }
}

fn count(counts: &mut HashMap<String, u64>, name: &str) {
    if let Some(requests) = counts.get_mut(name) {
        *requests += 1;
    } else if counts.len() < NAMES_KEPT {
        counts.insert(name.into(), 1);
    }
}

fn top(counts: &HashMap<String, u64>) -> Vec<Count> {
    let mut list: Vec<Count> = counts
        .iter()
        .map(|(name, &requests)| Count {
            name: name.clone(),
            requests,
        })
        .collect();
    list.sort_by(|one, other| {
        other
            .requests
            .cmp(&one.requests)
            .then_with(|| one.name.cmp(&other.name))
    });
    list.truncate(TOP_SHOWN);
    list
}

fn device(agent: &str) -> Device {
    let agent = agent.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| agent.contains(word));
    if !agent.starts_with("mozilla/") || has(&["bot", "crawl", "spider", "headless"]) {
        Device::Program
    } else if has(&["mobile", "android", "iphone", "ipad"]) {
        Device::Phone
    } else {
        Device::Computer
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
    fn adds_up_the_requests() {
        let counter = Counter::default();
        let at = 100 * MINUTE;
        let took = Duration::from_millis;
        counter.request_at(at - MINUTE, &visitor("1.1.1.1"), "GET", "/", 200, took(10));
        counter.request_at(at, &visitor("1.1.1.1"), "GET", "/", 500, took(30));
        counter.request_at(at, &visitor("2.2.2.2"), "POST", "/pay", 200, took(20));
        let traffic = counter.traffic_at(at);
        assert_eq!(
            (traffic.requests, traffic.visitors, traffic.errors),
            (3, 2, 1)
        );
        assert_eq!(traffic.average_milliseconds, 20);
        assert_eq!(traffic.per_minute[58..], [1, 2]);
        assert_eq!(
            traffic.paths[0],
            Count {
                name: "/".into(),
                requests: 2
            }
        );
        assert_eq!(traffic.recent[0].path, "/pay");
        assert_eq!(traffic.devices, [(Device::Phone, 3)]);
    }

    #[test]
    fn forgets_the_minutes_that_are_not_shown() {
        let counter = Counter::default();
        counter.request_at(
            5 * MINUTE,
            &visitor("1.1.1.1"),
            "GET",
            "/",
            200,
            Duration::ZERO,
        );
        assert_eq!(
            counter
                .traffic_at(65 * MINUTE)
                .per_minute
                .iter()
                .sum::<u64>(),
            0
        );
        assert_eq!(counter.traffic_at(64 * MINUTE).per_minute[0], 1);
    }

    #[test]
    fn tells_programs_from_people() {
        assert_eq!(device("Stripe/1.0 (+https://stripe.com)"), Device::Program);
        assert_eq!(
            device("Mozilla/5.0 (compatible; Googlebot/2.1)"),
            Device::Program
        );
        assert_eq!(
            device("Mozilla/5.0 (Macintosh; Intel Mac OS X)"),
            Device::Computer
        );
        assert_eq!(device(""), Device::Program);
    }

    #[test]
    fn limits_the_names_it_keeps() {
        let mut counts = HashMap::new();
        for number in 0..NAMES_KEPT + 10 {
            count(&mut counts, &number.to_string());
        }
        assert_eq!(counts.len(), NAMES_KEPT);
    }
}
