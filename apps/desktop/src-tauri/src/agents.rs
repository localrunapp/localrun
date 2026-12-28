use std::sync::Arc;

use localrun_core::Engine;
use localrun_mcp::{Access, Approval, Approvals, Server, PORT};
use serde::Serialize;
use tauri::State;
use tokio::sync::Mutex;

/// The door for AI agents, which the user opens and closes.
pub struct Agents {
    engine: Arc<Engine>,
    approvals: Arc<Approvals>,
    door: Mutex<Door>,
}

struct Door {
    access: Access,
    server: Option<Server>,
    error: Option<String>,
}

#[derive(Serialize)]
pub struct AgentsView {
    enabled: bool,
    url: String,
    token: String,
    /// Why it is not working, although it is enabled.
    error: Option<String>,
}

impl Agents {
    pub fn load(engine: Arc<Engine>, approvals: Arc<Approvals>) -> Result<Self, String> {
        let door = Door {
            access: Access::load()?,
            server: None,
            error: None,
        };
        Ok(Self {
            engine,
            approvals,
            door: Mutex::new(door),
        })
    }

    /// Opens the door if it was open the last time.
    pub async fn restore(&self) {
        self.apply(&mut *self.door.lock().await).await;
    }

    async fn apply(&self, door: &mut Door) {
        // The old one has to leave the port first
        if let Some(server) = door.server.take() {
            server.stop().await;
        }
        door.error = None;
        if !door.access.enabled {
            return;
        }
        let (engine, approvals) = (self.engine.clone(), self.approvals.clone());
        match Server::start(PORT, &door.access.token, engine, approvals).await {
            Ok(server) => door.server = Some(server),
            Err(error) => door.error = Some(error),
        }
    }

    async fn view(&self) -> AgentsView {
        let door = self.door.lock().await;
        AgentsView {
            enabled: door.access.enabled,
            url: format!("http://127.0.0.1:{PORT}/mcp"),
            token: door.access.token.clone(),
            error: door.error.clone(),
        }
    }
}

#[tauri::command]
pub async fn agents(agents: State<'_, Agents>) -> Result<AgentsView, String> {
    Ok(agents.view().await)
}

#[tauri::command]
pub async fn set_agents_enabled(
    agents: State<'_, Agents>,
    enabled: bool,
) -> Result<AgentsView, String> {
    {
        let mut door = agents.door.lock().await;
        door.access.enabled = enabled;
        door.access.save()?;
        agents.apply(&mut door).await;
    }
    Ok(agents.view().await)
}

#[tauri::command]
pub async fn renew_agents_token(agents: State<'_, Agents>) -> Result<AgentsView, String> {
    {
        let mut door = agents.door.lock().await;
        door.access.renew()?;
        door.access.save()?;
        agents.apply(&mut door).await;
    }
    Ok(agents.view().await)
}

#[tauri::command]
pub fn approvals(agents: State<'_, Agents>) -> Vec<Approval> {
    agents.approvals.list()
}

#[tauri::command]
pub fn answer_approval(agents: State<'_, Agents>, id: u64, allowed: bool) {
    agents.approvals.answer(id, allowed);
}
