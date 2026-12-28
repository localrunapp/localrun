use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::{Child, ChildStderr, Command};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::accounts::Route;
use crate::{dns, programs};

const OPEN_TIMEOUT: Duration = Duration::from_secs(40);
const NAME_TIMEOUT: Duration = Duration::from_secs(25);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(3);
const MISSING: &str = "cloudflared is not installed. On a Mac: brew install cloudflared";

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
    /// Opens a tunnel with a random address, without an account.
    pub async fn open(app: SocketAddr) -> Result<Self, String> {
        let mut command = cloudflared_tunnel()?;
        command
            // Development servers reject requests for addresses they do not know
            .args(["--http-host-header", &format!("localhost:{}", app.port())])
            .args(["--url", &format!("http://{app}")]);
        Self::start(command, None, dns::QUICK_TUNNELS).await
    }

    /// Opens the tunnel of a fixed address.
    pub(crate) async fn open_route(route: Route) -> Result<Self, String> {
        let mut command = cloudflared_tunnel()?;
        // Not as an argument, because other programs can read those
        command.arg("run").env("TUNNEL_TOKEN", &route.token);
        let url = format!("https://{}", route.host);
        let name_server = route.name_server.as_deref().unwrap_or(dns::QUICK_TUNNELS);
        Self::start(command, Some(url), name_server).await
    }

    async fn start(
        mut command: Command,
        url: Option<String>,
        name_server: &str,
    ) -> Result<Self, String> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| format!("cloudflared did not start: {error}"))?;
        let stderr = child.stderr.take().ok_or("cloudflared has no output")?;
        let mut lines = BufReader::new(stderr).lines();
        let url = timeout(OPEN_TIMEOUT, wait_until_open(&mut lines, url))
            .await
            .map_err(|_| "Cloudflare took too long to answer".to_string())??;

        if let Some(host) = url.strip_prefix("https://") {
            dns::wait_until_known(host, name_server, NAME_TIMEOUT).await;
        }

        let alive = Arc::new(AtomicBool::new(true));
        let (stop, stopped) = oneshot::channel();
        let task = tokio::spawn(watch(child, lines, stopped, alive.clone()));
        Ok(Self {
            url,
            alive,
            stop: Some(stop),
            task,
        })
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
    let mut command = guarded(&program);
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

/// Runs a program that must not outlive LocalRun, even if LocalRun crashes: its input closes with us, and then the shell stops it.
#[cfg(unix)]
fn guarded(program: &Path) -> Command {
    const SCRIPT: &str = r#"
exec 3<&0
"$@" </dev/null 3<&- &
program=$!
(cat <&3; kill $program) >/dev/null 2>&1 &
exec 3<&-
wait $program
"#;
    let mut command = Command::new("/bin/sh");
    command.args(["-c", SCRIPT, "localrun"]).arg(program);
    command
}

#[cfg(not(unix))]
fn guarded(program: &Path) -> Command {
    Command::new(program)
}

/// Runs until cloudflared exits or the tunnel is closed or dropped.
async fn watch(
    mut child: Child,
    mut lines: Lines<BufReader<ChildStderr>>,
    stopped: oneshot::Receiver<()>,
    alive: Arc<AtomicBool>,
) {
    let drain = async { while let Ok(Some(_)) = lines.next_line().await {} };
    tokio::select! {
        _ = stopped => {}
        _ = drain => {}
    }
    drop(child.stdin.take());
    if timeout(CLOSE_TIMEOUT, child.wait()).await.is_err() {
        let _ = child.kill().await;
    }
    alive.store(false, Ordering::Relaxed);
}

/// A `config.yml` of the user would replace the address of the quick tunnel.
fn empty_config() -> io::Result<PathBuf> {
    let path = std::env::temp_dir().join(format!("localrun-{}.yml", std::process::id()));
    std::fs::write(&path, "{}\n")?;
    Ok(path)
}

/// Waits for the first connection, and reads the address when it is not known.
async fn wait_until_open(
    lines: &mut Lines<BufReader<ChildStderr>>,
    mut url: Option<String>,
) -> Result<String, String> {
    let mut last_error = None;
    while let Ok(Some(line)) = lines.next_line().await {
        if url.is_none() {
            url = public_address(&line);
        }
        if line.contains("Registered tunnel connection") {
            if let Some(url) = url {
                return Ok(url);
            }
        }
        if let Some((_, error)) = line.split_once(" ERR ") {
            last_error = Some(error.to_string());
        }
    }
    Err(last_error.unwrap_or_else(|| "cloudflared stopped before opening the tunnel".into()))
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

    #[cfg(unix)]
    #[tokio::test]
    async fn stops_the_program_when_its_input_closes() {
        let mut child = guarded(Path::new("/bin/sleep"))
            .arg("30")
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(child.try_wait().unwrap().is_none());
        drop(child.stdin.take());
        assert!(timeout(CLOSE_TIMEOUT, child.wait()).await.is_ok());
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
