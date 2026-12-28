use std::collections::HashMap;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::timeout;

use crate::health::Probe;
use crate::lock;
use crate::traffic::Counter;

const BUFFER: usize = 64 * 1024;
/// UDP has no goodbye, so a visitor that is quiet this long is gone.
const QUIET: Duration = Duration::from_secs(60);
const VISITORS: usize = 1000;

/// Stands between the tunnel and an app that does not speak HTTP, to count what goes through. It stops when dropped.
pub(crate) struct Relay {
    pub address: SocketAddr,
    task: JoinHandle<()>,
}

impl Relay {
    pub async fn tcp(
        app: SocketAddr,
        counter: Arc<Counter>,
        probe: Arc<Probe>,
    ) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let address = listener.local_addr()?;
        let task = tokio::spawn(async move {
            let mut connections = JoinSet::new();
            loop {
                tokio::select! {
                    accepted = listener.accept() => {
                        if let Ok((visitor, _)) = accepted {
                            connections.spawn(connect(visitor, app, counter.clone(), probe.clone()));
                        }
                    }
                    Some(_) = connections.join_next() => {}
                }
            }
        });
        Ok(Self { address, task })
    }

    pub async fn udp(
        app: SocketAddr,
        counter: Arc<Counter>,
        probe: Arc<Probe>,
    ) -> io::Result<Self> {
        let socket = Arc::new(UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await?);
        let address = socket.local_addr()?;
        let task = tokio::spawn(async move {
            let visitors: Visitors = Arc::default();
            let mut answers = JoinSet::new();
            let mut buffer = vec![0; BUFFER];
            loop {
                tokio::select! {
                    // Windows reports here that an earlier answer did not arrive
                    received = socket.recv_from(&mut buffer) => {
                        let Ok((length, visitor)) = received else { continue };
                        if buffer[..length] == *probe.key.as_bytes() {
                            let _ = socket.send_to(&buffer[..length], visitor).await;
                            continue;
                        }
                        let known = lock(&visitors).get(&visitor).cloned();
                        let to_app = match known {
                            Some(to_app) => to_app,
                            None => {
                                if lock(&visitors).len() >= VISITORS {
                                    continue;
                                }
                                let Ok(to_app) = reach(app).await else { continue };
                                let to_app = Arc::new(to_app);
                                lock(&visitors).insert(visitor, to_app.clone());
                                counter.connection();
                                answers.spawn(answer(
                                    to_app.clone(), socket.clone(), visitor, visitors.clone(), counter.clone(),
                                ));
                                to_app
                            }
                        };
                        counter.received(length);
                        if to_app.send(&buffer[..length]).await.is_err() {
                            counter.failure();
                        }
                    }
                    Some(_) = answers.join_next() => {}
                }
            }
        });
        Ok(Self { address, task })
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.task.abort();
    }
}

type Visitors = Arc<Mutex<HashMap<SocketAddr, Arc<UdpSocket>>>>;

async fn connect(
    mut visitor: TcpStream,
    app: SocketAddr,
    counter: Arc<Counter>,
    probe: Arc<Probe>,
) {
    if probe.sent(&visitor).await {
        // Read first, or closing would lose the answer
        let mut key = vec![0; probe.key.len()];
        if visitor.read_exact(&mut key).await.is_ok() {
            let _ = visitor.write_all(&key).await;
        }
        return;
    }
    counter.connection();
    let Ok(mut app) = TcpStream::connect(app).await else {
        counter.failure();
        return;
    };
    let _ = (visitor.set_nodelay(true), app.set_nodelay(true));
    let (from_visitor, to_visitor) = visitor.split();
    let (from_app, to_app) = app.split();
    let _ = tokio::join!(
        carry(from_visitor, to_app, |bytes| counter.received(bytes)),
        carry(from_app, to_visitor, |bytes| counter.sent(bytes)),
    );
}

/// Counts while the connection is open, because some stay open for days.
async fn carry(
    mut from: impl AsyncRead + Unpin,
    mut to: impl AsyncWrite + Unpin,
    count: impl Fn(usize),
) -> io::Result<()> {
    let mut buffer = vec![0; BUFFER];
    let result = loop {
        match from.read(&mut buffer).await {
            Ok(0) => break Ok(()),
            Ok(length) => {
                if let Err(error) = to.write_all(&buffer[..length]).await {
                    break Err(error);
                }
                count(length);
            }
            Err(error) => break Err(error),
        }
    };
    // The other side may still have something to say
    let _ = to.shutdown().await;
    result
}

async fn reach(app: SocketAddr) -> io::Result<UdpSocket> {
    let any: SocketAddr = if app.is_ipv4() {
        ([127, 0, 0, 1], 0).into()
    } else {
        ([0, 0, 0, 0, 0, 0, 0, 1], 0).into()
    };
    let socket = UdpSocket::bind(any).await?;
    socket.connect(app).await?;
    Ok(socket)
}

/// Takes to a visitor what the app answers.
async fn answer(
    from_app: Arc<UdpSocket>,
    to_visitor: Arc<UdpSocket>,
    visitor: SocketAddr,
    visitors: Visitors,
    counter: Arc<Counter>,
) {
    let mut buffer = vec![0; BUFFER];
    while let Ok(Ok(length)) = timeout(QUIET, from_app.recv(&mut buffer)).await {
        counter.sent(length);
        if to_visitor
            .send_to(&buffer[..length], visitor)
            .await
            .is_err()
        {
            break;
        }
    }
    lock(&visitors).remove(&visitor);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn totals(counter: &Counter) -> (u64, u64, u64) {
        counter.take().iter().fold((0, 0, 0), |sum, (_, minute)| {
            (
                sum.0 + minute.requests,
                sum.1 + minute.received,
                sum.2 + minute.sent,
            )
        })
    }

    #[tokio::test]
    async fn carries_tcp_and_counts() {
        let app = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = app.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut stream, _) = app.accept().await.unwrap();
            let mut question = String::new();
            stream.read_to_string(&mut question).await.unwrap();
            stream
                .write_all(format!("{question}!").as_bytes())
                .await
                .unwrap();
        });
        let counter = Arc::new(Counter::default());
        let relay = Relay::tcp(address, counter.clone(), Arc::new(Probe::new()))
            .await
            .unwrap();
        let mut stream = TcpStream::connect(relay.address).await.unwrap();
        stream.write_all(b"hello").await.unwrap();
        // The app answers after the visitor stops talking
        stream.shutdown().await.unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).await.unwrap();
        assert_eq!(answer, "hello!");
        assert_eq!(totals(&counter), (1, 5, 6));
    }

    #[tokio::test]
    async fn carries_udp_to_each_visitor() {
        let app = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = app.local_addr().unwrap();
        tokio::spawn(async move {
            let mut buffer = [0; 64];
            while let Ok((length, from)) = app.recv_from(&mut buffer).await {
                app.send_to(&buffer[..length], from).await.unwrap();
            }
        });
        let counter = Arc::new(Counter::default());
        let relay = Relay::udp(address, counter.clone(), Arc::new(Probe::new()))
            .await
            .unwrap();
        let mut visitors = Vec::new();
        for _ in 0..2 {
            let visitor = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            visitor.connect(relay.address).await.unwrap();
            visitors.push(visitor);
        }
        for (visitor, word) in [(0, "one"), (1, "two"), (0, "six")] {
            let visitor = &visitors[visitor];
            visitor.send(word.as_bytes()).await.unwrap();
            let mut buffer = [0; 64];
            let length = timeout(Duration::from_secs(5), visitor.recv(&mut buffer))
                .await
                .unwrap()
                .unwrap();
            assert_eq!(&buffer[..length], word.as_bytes());
        }
        assert_eq!(totals(&counter), (2, 9, 9));
    }
}
