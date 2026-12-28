use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tokio::sync::Mutex as AsyncMutex;

use crate::accounts::{AccountView, Accounts};
use crate::detect::{self, App, Detector};
use crate::health::{self, Change, Checkup, Health, Probe};
use crate::proxy::Proxy;
use crate::relay::Relay;
use crate::store::{Period, Store, Summary};
use crate::traffic::{Counter, Traffic};
use crate::tunnel::Tunnel;
use crate::usage::{Meter, Usage};
use crate::way::{self, Missing, Offer, Plan, Protocol, Provider, Tools, Way};
use crate::{lock, ngrok, now, programs};

const EVENTS_KEPT: usize = 200;
const NO_NGROK: &str = "Connect your ngrok account first";
const NOTHING_READY: &str = "No provider is ready for that protocol. Connect one in LocalRun";
const UNAVAILABLE: &str = "That provider does not offer that protocol";
const SAVE_EVERY: Duration = Duration::from_secs(30);
const TIDY_EVERY: u32 = 120;
const LOOK_EVERY: Duration = Duration::from_secs(1);
/// Milliseconds between two looks that only happen when the machine was asleep.
const ASLEEP: u64 = 10_000;
/// Milliseconds that a tunnel may fail before it is opened again. It doubles each time.
const FAILING_LIMIT: u64 = 30_000;
const LIMIT_DOUBLES: u32 = 6;
/// Providers do not count their limit exactly from when the address arrives.
const LIMIT_MARGIN: u64 = 2 * 60 * 1000;
const OFFLINE_WAIT: Duration = Duration::from_secs(3);
const REOPEN_WAIT: Duration = Duration::from_secs(5);
const REOPEN_LONGEST_WAIT: Duration = Duration::from_secs(5 * 60);
const REOPEN_TRIES: u32 = 10;
/// How long the free tunnels of Pinggy last.
const HOUR: u64 = 60 * 60 * 1000;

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
    /// It opens again after it was lost.
    pub reopening: bool,
    /// The address of its own that it has in an account.
    pub host: Option<String>,
    pub provider: Provider,
    pub protocol: Protocol,
    /// Milliseconds since 1970.
    pub published_at: Option<u64>,
    /// When the provider closes it, if its plan has a limit.
    pub closes_at: Option<u64>,
    /// Missing until the first check ends.
    pub health: Option<Health>,
    pub checked_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Published,
    Closed,
    Failed,
    /// Closed without anyone asking.
    Lost,
    /// Open, but visits do not reach the app.
    Down,
    /// Visits reach the app again.
    Up,
    /// Open again after it was lost, and maybe with another address.
    Reopened,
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
    _between: Option<Between>,
    way: Way,
    /// The scan finds it. The others are not known to have stopped.
    listed: bool,
    since: u64,
    /// How long the plan of the provider lets it be open.
    limit: Option<u64>,
    probe: Arc<Probe>,
    checkup: Checkup,
    reopening: bool,
    /// When visits stopped coming back.
    failing_since: Option<u64>,
    /// Times that it was opened again without working.
    reopened: u32,
}

impl Published {
    fn is_over(&self, now: u64) -> bool {
        self.limit
            .is_some_and(|limit| now + LIMIT_MARGIN >= self.since + limit)
    }

    /// Whether the provider had time to connect again and did not.
    fn is_stuck(&self, now: u64) -> bool {
        let limit = FAILING_LIMIT << self.reopened.min(LIMIT_DOUBLES);
        self.failing_since.is_some_and(|since| now >= since + limit)
    }
}

/// What counts the traffic.
enum Between {
    Http(#[allow(dead_code)] Proxy),
    Other(#[allow(dead_code)] Relay),
}

/// The providers that need a token, and whether LocalRun has it.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Providers {
    pub ngrok: bool,
    pub pinggy: bool,
    /// Whether the program of Pinggy is installed, which only UDP needs.
    pub pinggy_program: bool,
}

#[derive(Default)]
pub struct Engine {
    detector: AsyncMutex<Detector>,
    detected: Mutex<Vec<App>>,
    published: Mutex<BTreeMap<u16, Published>>,
    history: Mutex<History>,
    counters: Mutex<BTreeMap<(String, u16), Arc<Counter>>>,
    store: Store,
    accounts: Accounts,
    meter: Meter,
}

impl Engine {
    /// With the accounts that the user connected before.
    pub fn load() -> Self {
        Self {
            accounts: Accounts::load(),
            store: Store::load(),
            ..Self::default()
        }
    }

    /// For one tunnel. It uses the accounts, but not the fixed addresses, which belong to the app.
    pub fn temporary() -> Self {
        Self {
            accounts: Accounts::temporary(),
            store: Store::load(),
            ..Self::default()
        }
    }

    /// The apps running now, and the published ones even if they stopped.
    pub async fn apps(&self) -> Vec<AppView> {
        let detected = self.detector.lock().await.scan().await;
        *lock(&self.detected) = detected.clone();

        let published = lock(&self.published);
        let mut views: BTreeMap<u16, AppView> = detected
            .into_iter()
            .map(|app| (app.address.port(), view(app, true)))
            .collect();
        for (port, entry) in published.iter() {
            let row = views
                .entry(*port)
                .or_insert_with(|| view(entry.app.clone(), !entry.listed));
            row.url = entry.tunnel.as_ref().map(|tunnel| tunnel.url.clone());
            row.published_at = entry.tunnel.as_ref().map(|_| entry.since);
            row.reopening = entry.reopening;
            row.closes_at = row
                .published_at
                .and_then(|since| Some(since + entry.limit?));
            row.health = entry.checkup.health;
            row.checked_at = entry.checkup.checked_at;
            row.visibility = match entry.tunnel {
                Some(_) => Visibility::Internet,
                None => Visibility::Opening,
            };
        }
        let mut views: Vec<AppView> = views.into_values().collect();
        for row in &mut views {
            row.host = self.accounts.host(row.port);
            let way = match published.get(&row.port) {
                Some(entry) => entry.way.clone(),
                None => self.accounts.way(row.port),
            };
            row.provider = way.provider;
            row.protocol = way.protocol;
        }
        views
    }

    /// Publishes the app that answers on a port and returns its address.
    pub async fn publish(&self, port: u16, who: Who) -> Result<String, String> {
        self.publish_by(port, self.accounts.way(port), who).await
    }

    /// Publishes without remembering the way.
    pub async fn publish_by(&self, port: u16, way: Way, who: Who) -> Result<String, String> {
        self.check(&way)?;
        let plan = way::plan(way.provider, way.protocol, self.tools());
        let probe = Arc::new(Probe::new());
        let detected = self.app(port).filter(|_| way.protocol != Protocol::Udp);
        let listed = detected.is_some();
        let app = match detected {
            Some(app) => app,
            None => detect::at_port(port, way.protocol)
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
                _between: None,
                way: way.clone(),
                listed,
                since: now(),
                limit: (plan == Plan::Hour).then_some(HOUR),
                probe: probe.clone(),
                checkup: Checkup::new(),
                reopening: false,
                failing_since: None,
                reopened: 0,
            };
            published.insert(port, entry);
        }
        match self.open(&app, &way, probe).await {
            Ok((tunnel, between)) => {
                let url = tunnel.url.clone();
                // Someone may have closed it while it opened
                match lock(&self.published).get_mut(&port) {
                    Some(entry) => {
                        entry.tunnel = Some(tunnel);
                        entry._between = Some(between);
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

    async fn open(
        &self,
        app: &App,
        way: &Way,
        probe: Arc<Probe>,
    ) -> Result<(Tunnel, Between), String> {
        let port = app.address.port();
        let counter = lock(&self.counters)
            .entry((app.name.clone(), port))
            .or_insert_with(|| Arc::new(Counter::new(&self.accounts.salt())))
            .clone();
        let between = match way.protocol {
            Protocol::Http => Proxy::start(app.address, counter, probe)
                .await
                .map(Between::Http),
            Protocol::Udp => Relay::udp(app.address, counter, probe)
                .await
                .map(Between::Other),
            _ => Relay::tcp(app.address, counter, probe)
                .await
                .map(Between::Other),
        };
        let between = between.map_err(|error| error.to_string())?;
        let service = match &between {
            Between::Http(proxy) => proxy.address,
            Between::Other(relay) => relay.address,
        };
        let token = self.accounts.token(way.provider);
        let address = way.address.as_deref();
        let tunnel = match way.provider {
            Provider::Cloudflare => {
                match self
                    .accounts
                    .route(port, &format!("http://{service}"))
                    .await?
                {
                    Some(route) => Tunnel::route(route).await?,
                    None => Tunnel::quick(service).await?,
                }
            }
            Provider::Ngrok => {
                let token = token.ok_or(NO_NGROK)?;
                Tunnel::ngrok(&token, way.protocol, address, service).await?
            }
            Provider::Pinggy => Tunnel::pinggy(way.protocol, token.as_deref(), service).await?,
        };
        Ok((tunnel, between))
    }

    /// What each provider asks for each protocol on this machine.
    pub fn offers(&self) -> Vec<Offer> {
        way::offers(self.tools())
    }

    pub fn providers(&self) -> Providers {
        let tools = self.tools();
        Providers {
            ngrok: tools.ngrok_account,
            pinggy: tools.pinggy_account,
            pinggy_program: tools.pinggy,
        }
    }

    /// The way to publish a port. Without a choice it is the one that the user saved, and without a provider the first that is
    /// ready.
    pub fn way(
        &self,
        port: u16,
        protocol: Option<Protocol>,
        provider: Option<Provider>,
    ) -> Result<Way, String> {
        let saved = self.accounts.way(port);
        let protocol = protocol.unwrap_or(saved.protocol);
        if protocol == saved.protocol && provider.is_none_or(|provider| provider == saved.provider)
        {
            return Ok(saved);
        }
        let ready = |offer: &Offer| {
            offer.protocol == protocol && offer.plan != Plan::Unavailable && offer.missing.is_none()
        };
        let provider = match provider {
            Some(provider) => provider,
            None => {
                let offers = self.offers();
                offers
                    .iter()
                    .find(|offer| ready(offer))
                    .ok_or(NOTHING_READY)?
                    .provider
            }
        };
        let way = Way {
            provider,
            protocol,
            address: None,
        };
        self.check(&way)?;
        Ok(way)
    }

    /// The name of what answers on a port.
    pub async fn name(&self, port: u16, protocol: Protocol) -> Option<String> {
        if protocol != Protocol::Udp {
            if let Some(app) = self.app(port) {
                return Some(app.name);
            }
        }
        Some(detect::at_port(port, protocol).await?.name)
    }

    /// Connects ngrok or Pinggy.
    pub async fn connect(&self, provider: Provider, token: &str) -> Result<(), String> {
        let token = token.trim();
        let valid = |letter: char| letter.is_ascii_alphanumeric() || "_-".contains(letter);
        if token.is_empty() || !token.chars().all(valid) {
            return Err("That is not a valid token".into());
        }
        if provider == Provider::Ngrok {
            ngrok::check(token).await?;
        }
        self.accounts.set_token(provider, Some(token.into()))
    }

    /// Forgets the token. The tunnels that are open stay open.
    pub fn disconnect(&self, provider: Provider) -> Result<(), String> {
        self.accounts.set_token(provider, None)
    }

    /// Changes how an app goes out.
    pub async fn set_way(&self, port: u16, way: Way) -> Result<(), String> {
        self.check_closed(port)?;
        let address = way.address.as_deref().map(|address| {
            let address = address.trim();
            let (_, host) = address.split_once("://").unwrap_or(("", address));
            host.trim_end_matches('/').to_lowercase()
        });
        let address =
            address.filter(|address| !address.is_empty() && way.provider == Provider::Ngrok);
        let allowed = |letter: char| letter.is_ascii_alphanumeric() || ".-:".contains(letter);
        if address
            .as_deref()
            .is_some_and(|address| !address.chars().all(allowed))
        {
            return Err("That is not an address of ngrok".into());
        }
        let way = Way { address, ..way };
        if plan_of(&way) == Plan::Unavailable {
            return Err(UNAVAILABLE.into());
        }
        if way.provider != Provider::Cloudflare {
            // Its record would point to a tunnel that nobody opens
            self.accounts.release(port).await?;
        }
        self.accounts.set_way(port, way)
    }

    fn check(&self, way: &Way) -> Result<(), String> {
        let offers = self.offers();
        let offer = offers
            .iter()
            .find(|offer| offer.provider == way.provider && offer.protocol == way.protocol)
            .filter(|offer| offer.plan != Plan::Unavailable)
            .ok_or(UNAVAILABLE)?;
        // The providers explain better which program is missing
        if offer.missing == Some(Missing::Account) {
            return Err(NO_NGROK.into());
        }
        Ok(())
    }

    fn tools(&self) -> Tools {
        let installed = |name| programs::find(name).is_some();
        Tools {
            cloudflared: installed("cloudflared"),
            ssh: installed("ssh"),
            pinggy: installed("pinggy"),
            ngrok_account: self.accounts.token(Provider::Ngrok).is_some(),
            pinggy_account: self.accounts.token(Provider::Pinggy).is_some(),
        }
    }

    /// Also while one opens again.
    pub fn has_tunnels(&self) -> bool {
        !lock(&self.published).is_empty()
    }

    pub fn is_open(&self, port: u16) -> bool {
        let published = lock(&self.published);
        let tunnel = published.get(&port).and_then(|entry| entry.tunnel.as_ref());
        tunnel.is_some_and(Tunnel::is_alive)
    }

    pub async fn unpublish(&self, port: u16, who: Who) {
        let Some(entry) = lock(&self.published).remove(&port) else {
            return;
        };
        if let Some(tunnel) = entry.tunnel {
            tunnel.close().await;
        } else if !entry.reopening {
            return;
        }
        self.record(EventKind::Closed, who, &entry.app, None);
    }

    /// What happened to the tunnels since LocalRun started, newest first.
    pub fn events(&self) -> Vec<Event> {
        lock(&self.history).events.iter().cloned().collect()
    }

    /// What came through the tunnels of the app that uses a port.
    pub fn traffic(&self, port: u16, period: Period) -> Traffic {
        let published = lock(&self.published)
            .get(&port)
            .map(|entry| entry.app.name.clone());
        let detected = || Some(self.app(port)?.name);
        let last = || self.store.last_app(port);
        let Some(name) = published.or_else(detected).or_else(last) else {
            return Traffic::default();
        };
        self.save();
        let traffic = self.store.read(period, Some((&name, port)), minute());
        let counter = lock(&self.counters).get(&(name, port)).cloned();
        Traffic {
            recent: counter.map(|counter| counter.recent()).unwrap_or_default(),
            ..traffic.unwrap_or_default()
        }
    }

    /// What came through every tunnel.
    pub fn summary(&self, period: Period) -> Summary {
        self.save();
        self.store.summary(period, minute()).unwrap_or_default()
    }

    /// Saves the traffic from time to time. It never ends.
    pub async fn keep_history(&self) {
        loop {
            let _ = self.store.tidy(minute());
            for _ in 0..TIDY_EVERY {
                tokio::time::sleep(SAVE_EVERY).await;
                self.save();
            }
        }
    }

    /// Visits the public addresses from time to time to know whether they work, and opens again the tunnels that were lost. It
    /// never ends.
    pub async fn keep_open(self: Arc<Self>) {
        let mut last = now();
        loop {
            if now().saturating_sub(last) > ASLEEP {
                let mut published = lock(&self.published);
                published
                    .values_mut()
                    .for_each(|entry| entry.checkup.wake());
            }
            last = now();
            for (port, probe, tunnel) in self.lost() {
                let engine = self.clone();
                tokio::spawn(async move { engine.reopen(port, probe, tunnel).await });
            }
            for (port, probe, visits) in self.due() {
                let engine = self.clone();
                tokio::spawn(async move { engine.look(port, probe, visits).await });
            }
            tokio::time::sleep(LOOK_EVERY).await;
        }
    }

    /// Takes out the tunnels to open again, and forgets the ones that reached the limit of their plan.
    fn lost(&self) -> Vec<(u16, Arc<Probe>, Tunnel)> {
        let now = now();
        let mut lost = Vec::new();
        lock(&self.published).retain(|port, entry| {
            let Some(tunnel) = &entry.tunnel else {
                return true;
            };
            if tunnel.is_alive() {
                // Another address would break the links that were shared, unless this one cannot come back
                let same = self.accounts.host(*port).is_some();
                let replaceable = same || entry.way.provider == Provider::Pinggy;
                if !replaceable || entry.is_over(now) || !entry.is_stuck(now) {
                    return true;
                }
            } else {
                let url = tunnel.url.clone();
                self.record(EventKind::Lost, Who::User, &entry.app, Some(url));
                if entry.is_over(now) {
                    return false;
                }
            }
            if let Some(tunnel) = entry.tunnel.take() {
                lost.push((*port, entry.probe.clone(), tunnel));
            }
            entry.reopening = true;
            entry.reopened += 1;
            entry.failing_since = None;
            entry.checkup = Checkup::new();
            true
        });
        lost
    }

    async fn reopen(&self, port: u16, probe: Arc<Probe>, tunnel: Tunnel) {
        tunnel.close().await;
        let mut failures = 0;
        loop {
            // Someone may have closed it, and even opened it again
            let wanted = lock(&self.published)
                .get(&port)
                .filter(|entry| Arc::ptr_eq(&entry.probe, &probe))
                .map(|entry| (entry.app.clone(), entry.way.clone()));
            let Some((app, way)) = wanted else { return };
            if !health::online().await {
                tokio::time::sleep(OFFLINE_WAIT).await;
                continue;
            }
            let opened = self.open(&app, &way, probe.clone()).await;
            let error = {
                let mut published = lock(&self.published);
                let entry = published
                    .get_mut(&port)
                    .filter(|entry| Arc::ptr_eq(&entry.probe, &probe));
                let Some(entry) = entry else { return };
                match opened {
                    Ok((tunnel, between)) => {
                        let url = tunnel.url.clone();
                        entry.tunnel = Some(tunnel);
                        entry._between = Some(between);
                        entry.since = now();
                        entry.reopening = false;
                        self.record(EventKind::Reopened, Who::User, &app, Some(url));
                        return;
                    }
                    Err(error) => error,
                }
            };
            failures += 1;
            if failures == REOPEN_TRIES {
                lock(&self.published).remove(&port);
                self.record(EventKind::Failed, Who::User, &app, Some(error));
                return;
            }
            let wait = REOPEN_WAIT * 2u32.pow(failures);
            tokio::time::sleep(wait.min(REOPEN_LONGEST_WAIT)).await;
        }
    }

    fn due(&self) -> Vec<(u16, Arc<Probe>, bool)> {
        let mut published = lock(&self.published);
        let mut due = Vec::new();
        for (port, entry) in published.iter_mut() {
            if entry.tunnel.is_none() {
                continue;
            }
            if let Some(visits) = entry.checkup.start() {
                due.push((*port, entry.probe.clone(), visits));
            }
        }
        due
    }

    async fn look(&self, port: u16, probe: Arc<Probe>, visits: bool) {
        let (app, url, protocol) = {
            let published = lock(&self.published);
            let Some(entry) = published.get(&port) else {
                return;
            };
            let Some(tunnel) = &entry.tunnel else { return };
            (entry.app.address, tunnel.url.clone(), entry.way.protocol)
        };
        let found = health::check(app, &url, protocol, &probe, visits).await;
        let mut published = lock(&self.published);
        // It may have been closed, and even opened again
        let entry = published
            .get_mut(&port)
            .filter(|entry| Arc::ptr_eq(&entry.probe, &probe));
        let Some(entry) = entry else { return };
        let change = entry.checkup.finish(found, entry.way.provider);
        match entry.checkup.health {
            Some(Health::Name | Health::Tunnel) => {
                entry.failing_since.get_or_insert_with(now);
            }
            Some(Health::Works) => {
                entry.failing_since = None;
                entry.reopened = 0;
            }
            _ => entry.failing_since = None,
        }
        match change {
            Some(Change::Down(reason)) => {
                self.record(EventKind::Down, Who::User, &entry.app, Some(reason.into()));
            }
            Some(Change::Up) => self.record(EventKind::Up, Who::User, &entry.app, Some(url)),
            None => {}
        }
    }

    fn save(&self) {
        let counters = lock(&self.counters).clone();
        for ((app, port), counter) in counters {
            let minutes = counter.take();
            if !minutes.is_empty() {
                let _ = self.store.add(&app, port, &minutes);
            }
        }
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
        self.accounts.set_way(port, Way::default())?;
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
        self.save();
    }
}

fn minute() -> u64 {
    now() / 60_000
}

fn plan_of(way: &Way) -> Plan {
    way::plan(way.provider, way.protocol, Tools::default())
}

fn view(app: App, running: bool) -> AppView {
    AppView {
        port: app.address.port(),
        app,
        running,
        visibility: Visibility::Private,
        url: None,
        reopening: false,
        host: None,
        provider: Provider::default(),
        protocol: Protocol::default(),
        published_at: None,
        closes_at: None,
        health: None,
        checked_at: None,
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

    #[tokio::test]
    async fn checks_the_way_before_publishing() {
        let engine = Engine::default();
        let way = |provider, protocol| Way {
            provider,
            protocol,
            address: None,
        };
        let udp = way(Provider::Cloudflare, Protocol::Udp);
        assert_eq!(
            engine.set_way(9, udp.clone()).await,
            Err(UNAVAILABLE.into())
        );
        assert_eq!(
            engine.publish_by(9, udp, Who::User).await,
            Err(UNAVAILABLE.into())
        );
        let ngrok = way(Provider::Ngrok, Protocol::Tcp);
        assert_eq!(
            engine.publish_by(9, ngrok, Who::User).await,
            Err(NO_NGROK.into())
        );
    }

    #[tokio::test]
    async fn remembers_the_address_of_ngrok() {
        let engine = Engine::default();
        let mut way = Way {
            provider: Provider::Ngrok,
            protocol: Protocol::Http,
            address: Some(" https://Shop.ngrok.app/ ".into()),
        };
        engine.set_way(9, way.clone()).await.unwrap();
        assert_eq!(engine.accounts.host(9).as_deref(), Some("shop.ngrok.app"));
        way.address = Some("not an address".into());
        assert!(engine.set_way(9, way).await.is_err());
        engine.set_way(9, Way::default()).await.unwrap();
        assert_eq!(engine.accounts.host(9), None);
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
