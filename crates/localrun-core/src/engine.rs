use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tokio::sync::Mutex as AsyncMutex;

use crate::accounts::{AccountView, Accounts};
use crate::detect::{self, App, Detector};
use crate::proxy::Proxy;
use crate::traffic::{Counter, Traffic};
use crate::tunnel::Tunnel;
use crate::usage::{Meter, Usage};
use crate::{lock, now};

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
    /// The address of its own that it has in an account.
    pub host: Option<String>,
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

/// Who asked for something.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Who {
    User,
    /// An AI agent, through MCP.
    Agent,
}

#[derive(Clone, Debug, Serialize)]
pub struct Event {
    pub id: u64,
    /// Milliseconds since 1970.
    pub at: u64,
    pub kind: EventKind,
    pub who: Who,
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
    /// Lives as long as the tunnel.
    _proxy: Option<Proxy>,
    since: u64,
}

#[derive(Default)]
pub struct Engine {
    detector: AsyncMutex<Detector>,
    detected: Mutex<Vec<App>>,
    published: Mutex<BTreeMap<u16, Published>>,
    history: Mutex<History>,
    /// By port, since LocalRun started.
    counters: Mutex<BTreeMap<u16, Arc<Counter>>>,
    accounts: Accounts,
    meter: Meter,
}

impl Engine {
    /// With the accounts that the user connected before.
    pub fn load() -> Self {
        Self {
            accounts: Accounts::load(),
            ..Self::default()
        }
    }

    /// The apps running now, and the published ones even if they stopped.
    pub async fn apps(&self) -> Vec<AppView> {
        let detected = self.detector.lock().await.scan().await;
        *lock(&self.detected) = detected.clone();

        let mut published = lock(&self.published);
        published.retain(|_, entry| {
            let Some(tunnel) = entry.tunnel.as_ref().filter(|tunnel| !tunnel.is_alive()) else {
                return true;
            };
            self.record(
                EventKind::Lost,
                Who::User,
                &entry.app,
                Some(tunnel.url.clone()),
            );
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
        let mut views: Vec<AppView> = views.into_values().collect();
        for row in &mut views {
            row.host = self.accounts.host(row.port);
        }
        views
    }

    /// Publishes the app that answers on a port and returns its address.
    pub async fn publish(&self, port: u16, who: Who) -> Result<String, String> {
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
                _proxy: None,
                since: now(),
            };
            published.insert(port, entry);
        }
        match self.open(&app).await {
            Ok((tunnel, proxy)) => {
                let url = tunnel.url.clone();
                // Someone may have closed it while it opened
                match lock(&self.published).get_mut(&port) {
                    Some(entry) => {
                        entry.tunnel = Some(tunnel);
                        entry._proxy = Some(proxy);
                        entry.since = now();
                    }
                    None => return Err("Cancelled".into()),
                }
                self.record(EventKind::Published, who, &app, Some(url.clone()));
                Ok(url)
            }
            Err(error) => {
                lock(&self.published).remove(&port);
                self.record(EventKind::Failed, who, &app, Some(error.clone()));
                Err(error)
            }
        }
    }

    async fn open(&self, app: &App) -> Result<(Tunnel, Proxy), String> {
        let port = app.address.port();
        let counter = lock(&self.counters).entry(port).or_default().clone();
        let proxy = Proxy::start(app.address, counter)
            .await
            .map_err(|error| error.to_string())?;
        let service = format!("http://{}", proxy.address);
        let tunnel = match self.accounts.route(port, &service).await? {
            Some(route) => Tunnel::open_route(route).await?,
            None => Tunnel::open(proxy.address).await?,
        };
        Ok((tunnel, proxy))
    }

    pub async fn unpublish(&self, port: u16, who: Who) {
        let Some(entry) = lock(&self.published).remove(&port) else {
            return;
        };
        if let Some(tunnel) = entry.tunnel {
            tunnel.close().await;
            self.record(EventKind::Closed, who, &entry.app, None);
        }
    }

    /// What happened to the tunnels since LocalRun started, newest first.
    pub fn events(&self) -> Vec<Event> {
        lock(&self.history).events.iter().cloned().collect()
    }

    /// What came through the tunnels of a port since LocalRun started.
    pub fn traffic(&self, port: u16) -> Traffic {
        let counter = lock(&self.counters).get(&port).cloned();
        counter.map(|counter| counter.traffic()).unwrap_or_default()
    }

    pub fn accounts(&self) -> Vec<AccountView> {
        self.accounts.list()
    }

    /// Connects a Cloudflare account with one of its tokens.
    pub async fn add_account(&self, token: &str) -> Result<AccountView, String> {
        self.accounts.add(token).await
    }

    /// Answers the addresses that could not be deleted from the account.
    pub async fn remove_account(&self, id: &str) -> Result<Vec<String>, String> {
        let domains: Vec<String> = self
            .accounts()
            .into_iter()
            .filter(|account| account.id == id)
            .flat_map(|account| account.domains)
            .collect();
        let ports: Vec<u16> = lock(&self.published).keys().copied().collect();
        let in_use = ports
            .into_iter()
            .filter_map(|port| self.accounts.host(port))
            .find(|host| {
                domains
                    .iter()
                    .any(|domain| host == domain || host.ends_with(&format!(".{domain}")))
            });
        if let Some(host) = in_use {
            return Err(format!("{host} is public. Close its tunnel first"));
        }
        self.accounts.remove(id).await
    }

    /// Gives an app an address in one of the domains of the user.
    pub async fn assign(&self, port: u16, name: &str, domain: &str) -> Result<String, String> {
        self.check_closed(port)?;
        self.accounts.assign(port, name, domain).await
    }

    /// The app goes back to random addresses.
    pub async fn release(&self, port: u16) -> Result<(), String> {
        self.check_closed(port)?;
        self.accounts.release(port).await
    }

    fn check_closed(&self, port: u16) -> Result<(), String> {
        if lock(&self.published).contains_key(&port) {
            return Err("Close the tunnel before changing the address".into());
        }
        Ok(())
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

    fn record(&self, kind: EventKind, who: Who, app: &App, detail: Option<String>) {
        let mut history = lock(&self.history);
        history.last_id += 1;
        let event = Event {
            id: history.last_id,
            at: now(),
            kind,
            who,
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
            self.unpublish(port, Who::User).await;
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
        host: None,
        published_at: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn does_not_publish_a_port_without_an_app() {
        let engine = Engine::default();
        assert_eq!(
            engine.publish(9, Who::User).await,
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
            engine.record(EventKind::Closed, Who::User, &app, None);
        }
        let events = engine.events();
        assert_eq!(events.len(), EVENTS_KEPT);
        assert_eq!(events[0].id, EVENTS_KEPT as u64 + 5);
    }
}
