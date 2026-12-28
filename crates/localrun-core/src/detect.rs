use std::collections::{BTreeMap, HashMap};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::task::{spawn_blocking, JoinSet};
use tokio::time::timeout;

use crate::docker;
use crate::way::Protocol;

/// Systems give ports from here on to programs that did not ask for a specific one.
const FIRST_DYNAMIC_PORT: u16 = 49152;
const PROBE_TIMEOUT: Duration = Duration::from_secs(2);
const PROBE_ATTEMPTS: u8 = 4;
/// Folder names that say nothing about the project.
const GENERIC_FOLDERS: [&str; 12] = [
    "api", "app", "backend", "build", "client", "dist", "frontend", "public", "server", "site",
    "src", "web",
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Process,
    Docker,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct App {
    pub name: String,
    /// The program that runs it, or its image.
    pub runs_on: String,
    pub source: Source,
    /// Missing for containers.
    pub pid: Option<u32>,
    pub folder: Option<String>,
    pub address: SocketAddr,
}

#[derive(Clone, Copy)]
enum Probe {
    Http,
    Silent { attempts: u8 },
}

/// Remembers which ports speak HTTP, so an app gets one request and not one per scan.
#[derive(Default)]
pub struct Detector {
    probes: HashMap<(u32, u16), Probe>,
}

struct Candidate {
    pid: u32,
    app: App,
}

impl Detector {
    pub async fn scan(&mut self) -> Vec<App> {
        let (processes, containers) =
            tokio::join!(spawn_blocking(process_candidates), docker::containers());
        let mut candidates: BTreeMap<u16, Candidate> = processes
            .unwrap_or_default()
            .into_iter()
            .map(|candidate| (candidate.app.address.port(), candidate))
            .collect();
        for container in containers {
            let app = App {
                name: container.name,
                runs_on: container.image,
                source: Source::Docker,
                pid: None,
                folder: None,
                address: SocketAddr::new(Ipv4Addr::LOCALHOST.into(), container.port),
            };
            candidates.insert(container.port, Candidate { pid: 0, app });
        }

        self.probes.retain(|(pid, port), _| {
            candidates
                .get(port)
                .is_some_and(|candidate| candidate.pid == *pid)
        });
        self.probe(&candidates).await;

        candidates
            .into_iter()
            .filter(|(port, candidate)| {
                matches!(self.probes.get(&(candidate.pid, *port)), Some(Probe::Http))
            })
            .map(|(_, candidate)| candidate.app)
            .collect()
    }

    async fn probe(&mut self, candidates: &BTreeMap<u16, Candidate>) {
        let mut pending = JoinSet::new();
        for (port, candidate) in candidates {
            let key = (candidate.pid, *port);
            let attempts = match self.probes.get(&key) {
                Some(Probe::Http) => continue,
                Some(Probe::Silent { attempts }) if *attempts >= PROBE_ATTEMPTS => continue,
                Some(Probe::Silent { attempts }) => *attempts,
                None => 0,
            };
            let address = candidate.app.address;
            pending.spawn(async move { (key, attempts + 1, speaks_http(address).await) });
        }
        while let Some(Ok((key, attempts, http))) = pending.join_next().await {
            let probe = if http {
                Probe::Http
            } else {
                Probe::Silent { attempts }
            };
            self.probes.insert(key, probe);
        }
    }
}

/// An app that the scan does not list, because of where it runs or what it speaks.
pub async fn at_port(port: u16, protocol: Protocol) -> Option<App> {
    let app = |address| App {
        name: format!("localhost:{port}"),
        runs_on: String::new(),
        source: Source::Process,
        pid: None,
        folder: None,
        address,
    };
    if protocol == Protocol::Udp {
        let addresses = spawn_blocking(move || udp_addresses(port)).await.ok()?;
        return (!addresses.is_empty()).then(|| app(SocketAddr::new(reachable(&addresses), port)));
    }
    for ip in [Ipv4Addr::LOCALHOST.into(), Ipv6Addr::LOCALHOST.into()] {
        let address = SocketAddr::new(ip, port);
        if matches!(
            timeout(PROBE_TIMEOUT, TcpStream::connect(address)).await,
            Ok(Ok(_))
        ) {
            return Some(app(address));
        }
    }
    None
}

/// UDP does not answer to a knock, so this asks the system.
fn udp_addresses(port: u16) -> Vec<IpAddr> {
    listeners::get_all()
        .unwrap_or_default()
        .into_iter()
        .filter(|listener| {
            listener.protocol == listeners::Protocol::UDP && listener.socket.port() == port
        })
        .map(|listener| listener.socket.ip())
        .collect()
}

/// Processes with a port open that were started from a folder of the user.
fn process_candidates() -> Vec<Candidate> {
    let Some(home) = std::env::home_dir() else {
        return Vec::new();
    };
    let own_pid = std::process::id();
    let mut sockets: BTreeMap<(u32, u16), Vec<IpAddr>> = BTreeMap::new();
    for listener in listeners::get_all().unwrap_or_default() {
        let port = listener.socket.port();
        if listener.protocol == listeners::Protocol::TCP
            && listener.state == listeners::SocketState::Listen
            && port < FIRST_DYNAMIC_PORT
            && listener.process.pid != own_pid
        {
            sockets
                .entry((listener.process.pid, port))
                .or_default()
                .push(listener.socket.ip());
        }
    }

    let pids: Vec<Pid> = sockets.keys().map(|(pid, _)| Pid::from_u32(*pid)).collect();
    let Ok(mut system) = System::new() else {
        return Vec::new();
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&pids),
        true,
        ProcessRefreshKind::nothing()
            .with_cwd(UpdateKind::Always)
            .with_exe(UpdateKind::Always),
    );

    sockets
        .into_iter()
        .filter_map(|((pid, port), addresses)| {
            let process = system.process(Pid::from_u32(pid))?;
            let folder = process.cwd()?;
            if process.exe().is_some_and(is_desktop_app) {
                return None;
            }
            Some(Candidate {
                pid,
                app: App {
                    name: project_name(folder, &home)?,
                    runs_on: process.name().to_string_lossy().into_owned(),
                    source: Source::Process,
                    pid: Some(pid),
                    folder: Some(folder.to_string_lossy().into_owned()),
                    address: SocketAddr::new(reachable(&addresses), port),
                },
            })
        })
        .collect()
}

fn is_desktop_app(program: &Path) -> bool {
    program.starts_with("/Applications") || program.starts_with("/System")
}

/// The folder of the project, with its parent when the name alone is generic.
fn project_name(folder: &Path, home: &Path) -> Option<String> {
    let inside = folder.strip_prefix(home).ok()?;
    let mut parts = inside.iter().rev().map(|part| part.to_string_lossy());
    let name = parts.next()?;
    if inside.starts_with("Library") {
        return None;
    }
    match parts.next() {
        Some(parent) if GENERIC_FOLDERS.contains(&name.to_lowercase().as_str()) => {
            Some(format!("{parent}/{name}"))
        }
        _ => Some(name.into_owned()),
    }
}

/// The address to reach a program that listens on these ones.
fn reachable(addresses: &[IpAddr]) -> IpAddr {
    let listens = |wanted: fn(&IpAddr) -> bool| addresses.iter().any(wanted);
    if listens(|ip| ip.is_ipv4() && (ip.is_loopback() || ip.is_unspecified())) {
        return Ipv4Addr::LOCALHOST.into();
    }
    if listens(|ip| ip.is_loopback() || ip.is_unspecified()) {
        return Ipv6Addr::LOCALHOST.into();
    }
    addresses
        .first()
        .copied()
        .unwrap_or(Ipv4Addr::LOCALHOST.into())
}

async fn speaks_http(address: SocketAddr) -> bool {
    let request = async {
        let mut stream = TcpStream::connect(address).await?;
        let port = address.port();
        let head =
            format!("HEAD / HTTP/1.1\r\nHost: localhost:{port}\r\nConnection: close\r\n\r\n");
        stream.write_all(head.as_bytes()).await?;
        let mut start = [0; 5];
        stream.read_exact(&mut start).await?;
        std::io::Result::Ok(&start == b"HTTP/")
    };
    matches!(timeout(PROBE_TIMEOUT, request).await, Ok(Ok(true)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    fn name(folder: &str) -> Option<String> {
        project_name(Path::new(folder), Path::new("/Users/ana"))
    }

    #[test]
    fn names_an_app_after_its_folder() {
        assert_eq!(name("/Users/ana/code/shop").as_deref(), Some("shop"));
        assert_eq!(
            name("/Users/ana/shop/frontend").as_deref(),
            Some("shop/frontend")
        );
        assert_eq!(name("/Users/ana/web").as_deref(), Some("web"));
    }

    #[test]
    fn ignores_programs_that_are_not_projects() {
        assert_eq!(name("/"), None);
        assert_eq!(name("/Users/ana"), None);
        assert_eq!(name("/Users/ana/Library/Caches/tool"), None);
    }

    #[test]
    fn prefers_the_local_address() {
        let any_v6 = IpAddr::from(Ipv6Addr::UNSPECIFIED);
        let any_v4 = IpAddr::from(Ipv4Addr::UNSPECIFIED);
        let network = IpAddr::from([192, 168, 1, 5]);
        assert_eq!(
            reachable(&[any_v6, any_v4]),
            IpAddr::from(Ipv4Addr::LOCALHOST)
        );
        assert_eq!(reachable(&[any_v6]), IpAddr::from(Ipv6Addr::LOCALHOST));
        assert_eq!(reachable(&[network]), network);
    }

    async fn server(answer: &'static [u8]) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let _ = stream.read(&mut [0; 256]).await;
                let _ = stream.write_all(answer).await;
            }
        });
        address
    }

    #[tokio::test]
    async fn tells_web_apps_from_other_programs() {
        assert!(speaks_http(server(b"HTTP/1.1 404 Not Found\r\n\r\n").await).await);
        assert!(!speaks_http(server(b"-ERR unknown command\r\n").await).await);
    }
}
