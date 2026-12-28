use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use reqwest::header::{HeaderName, CACHE_CONTROL};
use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{lookup_host, TcpStream, UdpSocket};
use tokio::time::{sleep, timeout};
use url::Url;

use crate::detect;
use crate::random;
use crate::way::{Protocol, Provider};

pub(crate) const HEADER: HeaderName = HeaderName::from_static("x-localrun-check");
const LOCAL_TIMEOUT: Duration = Duration::from_secs(2);
const PUBLIC_TIMEOUT: Duration = Duration::from_secs(10);
const RESEND_EVERY: Duration = Duration::from_secs(2);
/// How long a new connection may take to say that it is a check.
const KEY_TIMEOUT: Duration = Duration::from_secs(1);
/// By number, because it is for when names do not work.
const PUBLIC_SERVER: (Ipv4Addr, u16) = (Ipv4Addr::new(1, 1, 1, 1), 443);
const PUBLIC_DNS: &str = "https://1.1.1.1/dns-query";
const IPV4_RECORD: u16 = 1;

/// Before believing that something fails.
const CONFIRM_AFTER: Duration = Duration::from_secs(5);
/// What the providers may need to connect again after the machine was asleep.
const WAKING: Duration = Duration::from_secs(30);
const LOCAL_EVERY: Duration = Duration::from_secs(10);
const FAILING_EVERY: Duration = Duration::from_secs(15);
const WORKING_EVERY: Duration = Duration::from_secs(60);
/// Its free plan has a monthly limit of requests and connections.
const NGROK_WORKING_EVERY: Duration = Duration::from_secs(30 * 60);
const NGROK_FAILING_EVERY: Duration = Duration::from_secs(2 * 60);

/// What a visit to the public address finds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Health {
    Works,
    /// The app does not answer on this machine.
    App,
    /// The name of the address does not exist.
    Name,
    /// The visit did not come back through the tunnel.
    Tunnel,
    /// Something answers before LocalRun, such as a login page, or the protocol cannot be checked.
    Unknown,
}

impl Health {
    pub fn fails(self) -> bool {
        self.reason().is_some()
    }

    pub(crate) fn reason(self) -> Option<&'static str> {
        match self {
            Self::App => Some("The app does not answer"),
            Self::Name => Some("The address does not exist on the internet"),
            Self::Tunnel => Some("The address does not answer from the internet"),
            Self::Works | Self::Unknown => None,
        }
    }
}

/// Lets LocalRun recognize its own visits, which are neither counted nor taken to the app.
#[derive(Debug)]
pub(crate) struct Probe {
    pub key: String,
    waiting: AtomicBool,
}

impl Probe {
    pub fn new() -> Self {
        Self {
            key: format!("localrun-{:016x}{:016x}", random(), random()),
            waiting: AtomicBool::new(false),
        }
    }

    /// Whether a visitor over TCP is LocalRun. It only makes others wait while there is a check.
    pub async fn sent(&self, visitor: &TcpStream) -> bool {
        if !self.waiting.load(Ordering::Relaxed) {
            return false;
        }
        let key = self.key.as_bytes();
        let mut start = vec![0; key.len()];
        let recognize = async {
            loop {
                match visitor.peek(&mut start).await {
                    Ok(length) if length == key.len() => return start == key,
                    Ok(length @ 1..) if key.starts_with(&start[..length]) => {
                        sleep(Duration::from_millis(10)).await;
                    }
                    _ => return false,
                }
            }
        };
        timeout(KEY_TIMEOUT, recognize).await.unwrap_or(false)
    }
}

/// What is known about an address, and when to look again.
#[derive(Debug)]
pub(crate) struct Checkup {
    pub health: Option<Health>,
    /// Milliseconds since 1970.
    pub checked_at: Option<u64>,
    /// Missing while a check runs.
    next: Option<Instant>,
    /// The app is looked at more often than its public address.
    next_visit: Instant,
    doubtful: bool,
    /// Until then, failing is expected.
    patient_until: Instant,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Change {
    Down(&'static str),
    Up,
}

impl Checkup {
    pub fn new() -> Self {
        Self {
            health: None,
            checked_at: None,
            next: Some(Instant::now()),
            next_visit: Instant::now(),
            doubtful: false,
            patient_until: Instant::now(),
        }
    }

    /// The machine was asleep, so nothing known is certain.
    pub fn wake(&mut self) {
        let now = Instant::now();
        self.next = Some(now);
        self.next_visit = now;
        self.patient_until = now + WAKING;
        self.health = self.health.filter(|health| health.fails());
    }

    /// Answers when it is time to check, only once for each check, and whether to visit the public address too.
    pub fn start(&mut self) -> Option<bool> {
        let now = Instant::now();
        self.next.take_if(|next| *next <= now)?;
        Some(self.health == Some(Health::App) || self.next_visit <= now)
    }

    /// Nothing is found when the app answers and its address was not visited.
    pub fn finish(&mut self, found: Option<Health>, provider: Provider) -> Option<Change> {
        let now = Instant::now();
        self.next = Some(now + LOCAL_EVERY);
        let Some(found) = found else {
            self.doubtful = false;
            return None;
        };
        let failed = self.health.is_some_and(Health::fails);
        let unsure = !self.doubtful || now < self.patient_until;
        if found.fails() && !failed && unsure {
            self.doubtful = true;
            self.next = Some(now + CONFIRM_AFTER);
            return None;
        }
        self.doubtful = false;
        self.health = Some(found);
        self.checked_at = Some(crate::now());
        let every = match (provider, found.fails()) {
            (Provider::Ngrok, true) => NGROK_FAILING_EVERY,
            (Provider::Ngrok, false) => NGROK_WORKING_EVERY,
            (_, true) => FAILING_EVERY,
            (_, false) => WORKING_EVERY,
        };
        self.next_visit = now + every;
        match (failed, found.reason()) {
            (false, Some(reason)) => Some(Change::Down(reason)),
            (true, None) => Some(Change::Up),
            _ => None,
        }
    }
}

/// Whether this machine reaches the internet.
pub(crate) async fn online() -> bool {
    let connected = timeout(LOCAL_TIMEOUT, TcpStream::connect(PUBLIC_SERVER)).await;
    matches!(connected, Ok(Ok(_)))
}

/// Looks at the app, and only visits its public address when `visits`.
pub(crate) async fn check(
    app: SocketAddr,
    url: &str,
    protocol: Protocol,
    probe: &Probe,
    visits: bool,
) -> Option<Health> {
    if !answers(app, protocol).await {
        return Some(Health::App);
    }
    if !visits {
        return None;
    }
    Some(go_around(url, protocol, probe).await)
}

/// Visits the public address, out through the internet and back through the tunnel.
async fn go_around(url: &str, protocol: Protocol, probe: &Probe) -> Health {
    let Ok(url) = Url::parse(url) else {
        return Health::Unknown;
    };
    probe.waiting.store(true, Ordering::Relaxed);
    let found = timeout(PUBLIC_TIMEOUT, visit(&url, protocol, &probe.key)).await;
    probe.waiting.store(false, Ordering::Relaxed);
    found.unwrap_or(Health::Tunnel)
}

async fn answers(app: SocketAddr, protocol: Protocol) -> bool {
    if protocol == Protocol::Udp {
        return detect::at_port(app.port(), protocol).await.is_some();
    }
    let connected = timeout(LOCAL_TIMEOUT, TcpStream::connect(app)).await;
    matches!(connected, Ok(Ok(_)))
}

async fn visit(url: &Url, protocol: Protocol, key: &str) -> Health {
    // The certificate belongs to the app, so nothing on the way can answer for it
    if protocol == Protocol::Tls {
        return Health::Unknown;
    }
    let (Some(host), Some(port)) = (url.host_str(), url.port_or_known_default()) else {
        return Health::Unknown;
    };
    let addresses = match resolve(host, port).await {
        Ok(addresses) if addresses.is_empty() => return Health::Name,
        Ok(addresses) => addresses,
        Err(_) => return Health::Tunnel,
    };
    let came_back = match protocol {
        Protocol::Http => return visit_http(url, host, &addresses, key).await,
        Protocol::Udp => visit_udp(addresses[0], key).await,
        _ => visit_tcp(&addresses, key).await,
    };
    match came_back {
        Ok(true) => Health::Works,
        _ => Health::Tunnel,
    }
}

async fn visit_http(url: &Url, host: &str, addresses: &[SocketAddr], key: &str) -> Health {
    let mut url = url.clone();
    // A new path each time, so no cache answers
    url.set_path(&format!("/.well-known/localrun/{:016x}", random()));
    let client = Client::builder()
        .redirect(Policy::none())
        .resolve_to_addrs(host, addresses)
        .build();
    let Ok(client) = client else {
        return Health::Unknown;
    };
    let request = client
        .get(url)
        .header(HEADER, key)
        .header(CACHE_CONTROL, "no-cache")
        .header("ngrok-skip-browser-warning", "1");
    let Ok(response) = request.send().await else {
        return Health::Tunnel;
    };
    let headers = response.headers();
    let status = response.status();
    if headers.get(HEADER).is_some_and(|value| value == key) {
        Health::Works
    } else if status.is_server_error()
        || status == StatusCode::NOT_FOUND
        || headers.contains_key("ngrok-error-code")
    {
        Health::Tunnel
    } else {
        Health::Unknown
    }
}

async fn visit_tcp(addresses: &[SocketAddr], key: &str) -> io::Result<bool> {
    let mut stream = TcpStream::connect(addresses).await?;
    stream.write_all(key.as_bytes()).await?;
    let mut answer = vec![0; key.len()];
    stream.read_exact(&mut answer).await?;
    Ok(answer == key.as_bytes())
}

async fn visit_udp(address: SocketAddr, key: &str) -> io::Result<bool> {
    let any = if address.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let socket = UdpSocket::bind(any).await?;
    socket.connect(address).await?;
    let mut answer = vec![0; key.len()];
    loop {
        // UDP loses messages
        socket.send(key.as_bytes()).await?;
        if let Ok(length) = timeout(RESEND_EVERY, socket.recv(&mut answer)).await {
            return Ok(answer[..length?] == *key.as_bytes());
        }
    }
}

/// Asks the system, and a public server when the system does not know, because it may remember that a new name did not exist.
/// It is empty when the name does not exist.
async fn resolve(host: &str, port: u16) -> Result<Vec<SocketAddr>, reqwest::Error> {
    if let Ok(addresses) = lookup_host((host, port)).await {
        let mut addresses: Vec<SocketAddr> = addresses.collect();
        if !addresses.is_empty() {
            addresses.sort_by_key(SocketAddr::is_ipv6);
            return Ok(addresses);
        }
    }
    let response = Client::new()
        .get(PUBLIC_DNS)
        .query(&[("name", host), ("type", "A")])
        .header("accept", "application/dns-json")
        .send()
        .await?
        .error_for_status()?;
    let answer: DnsAnswer = response.json().await?;
    Ok(answer.addresses(port))
}

#[derive(Deserialize)]
struct DnsAnswer {
    #[serde(rename = "Answer", default)]
    records: Vec<DnsRecord>,
}

#[derive(Deserialize)]
struct DnsRecord {
    #[serde(rename = "type")]
    kind: u16,
    data: String,
}

impl DnsAnswer {
    fn addresses(&self, port: u16) -> Vec<SocketAddr> {
        let records = self.records.iter();
        records
            .filter(|record| record.kind == IPV4_RECORD)
            .filter_map(|record| Some((record.data.parse::<Ipv4Addr>().ok()?, port).into()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proxy::Proxy;
    use crate::relay::Relay;
    use crate::traffic::Counter;
    use std::sync::Arc;
    use tokio::net::TcpListener;

    /// An app that only accepts connections, and how many it has accepted.
    async fn app() -> (SocketAddr, TcpListener) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        (listener.local_addr().unwrap(), listener)
    }

    #[tokio::test]
    async fn recognizes_its_own_visits() {
        let (address, _app) = app().await;
        let probe = Arc::new(Probe::new());
        let counter = Arc::new(Counter::default());
        let proxy = Proxy::start(address, counter.clone(), probe.clone())
            .await
            .unwrap();
        let url = format!("http://{}", proxy.address);
        assert_eq!(
            check(address, &url, Protocol::Http, &probe, true).await,
            Some(Health::Works)
        );
        let relay = Relay::tcp(address, counter.clone(), probe.clone())
            .await
            .unwrap();
        let url = format!("tcp://{}", relay.address);
        assert_eq!(
            check(address, &url, Protocol::Tcp, &probe, true).await,
            Some(Health::Works)
        );
        assert!(counter.take().is_empty(), "the checks are not traffic");
    }

    #[tokio::test]
    async fn recognizes_its_own_visits_over_udp() {
        let app = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = app.local_addr().unwrap();
        let probe = Arc::new(Probe::new());
        let counter = Arc::new(Counter::default());
        let relay = Relay::udp(address, counter.clone(), probe.clone())
            .await
            .unwrap();
        assert!(visit_udp(relay.address, &probe.key).await.unwrap());
        assert!(counter.take().is_empty());
    }

    #[tokio::test]
    async fn says_what_fails() {
        let (address, app) = app().await;
        let probe = Probe::new();
        // Another tunnel, with another key
        let other = Proxy::start(address, Arc::default(), Arc::new(Probe::new()))
            .await
            .unwrap();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = app.accept().await {
                let answer = b"HTTP/1.1 302 Found\r\nlocation: /login\r\ncontent-length: 0\r\n\r\n";
                let _ = stream.read(&mut [0; 1024]).await;
                let _ = stream.write_all(answer).await;
            }
        });
        let url = format!("http://{}", other.address);
        assert_eq!(
            check(address, &url, Protocol::Http, &probe, true).await,
            Some(Health::Unknown)
        );
        let closed = "http://127.0.0.1:9";
        assert_eq!(
            check(address, closed, Protocol::Http, &probe, true).await,
            Some(Health::Tunnel)
        );
        let nobody = "127.0.0.1:9".parse().unwrap();
        assert_eq!(
            check(nobody, &url, Protocol::Http, &probe, true).await,
            Some(Health::App)
        );
    }

    #[test]
    fn confirms_before_saying_that_it_fails() {
        let mut checkup = Checkup::new();
        let mut finish = |found| {
            let change = checkup.finish(found, Provider::Cloudflare);
            (change, checkup.health)
        };
        let works = Some(Health::Works);
        let tunnel = Some(Health::Tunnel);
        let app = Some(Health::App);
        let down = |health: Option<Health>| health.unwrap().reason().map(Change::Down);
        assert_eq!(finish(works), (None, works));
        assert_eq!(finish(app), (None, works));
        assert_eq!(finish(None), (None, works), "it was only a moment");
        assert_eq!(finish(tunnel), (None, works));
        assert_eq!(finish(tunnel), (down(tunnel), tunnel));
        assert_eq!(finish(app), (None, app));
        assert_eq!(finish(works), (Some(Change::Up), works));
    }

    #[test]
    fn visits_less_than_it_looks_at_the_app() {
        let mut checkup = Checkup::new();
        let soon = |checkup: &mut Checkup| checkup.next = Some(Instant::now());
        assert_eq!(checkup.start(), Some(true));
        assert_eq!(checkup.start(), None, "one check at a time");
        checkup.finish(Some(Health::Works), Provider::Ngrok);
        assert_eq!(checkup.start(), None, "not so soon");
        soon(&mut checkup);
        assert_eq!(checkup.start(), Some(false));
        checkup.finish(Some(Health::App), Provider::Ngrok);
        checkup.finish(Some(Health::App), Provider::Ngrok);
        soon(&mut checkup);
        assert_eq!(checkup.start(), Some(true), "to know when it is back");
    }

    #[test]
    fn is_patient_after_waking() {
        let mut checkup = Checkup::new();
        checkup.finish(Some(Health::Works), Provider::Ngrok);
        checkup.wake();
        assert_eq!((checkup.health, checkup.start()), (None, Some(true)));
        for _ in 0..3 {
            assert_eq!(checkup.finish(Some(Health::Tunnel), Provider::Ngrok), None);
        }
        assert_eq!(checkup.health, None);
        checkup.patient_until = Instant::now();
        let change = checkup.finish(Some(Health::Tunnel), Provider::Ngrok);
        assert!(matches!(change, Some(Change::Down(_))));
    }

    #[test]
    fn reads_the_public_dns() {
        let answer = r#"{"Status":0,"Answer":[{"name":"a","type":5,"data":"b."},{"name":"b","type":1,"data":"1.2.3.4"}]}"#;
        let answer: DnsAnswer = serde_json::from_str(answer).unwrap();
        assert_eq!(answer.addresses(443), ["1.2.3.4:443".parse().unwrap()]);
        let missing: DnsAnswer = serde_json::from_str(r#"{"Status":3}"#).unwrap();
        assert!(missing.addresses(443).is_empty());
    }
}
