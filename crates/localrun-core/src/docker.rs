use std::process::Stdio;
use std::time::Duration;

use serde::Deserialize;
use tokio::process::Command;
use tokio::time::timeout;

use crate::programs;

const TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, PartialEq)]
pub struct Container {
    pub name: String,
    pub image: String,
    pub port: u16,
}

#[derive(Deserialize)]
struct Row {
    #[serde(rename = "Names")]
    names: String,
    #[serde(rename = "Image")]
    image: String,
    #[serde(rename = "Ports")]
    ports: String,
}

/// Containers with a port open on this machine. Empty when Docker is missing or stopped.
pub async fn containers() -> Vec<Container> {
    let Some(docker) = programs::find("docker") else {
        return Vec::new();
    };
    let mut command = Command::new(docker);
    command
        .args(["ps", "--format", "{{json .}}"])
        .stdin(Stdio::null())
        .kill_on_drop(true);
    match timeout(TIMEOUT, command.output()).await {
        Ok(Ok(output)) if output.status.success() => {
            parse(&String::from_utf8_lossy(&output.stdout))
        }
        _ => Vec::new(),
    }
}

fn parse(output: &str) -> Vec<Container> {
    output
        .lines()
        .filter_map(|line| serde_json::from_str::<Row>(line).ok())
        .flat_map(|row| {
            published_ports(&row.ports)
                .into_iter()
                .map(move |port| Container {
                    name: row.names.clone(),
                    image: row.image.clone(),
                    port,
                })
        })
        .collect()
}

/// Reads `0.0.0.0:8080->80/tcp, [::]:8080->80/tcp, 5432/tcp`.
fn published_ports(ports: &str) -> Vec<u16> {
    let mut found: Vec<u16> = ports
        .split(", ")
        .filter(|entry| entry.ends_with("/tcp"))
        .filter_map(|entry| entry.split_once("->"))
        .filter_map(|(host, _)| host.rsplit(':').next()?.parse().ok())
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_published_port_once() {
        let ports = "0.0.0.0:8000->8000/tcp, [::]:8000->8000/tcp, 127.0.0.1:3006->3006/tcp";
        assert_eq!(published_ports(ports), [3006, 8000]);
    }

    #[test]
    fn ignores_ports_that_are_not_open_on_the_machine() {
        assert!(published_ports("5432/tcp").is_empty());
        assert!(published_ports("0.0.0.0:53->53/udp").is_empty());
        assert!(published_ports("").is_empty());
    }

    #[test]
    fn skips_lines_it_does_not_understand() {
        let output = "warning\n{\"Names\":\"grafana\",\"Image\":\"grafana/grafana\",\"Ports\":\"0.0.0.0:3001->3000/tcp\"}";
        let expected = Container {
            name: "grafana".into(),
            image: "grafana/grafana".into(),
            port: 3001,
        };
        assert_eq!(parse(output), [expected]);
    }
}
