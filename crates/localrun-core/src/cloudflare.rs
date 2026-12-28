use std::time::Duration;

use reqwest::{Client, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

pub(crate) const API: &str = "https://api.cloudflare.com/client/v4";
const TIMEOUT: Duration = Duration::from_secs(20);
const ZONES_PER_PAGE: usize = 50;
/// Marks in Cloudflare what LocalRun created.
const COMMENT: &str = "Created by LocalRun";

/// The part of the API of Cloudflare that gives an app a fixed address.
pub(crate) struct Cloudflare {
    api: String,
    token: String,
    client: Client,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Zone {
    pub id: String,
    pub name: String,
    pub account: ZoneAccount,
    #[serde(default)]
    pub name_servers: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ZoneAccount {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Record {
    pub id: String,
    pub content: String,
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    success: bool,
    #[serde(default)]
    errors: Vec<Problem>,
    #[serde(default)]
    result: Value,
}

#[derive(Deserialize)]
struct Problem {
    message: String,
}

#[derive(Debug)]
pub(crate) struct Failure {
    status: Option<StatusCode>,
    message: String,
}

impl Failure {
    pub fn is_missing(&self) -> bool {
        self.status == Some(StatusCode::NOT_FOUND)
    }

    pub fn is_forbidden(&self) -> bool {
        matches!(
            self.status,
            Some(StatusCode::FORBIDDEN | StatusCode::UNAUTHORIZED | StatusCode::BAD_REQUEST)
        )
    }
}

impl From<Failure> for String {
    fn from(failure: Failure) -> Self {
        format!("Cloudflare: {}", failure.message)
    }
}

impl From<reqwest::Error> for Failure {
    fn from(error: reqwest::Error) -> Self {
        let message = if error.is_timeout() {
            "it took too long to answer"
        } else if error.is_connect() {
            "there is no connection"
        } else {
            "it gave an answer that LocalRun does not understand"
        };
        Self {
            status: error.status(),
            message: message.into(),
        }
    }
}

type Outcome<T> = Result<T, Failure>;

impl Cloudflare {
    pub fn new(api: &str, token: &str) -> Self {
        Self {
            api: api.into(),
            token: token.into(),
            client: Client::builder()
                .timeout(TIMEOUT)
                .build()
                .unwrap_or_default(),
        }
    }

    pub async fn zones(&self) -> Outcome<Vec<Zone>> {
        let mut zones = Vec::new();
        for page in 1.. {
            let path = format!("/zones?per_page={ZONES_PER_PAGE}&page={page}");
            let found: Vec<Zone> = self.get(&path).await?;
            let last = found.len() < ZONES_PER_PAGE;
            zones.extend(found);
            if last {
                break;
            }
        }
        Ok(zones)
    }

    /// Fails when the token cannot see the tunnels of the account.
    pub async fn check_tunnels(&self, account: &str) -> Outcome<()> {
        let path = format!("/accounts/{account}/cfd_tunnel?per_page=1");
        self.get::<Value>(&path).await.map(drop)
    }

    pub async fn records(&self, zone: &str, host: &str) -> Outcome<Vec<Record>> {
        self.get(&format!("/zones/{zone}/dns_records?name={host}"))
            .await
    }

    pub async fn create_record(&self, zone: &str, host: &str, target: &str) -> Outcome<()> {
        let body = json!({
            "type": "CNAME", "name": host, "content": target, "proxied": true, "comment": COMMENT,
        });
        let path = format!("/zones/{zone}/dns_records");
        self.send::<Value>(Method::POST, &path, Some(body))
            .await
            .map(drop)
    }

    pub async fn delete_record(&self, zone: &str, record: &str) -> Outcome<()> {
        let path = format!("/zones/{zone}/dns_records/{record}");
        self.send::<Value>(Method::DELETE, &path, None)
            .await
            .map(drop)
    }

    pub async fn create_tunnel(&self, account: &str, name: &str) -> Outcome<String> {
        #[derive(Deserialize)]
        struct Created {
            id: String,
        }
        let body = json!({ "name": name, "config_src": "cloudflare" });
        let path = format!("/accounts/{account}/cfd_tunnel");
        let created: Created = self.send(Method::POST, &path, Some(body)).await?;
        Ok(created.id)
    }

    /// What `cloudflared` needs to open the tunnel.
    pub async fn tunnel_token(&self, account: &str, tunnel: &str) -> Outcome<String> {
        self.get(&format!("/accounts/{account}/cfd_tunnel/{tunnel}/token"))
            .await
    }

    pub async fn route(
        &self,
        account: &str,
        tunnel: &str,
        host: &str,
        service: &str,
    ) -> Outcome<()> {
        let body = json!({ "config": { "ingress": [
            { "hostname": host, "service": service },
            { "service": "http_status:404" },
        ] } });
        let path = format!("/accounts/{account}/cfd_tunnel/{tunnel}/configurations");
        self.send::<Value>(Method::PUT, &path, Some(body))
            .await
            .map(drop)
    }

    pub async fn delete_tunnel(&self, account: &str, tunnel: &str) -> Outcome<()> {
        let path = format!("/accounts/{account}/cfd_tunnel/{tunnel}");
        self.send::<Value>(Method::DELETE, &path, None)
            .await
            .map(drop)
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Outcome<T> {
        self.send(Method::GET, path, None).await
    }

    async fn send<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Outcome<T> {
        let mut request = self
            .client
            .request(method, format!("{}{path}", self.api))
            .bearer_auth(&self.token);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await?;
        let status = response.status();
        let answer: Answer = response.json().await.map_err(|error| Failure {
            status: Some(status),
            ..error.into()
        })?;
        if !answer.success {
            let messages: Vec<_> = answer
                .errors
                .into_iter()
                .map(|problem| problem.message)
                .collect();
            return Err(Failure {
                status: Some(status),
                message: if messages.is_empty() {
                    status.to_string()
                } else {
                    messages.join(". ")
                },
            });
        }
        serde_json::from_value(answer.result).map_err(|_| Failure {
            status: Some(status),
            message: "it gave an answer that LocalRun does not understand".into(),
        })
    }
}
