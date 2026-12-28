use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use localrun_core::{data_file, write_private, Engine};
use serde::{Deserialize, Serialize};
use tauri::State;

const FILE: &str = "settings.json";
const LOOK_EVERY: Duration = Duration::from_secs(2);
const RETRY_AFTER: u32 = 30;

/// Keeps the machine from sleeping by itself while there are open tunnels, if the user wants. The screen can still turn off.
pub struct Awake {
    state: Mutex<AwakeView>,
}

#[derive(Clone, Default, Serialize)]
pub struct AwakeView {
    enabled: bool,
    /// Whether it is keeping the machine awake now.
    active: bool,
    /// Why the system does not let it.
    error: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
struct Settings {
    #[serde(default)]
    keep_awake: bool,
}

impl Awake {
    pub fn load(engine: Arc<Engine>) -> Arc<Self> {
        let text = data_file(FILE).and_then(|path| std::fs::read(path).ok());
        let settings: Settings = text
            .and_then(|text| serde_json::from_slice(&text).ok())
            .unwrap_or_default();
        let awake = Arc::new(Self {
            state: Mutex::new(AwakeView {
                enabled: settings.keep_awake,
                ..AwakeView::default()
            }),
        });
        let watched = awake.clone();
        // Its own thread, because Windows ties the request to the one that makes it
        std::thread::spawn(move || watched.watch(&engine));
        awake
    }

    fn state(&self) -> MutexGuard<'_, AwakeView> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn watch(&self, engine: &Engine) {
        let mut request = None;
        let mut wait = 0;
        loop {
            let wanted = self.state().enabled && engine.has_tunnels();
            if !wanted {
                request = None;
                wait = 0;
                let mut state = self.state();
                state.active = false;
                state.error = None;
            } else if request.is_none() && wait == 0 {
                let asked = system::ask();
                let mut state = self.state();
                state.active = asked.is_ok();
                match asked {
                    Ok(granted) => {
                        request = Some(granted);
                        state.error = None;
                    }
                    Err(error) => {
                        state.error = Some(error);
                        wait = RETRY_AFTER;
                    }
                }
            }
            wait = wait.saturating_sub(1);
            std::thread::sleep(LOOK_EVERY);
        }
    }
}

const REASON: &str = "There are open tunnels";

#[cfg(not(target_os = "linux"))]
mod system {
    /// The system forgets it when dropped, and also when LocalRun ends.
    pub fn ask() -> Result<keepawake::KeepAwake, String> {
        keepawake::Builder::default()
            .idle(true)
            .reason(super::REASON)
            .app_name("LocalRun")
            .app_reverse_domain("app.localrun.desktop")
            .create()
            .map_err(|error| error.to_string())
    }
}

#[cfg(target_os = "linux")]
mod system {
    use zbus::blocking::Connection;
    use zbus::zvariant::OwnedFd;

    const NAME: &str = "LocalRun";
    /// Of the session manager of GNOME.
    const SUSPEND: u32 = 4;

    /// The system forgets it when these close, and also when LocalRun ends.
    pub struct Request {
        _session: Option<Connection>,
        _system: Option<OwnedFd>,
    }

    /// Each desktop listens to a different service, so this asks all of them.
    pub fn ask() -> Result<Request, String> {
        let system = ask_system();
        let session = Connection::session()
            .ok()
            .filter(|session| ask_desktop(session));
        match (system, session) {
            (Err(error), None) => Err(error.to_string()),
            (system, session) => Ok(Request {
                _session: session,
                _system: system.ok(),
            }),
        }
    }

    fn ask_system() -> zbus::Result<OwnedFd> {
        let answer = Connection::system()?.call_method(
            Some("org.freedesktop.login1"),
            "/org/freedesktop/login1",
            Some("org.freedesktop.login1.Manager"),
            "Inhibit",
            &("idle", NAME, super::REASON, "block"),
        )?;
        answer.body().deserialize()
    }

    fn ask_desktop(session: &Connection) -> bool {
        let gnome = session.call_method(
            Some("org.gnome.SessionManager"),
            "/org/gnome/SessionManager",
            Some("org.gnome.SessionManager"),
            "Inhibit",
            &(NAME, 0u32, super::REASON, SUSPEND),
        );
        // KDE, Xfce and others
        let others = session.call_method(
            Some("org.freedesktop.PowerManagement"),
            "/org/freedesktop/PowerManagement/Inhibit",
            Some("org.freedesktop.PowerManagement.Inhibit"),
            "Inhibit",
            &(NAME, super::REASON),
        );
        gnome.is_ok() || others.is_ok()
    }
}

#[tauri::command]
pub fn keeps_awake(awake: State<'_, Arc<Awake>>) -> AwakeView {
    awake.state().clone()
}

#[tauri::command]
pub fn set_keeps_awake(awake: State<'_, Arc<Awake>>, enabled: bool) -> Result<AwakeView, String> {
    let path = data_file(FILE).ok_or("There is no folder for the data of LocalRun")?;
    let settings = Settings {
        keep_awake: enabled,
    };
    let text = serde_json::to_vec_pretty(&settings).map_err(|error| error.to_string())?;
    write_private(&path, &text).map_err(|error| error.to_string())?;
    let mut state = awake.state();
    state.enabled = enabled;
    Ok(state.clone())
}
