use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::accounts::Route;
use crate::way::Protocol;
use crate::{dns, ngrok, pinggy, programs};

const OPEN_TIMEOUT: Duration = Duration::from_secs(40);
const NAME_TIMEOUT: Duration = Duration::from_secs(25);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(3);
const CONNECTED: &str = "Registered tunnel connection";
const LINES_WAITING: usize = 64;
const LONGEST_LINE: usize = 4096;
const MISSING: &str = "cloudflared is not installed. The Providers page of LocalRun says how";

#[derive(Clone, Debug, Serialize)]
pub struct Cloudflared {
    pub path: String,
    pub version: Option<String>,
}

/// The program that opens the tunnels, if it is installed.
pub async fn cloudflared() -> Option<Cloudflared> {
    let program = programs::find("cloudflared")?;
    let output = Command::new(&program).arg("--version").output().await.ok();
    let version = output.and_then(|output| {
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        text.split_whitespace().nth(2).map(str::to_string)
    });
    Some(Cloudflared {
        path: program.to_string_lossy().into_owned(),
        version,
    })
}

/// A public address for a local app. It closes when dropped.
pub struct Tunnel {
    pub url: String,
    alive: Arc<AtomicBool>,
    stop: Option<oneshot::Sender<()>>,
    task: JoinHandle<()>,
}

impl Tunnel {
    /// Opens a tunnel of Cloudflare with a random address, without an account.
    pub(crate) async fn quick(service: SocketAddr) -> Result<Self, String> {
        let mut command = cloudflared_tunnel()?;
        command.args(["--url", &format!("http://{service}")]);
        let mut url = None;
        let opened = move |line: &str| {
            url = url.take().or_else(|| public_address(line));
            url.clone().filter(|_| line.contains(CONNECTED))
        };
        let tunnel = Self::start(command, "Cloudflare", opened).await?;
        tunnel.wait_until_known(dns::QUICK_TUNNELS).await;
        Ok(tunnel)
    }

    /// Opens the tunnel of a fixed address of Cloudflare.
    pub(crate) async fn route(route: Route) -> Result<Self, String> {
        let mut command = cloudflared_tunnel()?;
        // Not as an argument, because other programs can read those
        command.arg("run").env("TUNNEL_TOKEN", &route.token);
        let url = format!("https://{}", route.host);
        let opened = move |line: &str| line.contains(CONNECTED).then(|| url.clone());
        let tunnel = Self::start(command, "Cloudflare", opened).await?;
        let name_server = route.name_server.as_deref();
        tunnel
            .wait_until_known(name_server.unwrap_or(dns::QUICK_TUNNELS))
            .await;
        Ok(tunnel)
    }

    pub(crate) async fn pinggy(
        protocol: Protocol,
        token: Option<&str>,
        service: SocketAddr,
    ) -> Result<Self, String> {
        let (command, _settings) = pinggy::command(protocol, token, service.port())?;
        let opened = move |line: &str| pinggy::address(line, protocol);
        Self::start(command, "Pinggy", opened).await
    }

    pub(crate) async fn ngrok(
        token: &str,
        protocol: Protocol,
        address: Option<&str>,
        service: SocketAddr,
    ) -> Result<Self, String> {
        let (stop, stopped) = oneshot::channel();
        let (url, running) = ngrok::open(token, protocol, address, service, stopped).await?;
        Ok(Self::new(url, stop, running))
    }

    /// Runs a program until one of its lines gives the address.
    async fn start(
        mut command: Command,
        provider: &str,
        mut opened: impl FnMut(&str) -> Option<String>,
    ) -> Result<Self, String> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| format!("The program of {provider} did not start: {error}"))?;
        let (sender, mut lines) = mpsc::channel(LINES_WAITING);
        if let Some(output) = child.stdout.take() {
            tokio::spawn(read_lines(output, sender.clone()));
        }
        if let Some(output) = child.stderr.take() {
            tokio::spawn(read_lines(output, sender));
        }
        let mut last = None;
        let wait = async {
            while let Some(line) = lines.recv().await {
                if let Some(url) = opened(&line) {
                    return Some(url);
                }
                // Cloudflare marks its errors, and the others stop right after them
                if let Some((_, error)) = line.split_once(" ERR ") {
                    last = Some(error.to_string());
                } else if provider != "Cloudflare" && !line.starts_with("Warning:") {
                    last = Some(line);
                }
            }
            None
        };
        let url = timeout(OPEN_TIMEOUT, wait)
            .await
            .map_err(|_| format!("{provider} took too long to answer"))?
            .ok_or_else(|| {
                last.unwrap_or_else(|| format!("{provider} stopped before opening the tunnel"))
            })?;
        let (stop, stopped) = oneshot::channel();
        Ok(Self::new(url, stop, watch(child, lines, stopped)))
    }

    fn new(
        url: String,
        stop: oneshot::Sender<()>,
        running: impl Future<Output = ()> + Send + 'static,
    ) -> Self {
        let alive = Arc::new(AtomicBool::new(true));
        let open = alive.clone();
        let task = tokio::spawn(async move {
            running.await;
            open.store(false, Ordering::Relaxed);
        });
        Self {
            url,
            alive,
            stop: Some(stop),
            task,
        }
    }

    async fn wait_until_known(&self, name_server: &str) {
        if let Some(host) = self.url.strip_prefix("https://") {
            dns::wait_until_known(host, name_server, NAME_TIMEOUT).await;
        }
    }

    pub fn is_alive(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }

    pub async fn close(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        let _ = self.task.await;
    }
}

fn cloudflared_tunnel() -> Result<Command, String> {
    let program = programs::find("cloudflared").ok_or(MISSING)?;
    let config = empty_config().map_err(|error| error.to_string())?;
    let mut command = programs::guarded(&program);
    command
        .args([
            "tunnel",
            "--no-autoupdate",
            "--grace-period",
            "1s",
            "--config",
        ])
        .arg(config);
    Ok(command)
}

/// Runs until the program exits or the tunnel is closed or dropped.
async fn watch(
    mut child: Child,
    mut lines: mpsc::Receiver<String>,
    stopped: oneshot::Receiver<()>,
) {
    let drain = async { while lines.recv().await.is_some() {} };
    tokio::select! {
        _ = stopped => {}
        _ = drain => {}
    }
    drop(child.stdin.take());
    if timeout(CLOSE_TIMEOUT, child.wait()).await.is_err() {
        let _ = child.kill().await;
    }
}

/// Some programs repeat a line over itself without ever ending it, so a carriage return ends one too.
async fn read_lines(mut output: impl AsyncRead + Unpin, lines: mpsc::Sender<String>) {
    let mut buffer = [0; 4096];
    let mut line = Vec::new();
    while let Ok(length @ 1..) = output.read(&mut buffer).await {
        for &byte in &buffer[..length] {
            if byte != b'\n' && byte != b'\r' {
                if line.len() < LONGEST_LINE {
                    line.push(byte);
                }
                continue;
            }
            let text = String::from_utf8_lossy(&line).trim().to_string();
            line.clear();
            if !text.is_empty() && lines.send(text).await.is_err() {
                return;
            }
        }
    }
}

/// A `config.yml` of the user would replace the address of the quick tunnel.
fn empty_config() -> io::Result<PathBuf> {
    let path = std::env::temp_dir().join(format!("localrun-{}.yml", std::process::id()));
    std::fs::write(&path, "{}\n")?;
    Ok(path)
}

fn public_address(line: &str) -> Option<String> {
    line.split_whitespace()
        .find(|word| {
            word.strip_prefix("https://")
                .and_then(|host| host.strip_suffix(".trycloudflare.com"))
                .is_some_and(|name| name != "api" && !name.contains('/'))
        })
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn reads_lines_that_are_written_over() {
        let (sender, mut lines) = mpsc::channel(8);
        read_lines(&b"one\r\n\rtwo\r  two\nend"[..], sender).await;
        let mut read = Vec::new();
        while let Some(line) = lines.recv().await {
            read.push(line);
        }
        assert_eq!(read, ["one", "two", "two"]);
    }

    #[test]
    fn finds_the_public_address() {
        let line = "2026-12-23T10:00:00Z INF |  https://calm-river-shop.trycloudflare.com   |";
        assert_eq!(
            public_address(line).as_deref(),
            Some("https://calm-river-shop.trycloudflare.com")
        );
    }

    #[test]
    fn ignores_other_addresses() {
        assert_eq!(
            public_address("ERR https://api.trycloudflare.com failed"),
            None
        );
        assert_eq!(
            public_address("Post https://api.trycloudflare.com/tunnel"),
            None
        );
        assert_eq!(
            public_address("see https://developers.cloudflare.com"),
            None
        );
    }
}
