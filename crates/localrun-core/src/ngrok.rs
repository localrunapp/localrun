use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::time::Duration;

use ngrok::config::ForwarderBuilder;
use ngrok::forwarder::Forwarder;
use ngrok::tunnel::{EndpointInfo, TunnelCloser};
use ngrok::{Error, Session};
use tokio::sync::oneshot;
use tokio::time::timeout;
use url::Url;

use crate::way::Protocol;

const ANSWER_TIMEOUT: Duration = Duration::from_secs(20);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(3);

/// Keeps a tunnel open. It ends when the tunnel closes.
pub(crate) type Running = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Fails when ngrok does not accept the token.
pub(crate) async fn check(token: &str) -> Result<(), String> {
    let mut session = connect(token).await?;
    let _ = timeout(CLOSE_TIMEOUT, session.close()).await;
    Ok(())
}

/// Opens a tunnel inside LocalRun, without other programs. Answers its address and what keeps it open.
pub(crate) async fn open(
    token: &str,
    protocol: Protocol,
    address: Option<&str>,
    service: SocketAddr,
    stopped: oneshot::Receiver<()>,
) -> Result<(String, Running), String> {
    let session = connect(token).await?;
    match protocol {
        Protocol::Http => {
            let mut endpoint = session.http_endpoint();
            if let Some(address) = address {
                endpoint.domain(address);
            }
            start(session, endpoint, "http", service, stopped).await
        }
        Protocol::Tcp => {
            let mut endpoint = session.tcp_endpoint();
            if let Some(address) = address {
                endpoint.remote_addr(address);
            }
            start(session, endpoint, "tcp", service, stopped).await
        }
        Protocol::Tls => {
            let mut endpoint = session.tls_endpoint();
            if let Some(address) = address {
                endpoint.domain(address);
            }
            start(session, endpoint, "tcp", service, stopped).await
        }
        Protocol::Udp => Err("ngrok does not offer UDP".into()),
    }
}

async fn start<B>(
    session: Session,
    endpoint: B,
    scheme: &str,
    service: SocketAddr,
    stopped: oneshot::Receiver<()>,
) -> Result<(String, Running), String>
where
    B: ForwarderBuilder + Sync,
    B::Tunnel: EndpointInfo + TunnelCloser + Send + 'static,
{
    let service =
        Url::parse(&format!("{scheme}://{service}")).map_err(|error| error.to_string())?;
    let forwarder = timeout(ANSWER_TIMEOUT, endpoint.listen_and_forward(service))
        .await
        .map_err(|_| too_long())?
        .map_err(|error| explain(&error))?;
    let url = forwarder.url().to_string();
    Ok((url, Box::pin(hold(session, forwarder, stopped))))
}

async fn hold<T: TunnelCloser + Send>(
    mut session: Session,
    mut forwarder: Forwarder<T>,
    stopped: oneshot::Receiver<()>,
) {
    tokio::select! {
        _ = stopped => {}
        _ = forwarder.join() => {}
    }
    let close = async {
        let _ = forwarder.close().await;
        let _ = session.close().await;
    };
    let _ = timeout(CLOSE_TIMEOUT, close).await;
}

async fn connect(token: &str) -> Result<Session, String> {
    let mut builder = Session::builder();
    builder.authtoken(token);
    timeout(ANSWER_TIMEOUT, builder.connect())
        .await
        .map_err(|_| too_long())?
        .map_err(|error| explain(&error))
}

fn too_long() -> String {
    "ngrok took too long to answer".into()
}

/// The first line says what happened. The code is what the interface knows how to translate.
fn explain(error: &impl Error) -> String {
    let message = error.msg();
    let reason = message.lines().next().unwrap_or_default();
    match error.error_code() {
        Some(code) => format!("ngrok: {reason} ({code})"),
        None => format!("ngrok: {reason}"),
    }
}
