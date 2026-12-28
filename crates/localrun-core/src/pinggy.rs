use std::path::PathBuf;

use tokio::process::Command;

use crate::files::{data_file, write_private};
use crate::programs;
use crate::way::Protocol;

const MISSING: &str = "pinggy is not installed. With Node: npm install -g pinggy";

/// A file with the token, which only lives while the tunnel opens.
pub(crate) struct Settings(PathBuf);

impl Drop for Settings {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// SSH comes with the system and is enough, except for UDP. The settings are needed until it opens.
pub(crate) fn command(
    protocol: Protocol,
    token: Option<&str>,
    port: u16,
) -> Result<(Command, Option<Settings>), String> {
    if protocol == Protocol::Udp {
        let program = programs::find("pinggy").ok_or(MISSING)?;
        let mut command = programs::guarded(&program);
        command.args([
            "--type",
            "udp",
            "--no-autoreconnect",
            "-l",
            &port.to_string(),
        ]);
        if let Some(token) = token {
            command.args(["--token", token]);
        }
        return Ok((command, None));
    }
    let program = programs::find("ssh").ok_or("ssh is not installed")?;
    // Not as an argument, because other programs can read those
    let path = data_file(&format!("pinggy-{port}.conf"))
        .ok_or("There is no folder for the data of LocalRun")?;
    let known = path.with_file_name("pinggy-hosts");
    let text = settings(protocol, token, &known.to_string_lossy());
    write_private(&path, text.as_bytes()).map_err(|error| error.to_string())?;
    let mut command = programs::guarded(&program);
    command
        .arg("-F")
        .arg(&path)
        .args(["-R", &format!("0:127.0.0.1:{port}"), "pinggy"]);
    Ok((command, Some(Settings(path))))
}

fn settings(protocol: Protocol, token: Option<&str>, known: &str) -> String {
    let mode = match protocol {
        Protocol::Http => "http",
        Protocol::Tcp => "tcp",
        Protocol::Tls => "tls",
        Protocol::Udp => "udp",
    };
    // Without a user, SSH would send the one of this machine
    let (host, user) = match token {
        Some(token) => ("pro.pinggy.io", format!("{token}+{mode}")),
        None => ("free.pinggy.io", mode.to_string()),
    };
    format!(
        "Host pinggy
  HostName {host}
  Port 443
  User {user}
  UserKnownHostsFile \"{known}\"
  StrictHostKeyChecking accept-new
  BatchMode yes
  PubkeyAuthentication no
  IdentityAgent none
  ServerAliveInterval 30
  ServerAliveCountMax 3
  ExitOnForwardFailure yes
  RequestTTY no
"
    )
}

/// The address in a line of what the program writes.
pub(crate) fn address(line: &str, protocol: Protocol) -> Option<String> {
    let scheme = match protocol {
        Protocol::Http => "https://",
        Protocol::Tcp => "tcp://",
        Protocol::Tls => "tls://",
        Protocol::Udp => "udp://",
    };
    line.split_whitespace()
        .find(|word| word.starts_with(scheme) && !word.contains("dashboard.pinggy.io"))
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_address_among_the_messages() {
        let notice =
            "Upgrade to Pinggy Pro to get unrestricted tunnels. https://dashboard.pinggy.io";
        assert_eq!(address(notice, Protocol::Http), None);
        let http = "https://abc-1-2-3-4.run.pinggy-free.link";
        assert_eq!(address(http, Protocol::Http).as_deref(), Some(http));
        let udp = "  udp://abc.run.pinggy-free.link:40876";
        assert_eq!(address(udp, Protocol::Udp).as_deref(), Some(udp.trim()));
        assert_eq!(address(udp, Protocol::Tcp), None);
    }

    #[test]
    fn does_not_send_the_user_of_the_machine() {
        assert!(settings(Protocol::Http, None, "/x").contains("User http\n"));
        let paid = settings(Protocol::Tcp, Some("abc"), "/x");
        assert!(paid.contains("User abc+tcp\n") && paid.contains("HostName pro.pinggy.io\n"));
    }
}
