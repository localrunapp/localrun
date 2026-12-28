use std::convert::Infallible;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Instant;

use bytes::Bytes;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full};
use hyper::body::{Body, Incoming};
use hyper::header::{HeaderMap, HeaderValue, CACHE_CONTROL, HOST, USER_AGENT};
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::task::{JoinHandle, JoinSet};

use crate::health::{self, Probe};
use crate::traffic::{Counter, Visitor};

type Content = BoxBody<Bytes, hyper::Error>;

/// Stands between the tunnel and the app to count what goes through. It stops when dropped.
pub(crate) struct Proxy {
    pub address: SocketAddr,
    task: JoinHandle<()>,
}

impl Proxy {
    pub async fn start(
        app: SocketAddr,
        counter: Arc<Counter>,
        probe: Arc<Probe>,
    ) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let address = listener.local_addr()?;
        let task = tokio::spawn(async move {
            // Dropped with the task, so no connection outlives the tunnel
            let mut connections = JoinSet::new();
            loop {
                tokio::select! {
                    accepted = listener.accept() => {
                        if let Ok((stream, _)) = accepted {
                            connections.spawn(serve(stream, app, counter.clone(), probe.clone()));
                        }
                    }
                    Some(_) = connections.join_next() => {}
                }
            }
        });
        Ok(Self { address, task })
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve(stream: TcpStream, app: SocketAddr, counter: Arc<Counter>, probe: Arc<Probe>) {
    let service = service_fn(|request| {
        let (counter, probe) = (counter.clone(), probe.clone());
        async move {
            Ok::<_, Infallible>(match recognize(&request, &probe) {
                Some(answer) => answer,
                None => answer(request, app, counter).await,
            })
        }
    });
    let _ = hyper::server::conn::http1::Builder::new()
        .preserve_header_case(true)
        .serve_connection(TokioIo::new(stream), service)
        .with_upgrades()
        .await;
}

/// Answers the visits of LocalRun itself.
fn recognize(request: &Request<Incoming>, probe: &Probe) -> Option<Response<Content>> {
    let key = request.headers().get(health::HEADER)?;
    if *key != probe.key {
        return None;
    }
    let mut response = Response::new(Full::default().map_err(|never| match never {}).boxed());
    response.headers_mut().insert(health::HEADER, key.clone());
    let no_store = HeaderValue::from_static("no-store");
    response.headers_mut().insert(CACHE_CONTROL, no_store);
    Some(response)
}

async fn answer(
    request: Request<Incoming>,
    app: SocketAddr,
    counter: Arc<Counter>,
) -> Response<Content> {
    let started = Instant::now();
    let visitor = visitor(request.headers());
    let method = request.method().to_string();
    let path = request.uri().path().to_string();
    let response = forward(request, app, &counter).await.unwrap_or_else(|_| {
        let text = "The app is not answering";
        let mut response = Response::new(Full::from(text).map_err(|never| match never {}).boxed());
        *response.status_mut() = StatusCode::BAD_GATEWAY;
        response
    });
    counter.request(
        &visitor,
        &method,
        &path,
        response.status().as_u16(),
        started.elapsed(),
    );
    response
}

async fn forward(
    mut request: Request<Incoming>,
    app: SocketAddr,
    counter: &Arc<Counter>,
) -> Result<Response<Content>, Box<dyn std::error::Error + Send + Sync>> {
    let stream = TcpStream::connect(app).await?;
    let _ = stream.set_nodelay(true);
    let (mut sender, connection) = hyper::client::conn::http1::Builder::new()
        .preserve_header_case(true)
        .handshake(TokioIo::new(stream))
        .await?;
    tokio::spawn(connection.with_upgrades());

    // Development servers reject requests for addresses they do not know
    let host = HeaderValue::from_str(&format!("localhost:{}", app.port()))?;
    request.headers_mut().insert(HOST, host);
    let visitor_side = hyper::upgrade::on(&mut request);
    let received = counter.clone();
    let request = request.map(|body| counted(body, move |bytes| received.received(bytes)));

    let mut response = sender.send_request(request).await?;
    if response.status() == StatusCode::SWITCHING_PROTOCOLS {
        let app_side = hyper::upgrade::on(&mut response);
        let counter = counter.clone();
        tokio::spawn(async move {
            if let (Ok(visitor), Ok(app)) = tokio::join!(visitor_side, app_side) {
                let (mut visitor, mut app) = (TokioIo::new(visitor), TokioIo::new(app));
                if let Ok((received, sent)) = copy_bidirectional(&mut visitor, &mut app).await {
                    counter.received(received as usize);
                    counter.sent(sent as usize);
                }
            }
        });
    }
    let sent = counter.clone();
    Ok(response.map(|body| counted(body, move |bytes| sent.sent(bytes))))
}

fn counted<B>(body: B, count: impl Fn(usize) + Send + Sync + 'static) -> Content
where
    B: Body<Data = Bytes, Error = hyper::Error> + Send + Sync + 'static,
{
    body.map_frame(move |frame| {
        if let Some(data) = frame.data_ref() {
            count(data.len());
        }
        frame
    })
    .boxed()
}

/// Every provider adds the address of the visitor, and Cloudflare also the country.
fn visitor(headers: &HeaderMap) -> Visitor {
    let text = |name: &str| {
        let value = headers.get(name)?.to_str().ok()?;
        Some(value.to_string())
    };
    Visitor {
        ip: text("cf-connecting-ip").or_else(|| {
            let addresses = text("x-forwarded-for")?;
            Some(addresses.split(',').next()?.trim().to_string())
        }),
        // XX is an unknown country and T1 is Tor
        country: text("cf-ipcountry").filter(|country| country != "XX" && country != "T1"),
        agent: text(USER_AGENT.as_str()).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traffic::{Kind, Minute};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// An app that answers always the same and returns what it was asked.
    async fn app(answer: &'static str) -> (SocketAddr, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = vec![0; 2048];
            let length = stream.read(&mut request).await.unwrap();
            stream.write_all(answer.as_bytes()).await.unwrap();
            // Echoes what comes after an upgrade
            let mut more = [0; 64];
            if let Ok(length @ 1..) = stream.read(&mut more).await {
                stream.write_all(&more[..length]).await.unwrap();
            }
            String::from_utf8_lossy(&request[..length]).into_owned()
        });
        (address, task)
    }

    async fn ask(proxy: &Proxy, request: &str) -> (TcpStream, String) {
        let mut stream = TcpStream::connect(proxy.address).await.unwrap();
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut answer = vec![0; 2048];
        let length = stream.read(&mut answer).await.unwrap();
        (
            stream,
            String::from_utf8_lossy(&answer[..length]).into_owned(),
        )
    }

    #[tokio::test]
    async fn forwards_and_counts() {
        let (address, asked) = app("HTTP/1.1 201 Created\r\ncontent-length: 2\r\n\r\nok").await;
        let counter = Arc::new(Counter::default());
        let proxy = Proxy::start(address, counter.clone(), Arc::new(Probe::new()))
            .await
            .unwrap();
        let request = "GET /cart?token=1 HTTP/1.1\r\nHost: shop.example.com\r\nCF-IPCountry: CL\r\nCF-Connecting-IP: 1.1.1.1\r\nConnection: close\r\n\r\n";
        let (_, answer) = ask(&proxy, request).await;
        assert!(
            answer.starts_with("HTTP/1.1 201") && answer.ends_with("ok"),
            "{answer}"
        );
        let asked = asked.await.unwrap();
        assert!(
            asked.contains(&format!("localhost:{}", address.port())),
            "{asked}"
        );
        assert!(asked.starts_with("GET /cart?token=1 "));
        let taken = counter.take();
        let sum =
            |value: fn(&Minute) -> u64| taken.iter().map(|(_, minute)| value(minute)).sum::<u64>();
        assert_eq!(
            (sum(|minute| minute.requests), sum(|minute| minute.sent)),
            (1, 2)
        );
        assert_eq!(counter.recent()[0].path, "/cart");
        let mut names = taken.iter().flat_map(|(_, minute)| minute.counts.keys());
        assert!(names.any(|name| *name == (Kind::Country, "CL".into())));
    }

    #[tokio::test]
    async fn carries_web_sockets() {
        let (address, _asked) = app(
            "HTTP/1.1 101 Switching Protocols\r\nconnection: upgrade\r\nupgrade: websocket\r\n\r\n",
        )
        .await;
        let proxy = Proxy::start(address, Arc::default(), Arc::new(Probe::new()))
            .await
            .unwrap();
        let request =
            "GET /hmr HTTP/1.1\r\nHost: a\r\nConnection: upgrade\r\nUpgrade: websocket\r\n\r\n";
        let (mut stream, answer) = ask(&proxy, request).await;
        assert!(answer.starts_with("HTTP/1.1 101"), "{answer}");
        stream.write_all(b"hello").await.unwrap();
        let mut echo = [0; 5];
        stream.read_exact(&mut echo).await.unwrap();
        assert_eq!(&echo, b"hello");
    }

    #[tokio::test]
    async fn answers_when_the_app_is_down() {
        let counter = Arc::new(Counter::default());
        let proxy = Proxy::start(
            "127.0.0.1:9".parse().unwrap(),
            counter.clone(),
            Arc::new(Probe::new()),
        )
        .await
        .unwrap();
        let (_, answer) = ask(&proxy, "GET / HTTP/1.1\r\nHost: a\r\n\r\n").await;
        assert!(answer.starts_with("HTTP/1.1 502"), "{answer}");
        let errors: u64 = counter.take().iter().map(|(_, minute)| minute.errors).sum();
        assert_eq!(errors, 1);
    }

    #[test]
    fn knows_the_visitor_of_any_provider() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("2.2.2.2, 10.0.0.1"),
        );
        assert_eq!(visitor(&headers).ip.as_deref(), Some("2.2.2.2"));
        headers.insert("cf-connecting-ip", HeaderValue::from_static("1.1.1.1"));
        assert_eq!(visitor(&headers).ip.as_deref(), Some("1.1.1.1"));
    }
}
