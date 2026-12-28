use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use serde::Serialize;
use tokio::sync::oneshot;
use tokio::time::timeout;

const PATIENCE: Duration = Duration::from_secs(120);

/// An agent that wants to publish an app.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Approval {
    pub id: u64,
    pub app: String,
    pub port: u16,
    /// Missing when the address will be random.
    pub host: Option<String>,
}

#[derive(Default)]
struct Pending {
    last_id: u64,
    waiting: BTreeMap<u64, (Approval, oneshot::Sender<bool>)>,
}

/// What agents ask for and the user has not answered.
pub struct Approvals {
    pending: Mutex<Pending>,
    /// Calls the attention of the user.
    notify: Box<dyn Fn() + Send + Sync>,
}

impl Approvals {
    pub fn new(notify: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            pending: Mutex::default(),
            notify: Box::new(notify),
        }
    }

    /// Oldest first.
    pub fn list(&self) -> Vec<Approval> {
        let pending = self.lock();
        let waiting = pending.waiting.values();
        waiting.map(|(approval, _)| approval.clone()).collect()
    }

    pub fn answer(&self, id: u64, allowed: bool) {
        if let Some((_, answer)) = self.lock().waiting.remove(&id) {
            let _ = answer.send(allowed);
        }
    }

    /// No answer in two minutes is a no.
    pub(crate) async fn ask(&self, app: String, port: u16, host: Option<String>) -> bool {
        let (sender, answer) = oneshot::channel();
        let id = {
            let mut pending = self.lock();
            pending.last_id += 1;
            let id = pending.last_id;
            let approval = Approval {
                id,
                app,
                port,
                host,
            };
            pending.waiting.insert(id, (approval, sender));
            id
        };
        // Also when the agent stops waiting
        let _forget = Forget {
            approvals: self,
            id,
        };
        (self.notify)();
        matches!(timeout(PATIENCE, answer).await, Ok(Ok(true)))
    }

    fn lock(&self) -> MutexGuard<'_, Pending> {
        self.pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

struct Forget<'a> {
    approvals: &'a Approvals,
    id: u64,
}

impl Drop for Forget<'_> {
    fn drop(&mut self) {
        self.approvals.lock().waiting.remove(&self.id);
    }
}
