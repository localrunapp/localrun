//! Finds the apps running on this machine and publishes them.

mod accounts;
mod cloudflare;
mod detect;
mod dns;
mod docker;
mod engine;
mod files;
mod programs;
mod proxy;
mod traffic;
mod tunnel;
mod usage;

pub use accounts::AccountView;
pub use detect::{at_port, App, Source};
pub use engine::{AppView, Engine, Event, EventKind, Visibility, Who};
pub use files::{data_file, write_private};
pub use traffic::{Count, Device, Request, Traffic};
pub use tunnel::{cloudflared, Cloudflared, Tunnel};
pub use usage::Usage;

use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

/// Milliseconds since 1970.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
