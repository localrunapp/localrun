use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

use serde::Serialize;
use tokio::sync::Mutex as AsyncMutex;

use crate::detect::{App, Detector};
use crate::tunnel::Tunnel;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Private,
    Opening,
    Internet,
}

#[derive(Clone, Debug, Serialize)]
pub struct AppView {
    #[serde(flatten)]
    pub app: App,
    pub port: u16,
    pub running: bool,
    pub visibility: Visibility,
    pub url: Option<String>,
}

struct Published {
    app: App,
    /// Missing while it opens.
    tunnel: Option<Tunnel>,
}

#[derive(Default)]
pub struct Engine {
    detector: AsyncMutex<Detector>,
    detected: Mutex<Vec<App>>,
    published: Mutex<BTreeMap<u16, Published>>,
}

impl Engine {
    /// The apps running now, and the published ones even if they stopped.
    pub async fn apps(&self) -> Vec<AppView> {
        let detected = self.detector.lock().await.scan().await;
        *lock(&self.detected) = detected.clone();

        let mut published = lock(&self.published);
        published.retain(|_, entry| entry.tunnel.as_ref().is_none_or(Tunnel::is_alive));
        let mut views: BTreeMap<u16, AppView> = detected
            .into_iter()
            .map(|app| (app.address.port(), view(app, true)))
            .collect();
        for (port, entry) in published.iter() {
            let row = views
                .entry(*port)
                .or_insert_with(|| view(entry.app.clone(), false));
            row.url = entry.tunnel.as_ref().map(|tunnel| tunnel.url.clone());
            row.visibility = match entry.tunnel {
                Some(_) => Visibility::Internet,
                None => Visibility::Opening,
            };
        }
        views.into_values().collect()
    }

    /// Publishes an app of the last scan and returns its address.
    pub async fn publish(&self, port: u16) -> Result<String, String> {
        let app = lock(&self.detected)
            .iter()
            .find(|app| app.address.port() == port)
            .cloned()
            .ok_or_else(|| format!("No app answers on port {port}"))?;
        let address = app.address;
        {
            let mut published = lock(&self.published);
            if published.contains_key(&port) {
                return Err(format!("Port {port} is already published"));
            }
            published.insert(port, Published { app, tunnel: None });
        }
        match Tunnel::open(address).await {
            Ok(tunnel) => {
                let url = tunnel.url.clone();
                // Someone may have closed it while it opened
                match lock(&self.published).get_mut(&port) {
                    Some(entry) => entry.tunnel = Some(tunnel),
                    None => return Err("Cancelled".into()),
                }
                Ok(url)
            }
            Err(error) => {
                lock(&self.published).remove(&port);
                Err(error)
            }
        }
    }

    pub async fn unpublish(&self, port: u16) {
        let entry = lock(&self.published).remove(&port);
        if let Some(tunnel) = entry.and_then(|entry| entry.tunnel) {
            tunnel.close().await;
        }
    }

    pub async fn close_all(&self) {
        let ports: Vec<u16> = lock(&self.published).keys().copied().collect();
        for port in ports {
            self.unpublish(port).await;
        }
    }
}

fn view(app: App, running: bool) -> AppView {
    AppView {
        port: app.address.port(),
        app,
        running,
        visibility: Visibility::Private,
        url: None,
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
