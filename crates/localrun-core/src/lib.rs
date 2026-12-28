//! Finds the apps running on this machine and publishes them.

mod accounts;
mod cloudflare;
mod detect;
mod dns;
mod docker;
mod engine;
mod files;
mod health;
mod ngrok;
mod pinggy;
mod programs;
mod proxy;
mod relay;
mod store;
mod traffic;
mod tunnel;
mod usage;
mod way;

pub use accounts::AccountView;
pub use detect::{App, Source};
pub use engine::{AppView, Engine, Event, EventKind, Providers, Visibility, Who};
pub use files::{data_file, write_private};
pub use health::Health;
pub use store::{AppTraffic, Period, Summary};
pub use traffic::{Count, Request, Traffic};
pub use tunnel::{cloudflared, Cloudflared};
pub use usage::Usage;
pub use way::{Missing, Offer, Plan, Protocol, Provider, Way};

use std::hash::{BuildHasher, RandomState};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

/// Milliseconds since 1970.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

/// Not to be guessed by others.
fn random() -> u64 {
    RandomState::new().hash_one(now())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
