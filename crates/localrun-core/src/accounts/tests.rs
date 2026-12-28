use std::convert::Infallible;
use std::sync::Arc;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use serde_json::{json, Value};
use tokio::net::TcpListener;

use super::*;

/// What a Cloudflare account holds.
#[derive(Default)]
struct Fake {
    records: Vec<(String, String, String)>,
    tunnels: Vec<String>,
    services: Vec<String>,
    created: usize,
    without_tunnels: bool,
}

type Shared = Arc<Mutex<Fake>>;

/// How many tunnels and records there are.
fn held(fake: &Shared) -> (usize, usize) {
    let fake = lock(fake);
    (fake.tunnels.len(), fake.records.len())
}

fn respond(fake: &Shared, method: &str, path: &str, query: &str, body: Value) -> (u16, Value) {
    let mut fake = lock(fake);
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    let denied = (403, json!("Authentication error"));
    let missing = (404, json!("Not found"));
    match (method, parts.as_slice()) {
        ("GET", ["zones"]) => (
            200,
            json!([{
                "id": "zone1", "name": "example.com", "account": { "id": "acc1", "name": "Ana" },
                "name_servers": ["ana.ns.cloudflare.com"],
            }]),
        ),
        ("GET", ["accounts", _, "cfd_tunnel"]) if fake.without_tunnels => denied,
        ("GET", ["accounts", _, "cfd_tunnel"]) => (200, json!([])),
        ("GET", ["zones", _, "dns_records"]) => {
            let host = query.trim_start_matches("name=");
            let found = fake.records.iter().filter(|record| record.1 == host);
            (
                200,
                found
                    .map(|(id, _, content)| json!({ "id": id, "content": content }))
                    .collect(),
            )
        }
        ("POST", ["zones", _, "dns_records"]) => {
            fake.created += 1;
            let text = |name: &str| body[name].as_str().unwrap().to_string();
            assert_eq!(
                (body["type"].as_str(), body["proxied"].as_bool()),
                (Some("CNAME"), Some(true))
            );
            let record = (
                format!("rec{}", fake.created),
                text("name"),
                text("content"),
            );
            fake.records.push(record);
            (200, json!({}))
        }
        ("DELETE", ["zones", _, "dns_records", id]) => {
            fake.records.retain(|record| record.0 != *id);
            (200, json!({}))
        }
        ("POST", ["accounts", _, "cfd_tunnel"]) => {
            fake.created += 1;
            let id = format!("tunnel{}", fake.created);
            fake.tunnels.push(id.clone());
            (200, json!({ "id": id }))
        }
        ("GET", ["accounts", _, "cfd_tunnel", id, "token"]) => {
            if !fake.tunnels.iter().any(|tunnel| tunnel == id) {
                return missing;
            }
            (200, json!(format!("token of {id}")))
        }
        ("PUT", ["accounts", _, "cfd_tunnel", _, "configurations"]) => {
            let rules = &body["config"]["ingress"];
            assert_eq!(rules[1]["service"], "http_status:404");
            fake.services
                .push(format!("{} {}", rules[0]["hostname"], rules[0]["service"]));
            (200, json!({}))
        }
        ("DELETE", ["accounts", _, "cfd_tunnel", id]) => {
            fake.tunnels.retain(|tunnel| tunnel != id);
            (200, json!({}))
        }
        _ => missing,
    }
}

async fn start(fake: Shared) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let fake = fake.clone();
            let service = service_fn(move |request: Request<Incoming>| {
                let fake = fake.clone();
                async move {
                    let (parts, body) = request.into_parts();
                    let body = body.collect().await.unwrap().to_bytes();
                    let body = serde_json::from_slice(&body).unwrap_or_default();
                    let (status, result) = if parts.headers["authorization"] == "Bearer good" {
                        let query = parts.uri.query().unwrap_or_default();
                        respond(&fake, parts.method.as_str(), parts.uri.path(), query, body)
                    } else {
                        (403, json!("Invalid token"))
                    };
                    let answer = if status == 200 {
                        json!({ "success": true, "errors": [], "result": result })
                    } else {
                        json!({ "success": false, "errors": [{ "message": result }], "result": null })
                    };
                    let mut response = Response::new(Full::new(Bytes::from(answer.to_string())));
                    *response.status_mut() = status.try_into().unwrap();
                    Ok::<_, Infallible>(response)
                }
            });
            tokio::spawn(
                hyper::server::conn::http1::Builder::new()
                    .serve_connection(TokioIo::new(stream), service),
            );
        }
    });
    api
}

async fn connected() -> (Shared, Accounts) {
    let fake = Shared::default();
    let accounts = Accounts::at(&start(fake.clone()).await, None);
    accounts.add(" good\n").await.unwrap();
    (fake, accounts)
}

const SERVICE: &str = "http://127.0.0.1:4000";

#[tokio::test]
async fn publishes_on_a_domain_and_cleans_up() {
    let (fake, accounts) = connected().await;
    assert_eq!(accounts.list()[0].domains, ["example.com"]);
    assert_eq!(
        accounts.assign(3000, "Shop", "example.com").await.unwrap(),
        "shop.example.com"
    );
    assert!(
        lock(&fake).tunnels.is_empty(),
        "nothing is created before publishing"
    );

    let route = accounts.route(3000, SERVICE).await.unwrap().unwrap();
    assert_eq!(
        (route.host.as_str(), route.token.as_str()),
        ("shop.example.com", "token of tunnel1")
    );
    assert_eq!(route.name_server.as_deref(), Some("ana.ns.cloudflare.com"));
    assert_eq!(lock(&fake).records[0].2, "tunnel1.cfargotunnel.com");
    assert_eq!(
        lock(&fake).services,
        [format!("\"shop.example.com\" \"{SERVICE}\"")]
    );

    accounts.route(3000, SERVICE).await.unwrap();
    assert_eq!(held(&fake), (1, 1), "it is reused");

    accounts.release(3000).await.unwrap();
    assert_eq!(held(&fake), (0, 0));
    assert_eq!(accounts.host(3000), None);
    assert!(accounts.route(3000, SERVICE).await.unwrap().is_none());
}

#[tokio::test]
async fn never_replaces_a_record_of_the_user() {
    let (fake, accounts) = connected().await;
    let mail = (
        "mine".to_string(),
        "mail.example.com".to_string(),
        "10.0.0.1".to_string(),
    );
    lock(&fake).records.push(mail.clone());
    assert!(accounts
        .assign(3000, "mail", "example.com")
        .await
        .unwrap_err()
        .contains("already in use"));

    // The record appears after the address was chosen, and later while it is published
    accounts.assign(3000, "shop", "example.com").await.unwrap();
    accounts.route(3000, SERVICE).await.unwrap();
    lock(&fake).records[1].2 = "10.0.0.2".into();
    assert!(accounts.route(3000, SERVICE).await.is_err());
    accounts.release(3000).await.unwrap();
    assert_eq!(lock(&fake).records.len(), 2);
    assert_eq!(lock(&fake).records[0], mail);
}

#[tokio::test]
async fn creates_again_a_tunnel_that_was_deleted() {
    let (fake, accounts) = connected().await;
    accounts.assign(3000, "", "example.com").await.unwrap();
    accounts.route(3000, SERVICE).await.unwrap();
    lock(&fake).tunnels.clear();
    let route = accounts.route(3000, SERVICE).await.unwrap().unwrap();
    assert_eq!(route.host, "example.com");
    let fake = lock(&fake);
    assert_eq!(fake.records.len(), 1);
    assert_eq!(
        fake.records[0].2,
        format!("{}.cfargotunnel.com", fake.tunnels[0])
    );
}

#[tokio::test]
async fn explains_what_is_wrong_with_a_token() {
    let fake = Shared::default();
    let accounts = Accounts::at(&start(fake.clone()).await, None);
    assert_eq!(
        accounts.add("bad").await.unwrap_err(),
        "Cloudflare does not accept that token"
    );
    assert!(accounts.add("two words").await.is_err());
    lock(&fake).without_tunnels = true;
    assert!(accounts
        .add("good")
        .await
        .unwrap_err()
        .contains("Cloudflare Tunnel: Edit"));
    assert!(accounts.list().is_empty());
}

#[tokio::test]
async fn an_address_belongs_to_one_port() {
    let (_, accounts) = connected().await;
    accounts.assign(3000, "shop", "example.com").await.unwrap();
    assert!(accounts
        .assign(4000, "shop", "example.com")
        .await
        .unwrap_err()
        .contains("port 3000"));
}

#[tokio::test]
async fn removing_an_account_deletes_what_localrun_created() {
    let (fake, accounts) = connected().await;
    accounts.assign(3000, "shop", "example.com").await.unwrap();
    accounts.route(3000, SERVICE).await.unwrap();
    assert!(accounts.remove("acc1").await.unwrap().is_empty());
    assert!(accounts.list().is_empty() && accounts.host(3000).is_none());
    assert_eq!(held(&fake), (0, 0));
}

#[tokio::test]
async fn remembers_and_keeps_the_file_private() {
    let api = start(Shared::default()).await;
    let folder = std::env::temp_dir().join(format!("localrun-test-{}", std::process::id()));
    let path = folder.join("accounts.json");
    let accounts = Accounts::at(&api, Some(path.clone()));
    accounts.add("good").await.unwrap();
    accounts.assign(3000, "shop", "example.com").await.unwrap();
    let again = Accounts::at(&api, Some(path.clone()));
    assert_eq!(again.host(3000).as_deref(), Some("shop.example.com"));
    assert_eq!(again.list(), accounts.list());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn accepts_only_names_that_work() {
    assert_eq!(host(" Shop ", "example.com").unwrap(), "shop.example.com");
    assert_eq!(host("a.b", "example.com").unwrap(), "a.b.example.com");
    for name in ["-shop", "my shop", "a..b", "ñandú", "x/y", "a&b"] {
        assert!(host(name, "example.com").is_err(), "{name}");
    }
}
