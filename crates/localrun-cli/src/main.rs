use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::process::ExitCode;
use std::time::Duration;

use clap::{Parser, Subcommand};
use localrun_core::{Engine, Tunnel};
use tokio::net::TcpStream;

/// Give your localhost a public address.
#[derive(Parser)]
#[command(
    version,
    args_conflicts_with_subcommands = true,
    arg_required_else_help = true
)]
struct Arguments {
    /// Port of the app to publish
    port: Option<u16>,
    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// List the apps running on this machine
    Ls,
}

#[tokio::main]
async fn main() -> ExitCode {
    let arguments = Arguments::parse();
    let result = match (arguments.command, arguments.port) {
        (Some(Action::Ls), _) => {
            list().await;
            Ok(())
        }
        (None, Some(port)) => publish(port).await,
        (None, None) => Ok(()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn list() {
    let apps = Engine::default().apps().await;
    if apps.is_empty() {
        println!("No apps found on this machine");
    }
    let width = apps
        .iter()
        .map(|view| view.app.name.len())
        .max()
        .unwrap_or(0);
    for view in apps {
        println!(
            "{:<width$}  {:<5}  {}",
            view.app.name, view.port, view.app.runs_on
        );
    }
}

async fn publish(port: u16) -> Result<(), String> {
    let address = find_app(port)
        .await
        .ok_or_else(|| format!("No app answers on port {port}"))?;
    println!("Opening a tunnel to localhost:{port}...");
    let tunnel = tokio::select! {
        tunnel = Tunnel::open(address) => tunnel?,
        _ = stop_requested() => return Ok(()),
    };
    // Kept open because some systems lose the text when the clipboard closes
    let mut clipboard = arboard::Clipboard::new().ok();
    let copied = clipboard
        .as_mut()
        .is_some_and(|clipboard| clipboard.set_text(&tunnel.url).is_ok());
    println!("\n  {}\n", tunnel.url);
    println!(
        "{}Press Ctrl+C to close it.",
        if copied { "Copied. " } else { "" }
    );

    let stop = stop_requested();
    tokio::pin!(stop);
    while tunnel.is_alive() {
        tokio::select! {
            _ = &mut stop => {
                tunnel.close().await;
                return Ok(());
            }
            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
    }
    Err("The tunnel closed".into())
}

/// Ctrl+C, or the terminal or the system closing the program.
async fn stop_requested() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        if let (Ok(mut terminate), Ok(mut hangup)) = (
            signal(SignalKind::terminate()),
            signal(SignalKind::hangup()),
        ) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = terminate.recv() => {}
                _ = hangup.recv() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

async fn find_app(port: u16) -> Option<SocketAddr> {
    for ip in [Ipv4Addr::LOCALHOST.into(), Ipv6Addr::LOCALHOST.into()] {
        let address = SocketAddr::new(ip, port);
        if TcpStream::connect(address).await.is_ok() {
            return Some(address);
        }
    }
    None
}
