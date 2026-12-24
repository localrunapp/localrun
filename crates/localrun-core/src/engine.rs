use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tokio::sync::Mutex as AsyncMutex;

use crate::detect::{self, App, Detector};
use crate::tunnel::Tunnel;
use crate::usage::{Meter, Usage};

const EVENTS_KEPT: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Private,
    Opening,
    Internet,
}

#[derive(Clone, Debug, Serialize)]
pub struct AppView {
    #[serde(flatten)]
    pub app: App,
    pub port: u16,
    pub running: bool,
    pub visibility: Visibility,
    pub url: Option<String>,
    /// Milliseconds since 1970.
    pub published_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Published,
    Closed,
    Failed,
    /// Closed without anyone asking.
    Lost,
}

#[derive(Clone, Debug, Serialize)]
pub struct Event {
    pub id: u64,
    /// Milliseconds since 1970.
    pub at: u64,
    pub kind: EventKind,
    pub app: String,
    pub port: u16,
    /// The address, or the error.
    pub detail: Option<String>,
}

#[derive(Default)]
struct History {
    events: VecDeque<Event>,
    last_id: u64,
}

struct Published {
    app: App,
    /// Missing while it opens.
    tunnel: Option<Tunnel>,
    since: u64,
}

#[derive(Default)]
pub struct Engine {
    detector: AsyncMutex<Detector>,
    detected: Mutex<Vec<App>>,
    published: Mutex<BTreeMap<u16, Published>>,
    history: Mutex<History>,
    meter: Meter,
}

impl Engine {
    /// The apps running now, and the published ones even if they stopped.
    pub async fn apps(&self) -> Vec<AppView> {
        let detected = self.detector.lock().await.scan().await;
        *lock(&self.detected) = detected.clone();

        let mut published = lock(&self.published);
        published.retain(|_, entry| {
            let Some(tunnel) = entry.tunnel.as_ref().filter(|tunnel| !tunnel.is_alive()) else {
                return true;
            };
            self.record(EventKind::Lost, &entry.app, Some(tunnel.url.clone()));
            false
        });
        let mut views: BTreeMap<u16, AppView> = detected
            .into_iter()
            .map(|app| (app.address.port(), view(app, true)))
            .collect();
        for (port, entry) in published.iter() {
            let row = views
                .entry(*port)
                .or_insert_with(|| view(entry.app.clone(), false));
            row.url = entry.tunnel.as_ref().map(|tunnel| tunnel.url.clone());
            row.published_at = entry.tunnel.as_ref().map(|_| entry.since);
            row.visibility = match entry.tunnel {
                Some(_) => Visibility::Internet,
                None => Visibility::Opening,
            };
        }
        views.into_values().collect()
    }

    /// Publishes the app that answers on a port and returns its address.
    pub async fn publish(&self, port: u16) -> Result<String, String> {
        let app = match self.app(port) {
            Some(app) => app,
            None => detect::at_port(port)
                .await
                .ok_or_else(|| format!("No app answers on port {port}"))?,
        };
        {
            let mut published = lock(&self.published);
            if published.contains_key(&port) {
                return Err(format!("Port {port} is already published"));
            }
            let entry = Published {
                app: app.clone(),
                tunnel: None,
                since: now(),
            };
            published.insert(port, entry);
        }
        match Tunnel::open(app.address).await {
            Ok(tunnel) => {
                let url = tunnel.url.clone();
                // Someone may have closed it while it opened
                match lock(&self.published).get_mut(&port) {
                    Some(entry) => {
                        entry.tunnel = Some(tunnel);
                        entry.since = now();
                    }
                    None => return Err("Cancelled".into()),
                }
                self.record(EventKind::Published, &app, Some(url.clone()));
                Ok(url)
            }
            Err(error) => {
                lock(&self.published).remove(&port);
                self.record(EventKind::Failed, &app, Some(error.clone()));
                Err(error)
            }
        }
    }

    pub async fn unpublish(&self, port: u16) {
        let Some(entry) = lock(&self.published).remove(&port) else {
            return;
        };
        if let Some(tunnel) = entry.tunnel {
            tunnel.close().await;
            self.record(EventKind::Closed, &entry.app, None);
        }
    }

    /// What happened to the tunnels since LocalRun started, newest first.
    pub fn events(&self) -> Vec<Event> {
        lock(&self.history).events.iter().cloned().collect()
    }

    /// Only for processes: containers have no reading.
    pub fn usage(&self, port: u16) -> Option<Usage> {
        self.meter.read(self.app(port)?.pid?)
    }

    pub fn folder(&self, port: u16) -> Option<String> {
        self.app(port)?.folder
    }

    fn app(&self, port: u16) -> Option<App> {
        lock(&self.detected)
            .iter()
            .find(|app| app.address.port() == port)
            .cloned()
    }

    fn record(&self, kind: EventKind, app: &App, detail: Option<String>) {
        let mut history = lock(&self.history);
        history.last_id += 1;
        let event = Event {
            id: history.last_id,
            at: now(),
            kind,
            app: app.name.clone(),
            port: app.address.port(),
            detail,
        };
        history.events.push_front(event);
        history.events.truncate(EVENTS_KEPT);
    }

    pub async fn close_all(&self) {
        let ports: Vec<u16> = lock(&self.published).keys().copied().collect();
        for port in ports {
            self.unpublish(port).await;
        }
    }
}

fn view(app: App, running: bool) -> AppView {
    AppView {
        port: app.address.port(),
        app,
        running,
        visibility: Visibility::Private,
        url: None,
        published_at: None,
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn does_not_publish_a_port_without_an_app() {
        let engine = Engine::default();
        assert_eq!(
            engine.publish(9).await,
            Err("No app answers on port 9".into())
        );
        assert!(engine.events().is_empty());
    }

    #[test]
    fn keeps_the_newest_events_first() {
        let engine = Engine::default();
        let app = App {
            name: "shop".into(),
            runs_on: "node".into(),
            source: detect::Source::Process,
            pid: None,
            folder: None,
            address: ([127, 0, 0, 1], 3000).into(),
        };
        for _ in 0..EVENTS_KEPT + 5 {
            engine.record(EventKind::Closed, &app, None);
        }
        let events = engine.events();
        assert_eq!(events.len(), EVENTS_KEPT);
        assert_eq!(events[0].id, EVENTS_KEPT as u64 + 5);
    }
}
