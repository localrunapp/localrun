use std::collections::BTreeMap;
use std::hash::{BuildHasher, RandomState};
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::cloudflare::{Cloudflare, API};
use crate::files::{data_file, write_private};
use crate::way::{Provider, Way};
use crate::{lock, now};

/// Where Cloudflare sends what it receives for a tunnel.
const TARGET: &str = "cfargotunnel.com";

/// A Cloudflare account, without its token.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AccountView {
    pub id: String,
    pub name: String,
    pub domains: Vec<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Settings {
    /// Tells the tunnels of this machine from those of others.
    machine: String,
    accounts: Vec<Account>,
    /// The fixed address of each port.
    addresses: BTreeMap<u16, Address>,
    /// How each port goes out, when it is not with Cloudflare and HTTP.
    #[serde(default)]
    ways: BTreeMap<u16, Way>,
    #[serde(default)]
    tokens: BTreeMap<Provider, String>,
    /// Disguises the visitors in the statistics.
    #[serde(default)]
    salt: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Account {
    id: String,
    name: String,
    token: String,
    domains: Vec<Domain>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Domain {
    name: String,
    zone: String,
    account: String,
    name_server: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Address {
    host: String,
    domain: String,
    /// Missing until it is published for the first time.
    tunnel: Option<String>,
}

/// What it takes to open the tunnel of a fixed address.
pub(crate) struct Route {
    pub host: String,
    pub token: String,
    /// The server that knows the name first.
    pub name_server: Option<String>,
}

/// The Cloudflare accounts of the user, and the address that each port has in them.
pub(crate) struct Accounts {
    api: String,
    path: Option<PathBuf>,
    settings: Mutex<Settings>,
}

impl Default for Accounts {
    /// Remembers nothing.
    fn default() -> Self {
        Self::at(API, None)
    }
}

impl Accounts {
    pub fn load() -> Self {
        let accounts = Self::at(API, data_file("accounts.json"));
        // Keeps what it just made up
        let _ = accounts.change(|_| {});
        accounts
    }

    /// Does not change what the app saved.
    pub fn temporary() -> Self {
        let mut accounts = Self::at(API, data_file("accounts.json"));
        accounts.path = None;
        {
            let mut settings = lock(&accounts.settings);
            settings.addresses.clear();
            settings.ways.clear();
        }
        accounts
    }

    fn at(api: &str, path: Option<PathBuf>) -> Self {
        let mut settings: Settings = path
            .as_deref()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|text| serde_json::from_slice(&text).ok())
            .unwrap_or_default();
        let random = || RandomState::new().hash_one(now());
        if settings.machine.is_empty() {
            settings.machine = format!("{:08x}", random() as u32);
        }
        if settings.salt.is_empty() {
            settings.salt = format!("{:016x}{:016x}", random(), random());
        }
        Self {
            api: api.into(),
            path,
            settings: Mutex::new(settings),
        }
    }

    pub fn salt(&self) -> String {
        lock(&self.settings).salt.clone()
    }

    pub fn way(&self, port: u16) -> Way {
        let ways = &lock(&self.settings).ways;
        ways.get(&port).cloned().unwrap_or_default()
    }

    pub fn set_way(&self, port: u16, way: Way) -> Result<(), String> {
        self.change(|settings| {
            if way == Way::default() {
                settings.ways.remove(&port);
            } else {
                settings.ways.insert(port, way);
            }
        })
    }

    /// The token of a provider that has only one account.
    pub fn token(&self, provider: Provider) -> Option<String> {
        lock(&self.settings).tokens.get(&provider).cloned()
    }

    pub fn set_token(&self, provider: Provider, token: Option<String>) -> Result<(), String> {
        self.change(|settings| {
            match token {
                Some(token) => settings.tokens.insert(provider, token),
                None => settings.tokens.remove(&provider),
            };
        })
    }

    pub fn list(&self) -> Vec<AccountView> {
        lock(&self.settings).accounts.iter().map(view).collect()
    }

    /// The fixed address of a port.
    pub fn host(&self, port: u16) -> Option<String> {
        let settings = lock(&self.settings);
        match settings.ways.get(&port) {
            Some(way) => way.address.clone(),
            None => Some(settings.addresses.get(&port)?.host.clone()),
        }
    }

    /// Adds the account of a token, or renews it when it is already here.
    pub async fn add(&self, token: &str) -> Result<AccountView, String> {
        let token = token.trim();
        if token.is_empty() || !token.is_ascii() || token.contains(char::is_whitespace) {
            return Err("That is not a Cloudflare token".into());
        }
        let cloudflare = Cloudflare::new(&self.api, token);
        let zones = cloudflare.zones().await.map_err(|failure| {
            if failure.is_forbidden() {
                "Cloudflare does not accept that token".to_string()
            } else {
                failure.into()
            }
        })?;
        let first = zones
            .first()
            .ok_or("That token has no domains. It needs the permission Zone: Read")?;
        let (id, name) = (first.account.id.clone(), first.account.name.clone());
        for zone in &zones {
            if let Err(failure) = cloudflare.check_tunnels(&zone.account.id).await {
                return Err(if failure.is_forbidden() {
                    "That token needs the permission Cloudflare Tunnel: Edit".into()
                } else {
                    failure.into()
                });
            }
        }
        if let Err(failure) = cloudflare.records(&first.id, &first.name).await {
            return Err(if failure.is_forbidden() {
                "That token needs the permission DNS: Edit".into()
            } else {
                failure.into()
            });
        }
        let domains = zones
            .into_iter()
            .map(|zone| Domain {
                name: zone.name,
                zone: zone.id,
                account: zone.account.id,
                name_server: zone.name_servers.into_iter().next(),
            })
            .collect();
        let account = Account {
            id,
            name,
            token: token.into(),
            domains,
        };
        let shown = view(&account);
        self.change(|settings| {
            settings.accounts.retain(|other| other.id != account.id);
            settings.accounts.push(account);
        })?;
        Ok(shown)
    }

    /// Forgets an account, and deletes from it what LocalRun created. Answers the addresses that it could not delete.
    pub async fn remove(&self, id: &str) -> Result<Vec<String>, String> {
        let addresses: Vec<(u16, Address)> = {
            let settings = lock(&self.settings);
            let Some(account) = settings.accounts.iter().find(|account| account.id == id) else {
                return Ok(Vec::new());
            };
            let mine = |address: &Address| {
                account
                    .domains
                    .iter()
                    .any(|domain| domain.name == address.domain)
            };
            let addresses = settings.addresses.iter();
            addresses
                .filter(|(_, address)| mine(address))
                .map(|(port, address)| (*port, address.clone()))
                .collect()
        };
        let mut left = Vec::new();
        for (port, address) in addresses {
            if self.clean(&address).await.is_err() {
                left.push(address.host);
            }
            self.change(|settings| {
                settings.addresses.remove(&port);
            })?;
        }
        self.change(|settings| settings.accounts.retain(|account| account.id != id))?;
        Ok(left)
    }

    /// Gives a port a fixed address: `name` inside `domain`, or the domain itself when it is empty.
    pub async fn assign(&self, port: u16, name: &str, domain: &str) -> Result<String, String> {
        let host = host(name, domain)?;
        if self.host(port).as_deref() == Some(&host) {
            return Ok(host);
        }
        let (zone, cloudflare) = self.access(domain)?;
        if let Some(other) = self.port_of(&host) {
            return Err(format!("{host} is already the address of port {other}"));
        }
        if !cloudflare.records(&zone.zone, &host).await?.is_empty() {
            return Err(taken(&host));
        }
        self.release(port).await?;
        let address = Address {
            host: host.clone(),
            domain: domain.into(),
            tunnel: None,
        };
        self.change(|settings| {
            settings.addresses.insert(port, address);
        })?;
        Ok(host)
    }

    /// The port goes back to random addresses, and its record and tunnel are deleted.
    pub async fn release(&self, port: u16) -> Result<(), String> {
        let address = lock(&self.settings).addresses.get(&port).cloned();
        let Some(address) = address else {
            return Ok(());
        };
        self.clean(&address).await?;
        self.change(|settings| {
            settings.addresses.remove(&port);
        })
    }

    /// Leaves the fixed address of a port, if it has one, pointing to a local service.
    pub async fn route(&self, port: u16, service: &str) -> Result<Option<Route>, String> {
        let address = lock(&self.settings).addresses.get(&port).cloned();
        let Some(Address {
            host,
            domain,
            tunnel,
        }) = address
        else {
            return Ok(None);
        };
        let (zone, cloudflare) = self.access(&domain)?;
        let records = cloudflare.records(&zone.zone, &host).await?;
        let mine = tunnel.as_deref().map(target);
        if records
            .iter()
            .any(|record| Some(&record.content) != mine.as_ref())
        {
            return Err(taken(&host));
        }

        let mut token = None;
        let mut known = tunnel;
        if let Some(id) = &known {
            match cloudflare.tunnel_token(&zone.account, id).await {
                Ok(found) => token = Some(found),
                // Someone deleted it in Cloudflare
                Err(failure) if failure.is_missing() => known = None,
                Err(failure) => return Err(failure.into()),
            }
        }
        let (id, token) = match (known, token) {
            (Some(id), Some(token)) => (id, token),
            _ => {
                for record in &records {
                    cloudflare.delete_record(&zone.zone, &record.id).await?;
                }
                let machine = lock(&self.settings).machine.clone();
                // The time makes it unique among the deleted ones
                let name = format!("localrun-{machine}-{host}-{}", now() / 1000);
                let id = cloudflare.create_tunnel(&zone.account, &name).await?;
                self.change(|settings| {
                    if let Some(address) = settings.addresses.get_mut(&port) {
                        address.tunnel = Some(id.clone());
                    }
                })?;
                let token = cloudflare.tunnel_token(&zone.account, &id).await?;
                (id, token)
            }
        };
        cloudflare.route(&zone.account, &id, &host, service).await?;
        let target = target(&id);
        if !records.iter().any(|record| record.content == target) {
            cloudflare.create_record(&zone.zone, &host, &target).await?;
        }
        Ok(Some(Route {
            host,
            token,
            name_server: zone.name_server,
        }))
    }

    /// Deletes the record and the tunnel of an address. It never touches a record that points to another place.
    async fn clean(&self, address: &Address) -> Result<(), String> {
        let Some(tunnel) = &address.tunnel else {
            return Ok(());
        };
        let (zone, cloudflare) = self.access(&address.domain)?;
        let target = target(tunnel);
        for record in cloudflare.records(&zone.zone, &address.host).await? {
            if record.content == target {
                cloudflare.delete_record(&zone.zone, &record.id).await?;
            }
        }
        match cloudflare.delete_tunnel(&zone.account, tunnel).await {
            Err(failure) if !failure.is_missing() => Err(failure.into()),
            _ => Ok(()),
        }
    }

    fn access(&self, domain: &str) -> Result<(Domain, Cloudflare), String> {
        let settings = lock(&self.settings);
        for account in &settings.accounts {
            if let Some(found) = account.domains.iter().find(|found| found.name == domain) {
                return Ok((found.clone(), Cloudflare::new(&self.api, &account.token)));
            }
        }
        Err(format!("No connected account has the domain {domain}"))
    }

    fn port_of(&self, host: &str) -> Option<u16> {
        let settings = lock(&self.settings);
        let mut addresses = settings.addresses.iter();
        addresses
            .find(|(_, address)| address.host == host)
            .map(|(port, _)| *port)
    }

    fn change(&self, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
        let mut settings = lock(&self.settings);
        let mut changed = settings.clone();
        change(&mut changed);
        if let Some(path) = &self.path {
            let text = serde_json::to_vec_pretty(&changed).map_err(|error| error.to_string())?;
            write_private(path, &text)
                .map_err(|error| format!("The accounts could not be saved: {error}"))?;
        }
        *settings = changed;
        Ok(())
    }
}

fn view(account: &Account) -> AccountView {
    AccountView {
        id: account.id.clone(),
        name: account.name.clone(),
        domains: account
            .domains
            .iter()
            .map(|domain| domain.name.clone())
            .collect(),
    }
}

fn target(tunnel: &str) -> String {
    format!("{tunnel}.{TARGET}")
}

fn taken(host: &str) -> String {
    format!("{host} is already in use in Cloudflare. Choose another name, or delete its DNS record")
}

fn host(name: &str, domain: &str) -> Result<String, String> {
    let name = name.trim().to_lowercase();
    if name.is_empty() {
        return Ok(domain.into());
    }
    let valid = name.split('.').all(|label| {
        (1..=63).contains(&label.len())
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
    });
    let host = format!("{name}.{domain}");
    if !valid || host.len() > 253 {
        return Err("Use only letters, numbers and hyphens in the name".into());
    }
    Ok(host)
}

#[cfg(test)]
mod tests;
