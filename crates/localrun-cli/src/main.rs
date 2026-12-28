use std::process::ExitCode;
use std::time::Duration;

use clap::{Parser, Subcommand, ValueEnum};
use localrun_core::{Engine, Plan, Protocol, Provider, Way, Who};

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
    /// What the app speaks
    #[arg(short, long, value_enum, default_value = "http")]
    protocol: Kind,
    /// Who opens the tunnel. By default, one that is ready for the protocol
    #[arg(short, long, value_enum)]
    with: Option<With>,
    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// List the apps running on this machine
    Ls,
}

#[derive(Clone, Copy, ValueEnum)]
enum Kind {
    Http,
    Tcp,
    Tls,
    Udp,
}

impl From<Kind> for Protocol {
    fn from(value: Kind) -> Self {
        match value {
            Kind::Http => Self::Http,
            Kind::Tcp => Self::Tcp,
            Kind::Tls => Self::Tls,
            Kind::Udp => Self::Udp,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum With {
    Cloudflare,
    Ngrok,
    Pinggy,
}

impl From<With> for Provider {
    fn from(value: With) -> Self {
        match value {
            With::Cloudflare => Self::Cloudflare,
            With::Ngrok => Self::Ngrok,
            With::Pinggy => Self::Pinggy,
        }
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let arguments = Arguments::parse();
    let result = match (arguments.command, arguments.port) {
        (Some(Action::Ls), _) => {
            list().await;
            Ok(())
        }
        (None, Some(port)) => publish(port, arguments.protocol, arguments.with).await,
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

async fn publish(port: u16, protocol: Kind, provider: Option<With>) -> Result<(), String> {
    let engine = Engine::temporary();
    let way = engine.way(port, Some(protocol.into()), provider.map(Into::into))?;
    if let Some(notice) = notice(&engine, &way) {
        println!("{notice}");
    }
    println!("Opening a tunnel to localhost:{port}...");
    let url = tokio::select! {
        url = engine.publish_by(port, way, Who::User) => url?,
        _ = stop_requested() => return Ok(()),
    };
    // Kept open because some systems lose the text when the clipboard closes
    let mut clipboard = arboard::Clipboard::new().ok();
    let copied = clipboard
        .as_mut()
        .is_some_and(|clipboard| clipboard.set_text(&url).is_ok());
    println!("\n  {url}\n");
    println!(
        "{}Press Ctrl+C to close it.",
        if copied { "Copied. " } else { "" }
    );

    let closed = async {
        while engine.is_open(port) {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    };
    let result = tokio::select! {
        _ = stop_requested() => Ok(()),
        _ = closed => Err("The tunnel closed".into()),
        _ = engine.keep_history() => Ok(()),
    };
    engine.close_all().await;
    result
}

/// What the user should know before opening the tunnel.
fn notice(engine: &Engine, way: &Way) -> Option<&'static str> {
    let offers = engine.offers();
    let offer = offers
        .iter()
        .find(|offer| offer.provider == way.provider && offer.protocol == way.protocol)?;
    match offer.plan {
        Plan::Hour => Some("Free tunnels of Pinggy close after 60 minutes, and their address shows your public IP."),
        Plan::Card => Some("ngrok asks for a payment card in your account for this, even in its free plan."),
        Plan::Paid => Some("This needs a paid plan of the provider."),
        _ => None,
    }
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
