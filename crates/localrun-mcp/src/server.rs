use std::net::Ipv4Addr;
use std::sync::Arc;

use axum::extract::Request;
use axum::http::{header, StatusCode};
use axum::middleware::{from_fn, Next};
use axum::response::{IntoResponse, Response};
use axum::Router;
use localrun_core::Engine;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::tools::Tools;
use crate::Approvals;

/// Always the same, because agents keep the address in their settings.
pub const PORT: u16 = 47474;

/// Answers agents until it is dropped.
pub struct Server {
    pub url: String,
    task: JoinHandle<()>,
}

impl Server {
    pub async fn start(
        port: u16,
        token: &str,
        engine: Arc<Engine>,
        approvals: Arc<Approvals>,
    ) -> Result<Self, String> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .await
            .map_err(|error| format!("Port {port} is not available: {error}"))?;
        let address = listener.local_addr().map_err(|error| error.to_string())?;
        let tools = Tools { engine, approvals };
        let config = StreamableHttpServerConfig::default()
            .with_legacy_session_mode(false)
            .with_json_response(true)
            // No web page has a reason to connect
            .enforce_origin_validation();
        let service = StreamableHttpService::new(
            move || Ok(tools.clone()),
            Arc::new(LocalSessionManager::default()),
            config,
        );
        let expected = format!("Bearer {token}");
        let router =
            Router::new()
                .route_service("/mcp", service)
                .layer(from_fn(move |request, next| {
                    authorize(expected.clone(), request, next)
                }));
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        Ok(Self {
            url: format!("http://{address}/mcp"),
            task,
        })
    }
}

impl Server {
    /// Leaves the port free.
    pub async fn stop(mut self) {
        self.task.abort();
        let _ = (&mut self.task).await;
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn authorize(expected: String, request: Request, next: Next) -> Response {
    let given = request.headers().get(header::AUTHORIZATION);
    if given.is_some_and(|given| given.as_bytes() == expected.as_bytes()) {
        next.run(request).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}

#[cfg(test)]
mod tests {
    use localrun_core::{Protocol, Provider};

    use super::*;
    use crate::approvals::Approval;
    use serde_json::{json, Value};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn shop() -> Approval {
        Approval {
            id: 0,
            app: "shop".into(),
            port: 3000,
            host: None,
            provider: Provider::default(),
            protocol: Protocol::default(),
        }
    }

    async fn start(approvals: Arc<Approvals>) -> Server {
        Server::start(0, "secret", Arc::default(), approvals)
            .await
            .unwrap()
    }

    async fn call(server: &Server, token: &str, method: &str, params: Value) -> (u16, Value) {
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        let response = reqwest::Client::new()
            .post(&server.url)
            .bearer_auth(token)
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", "2025-06-18")
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = response.status().as_u16();
        (status, response.json().await.unwrap_or_default())
    }

    #[tokio::test]
    async fn needs_the_token() {
        let server = start(Arc::new(Approvals::new(|| {}))).await;
        assert_eq!(call(&server, "other", "tools/list", json!({})).await.0, 401);
        let (status, answer) = call(&server, "secret", "tools/list", json!({})).await;
        assert_eq!(status, 200, "{answer}");
        let tools = answer["result"]["tools"].as_array().unwrap();
        let mut names: Vec<_> = tools
            .iter()
            .map(|tool| tool["name"].as_str().unwrap())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "all_traffic",
                "app_traffic",
                "list_apps",
                "publish_app",
                "publish_options",
                "unpublish_app"
            ]
        );
    }

    #[tokio::test]
    async fn introduces_itself() {
        let server = start(Arc::new(Approvals::new(|| {}))).await;
        let hello = json!({
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": { "name": "test", "version": "1" },
        });
        let (_, answer) = call(&server, "secret", "initialize", hello).await;
        assert_eq!(answer["result"]["serverInfo"]["name"], "localrun");
    }

    #[tokio::test]
    async fn does_not_publish_what_does_not_run() {
        let server = start(Arc::new(Approvals::new(|| {}))).await;
        let publish = json!({ "name": "publish_app", "arguments": { "port": 9 } });
        let (_, answer) = call(&server, "secret", "tools/call", publish).await;
        assert_eq!(answer["result"]["isError"], true);
    }

    #[tokio::test]
    async fn does_not_ask_for_what_no_provider_offers() {
        let approvals = Arc::new(Approvals::new(|| panic!("it asked")));
        let server = start(approvals).await;
        let arguments = json!({ "port": 9, "protocol": "udp", "provider": "cloudflare" });
        let publish = json!({ "name": "publish_app", "arguments": arguments });
        let (_, answer) = call(&server, "secret", "tools/call", publish).await;
        let text = answer["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("does not offer"), "{text}");
    }

    #[tokio::test]
    async fn waits_for_the_answer_of_the_user() {
        let approvals = Arc::new(Approvals::new(|| {}));
        for allowed in [true, false] {
            let asked = {
                let approvals = approvals.clone();
                tokio::spawn(async move { approvals.ask(shop()).await })
            };
            while approvals.list().is_empty() {
                tokio::task::yield_now().await;
            }
            approvals.answer(approvals.list()[0].id, allowed);
            assert_eq!(asked.await.unwrap(), allowed);
        }
        // An agent that leaves takes its question with it
        let asked = {
            let approvals = approvals.clone();
            tokio::spawn(async move { approvals.ask(shop()).await })
        };
        while approvals.list().is_empty() {
            tokio::task::yield_now().await;
        }
        asked.abort();
        let _ = asked.await;
        assert!(approvals.list().is_empty());
    }

    #[tokio::test]
    async fn rejects_web_pages() {
        let server = start(Arc::new(Approvals::new(|| {}))).await;
        let address = server
            .url
            .trim_start_matches("http://")
            .trim_end_matches("/mcp");
        let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
        let request = format!(
            "POST /mcp HTTP/1.1\r\nhost: {address}\r\norigin: https://evil.example\r\nauthorization: Bearer secret\r\nconnection: close\r\ncontent-length: 0\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).await.unwrap();
        assert!(answer.starts_with("HTTP/1.1 403"), "{answer}");
    }
}
