#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agents;
mod awake;

use std::sync::Arc;

use agents::Agents;
use awake::Awake;
use localrun_core::{
    AccountView, AppView, Cloudflared, Engine, Event, Offer, Period, Provider, Providers, Summary,
    Traffic, Usage, Way, Who,
};
use localrun_mcp::Approvals;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_opener::OpenerExt;

const WINDOW: &str = "main";
/// Tells the app that the system opened it at login, so it stays in the menu bar.
const HIDDEN: &str = "--hidden";

type Answer<T> = Result<T, String>;

#[tauri::command]
async fn apps(engine: State<'_, Arc<Engine>>) -> Answer<Vec<AppView>> {
    Ok(engine.apps().await)
}

/// Publishes the app and copies its address. Answers whether it was copied. The way is remembered.
#[tauri::command]
async fn publish(engine: State<'_, Arc<Engine>>, port: u16, way: Option<Way>) -> Answer<bool> {
    if let Some(way) = way {
        engine.set_way(port, way).await?;
    }
    let url = engine.publish(port, Who::User).await?;
    Ok(copy(&url).is_ok())
}

#[tauri::command]
async fn unpublish(engine: State<'_, Arc<Engine>>, port: u16) -> Answer<()> {
    engine.unpublish(port, Who::User).await;
    Ok(())
}

#[tauri::command]
fn events(engine: State<'_, Arc<Engine>>) -> Vec<Event> {
    engine.events()
}

#[tauri::command]
fn usage(engine: State<'_, Arc<Engine>>, port: u16) -> Option<Usage> {
    engine.usage(port)
}

#[tauri::command]
async fn traffic(engine: State<'_, Arc<Engine>>, port: u16, period: Period) -> Answer<Traffic> {
    Ok(engine.traffic(port, period))
}

#[tauri::command]
async fn summary(engine: State<'_, Arc<Engine>>, period: Period) -> Answer<Summary> {
    Ok(engine.summary(period))
}

#[tauri::command]
fn offers(engine: State<'_, Arc<Engine>>) -> Vec<Offer> {
    engine.offers()
}

#[tauri::command]
fn providers(engine: State<'_, Arc<Engine>>) -> Providers {
    engine.providers()
}

#[tauri::command]
async fn connect_provider(
    engine: State<'_, Arc<Engine>>,
    provider: Provider,
    token: String,
) -> Answer<()> {
    engine.connect(provider, &token).await
}

#[tauri::command]
fn disconnect_provider(engine: State<'_, Arc<Engine>>, provider: Provider) -> Answer<()> {
    engine.disconnect(provider)
}

#[tauri::command]
async fn set_way(engine: State<'_, Arc<Engine>>, port: u16, way: Way) -> Answer<()> {
    engine.set_way(port, way).await
}

#[tauri::command]
fn accounts(engine: State<'_, Arc<Engine>>) -> Vec<AccountView> {
    engine.accounts()
}

#[tauri::command]
async fn add_account(engine: State<'_, Arc<Engine>>, token: String) -> Answer<AccountView> {
    engine.add_account(&token).await
}

/// Answers the addresses that are still in the account.
#[tauri::command]
async fn remove_account(engine: State<'_, Arc<Engine>>, id: String) -> Answer<Vec<String>> {
    engine.remove_account(&id).await
}

#[tauri::command]
async fn assign_address(
    engine: State<'_, Arc<Engine>>,
    port: u16,
    name: String,
    domain: String,
) -> Answer<String> {
    engine.assign(port, &name, &domain).await
}

#[tauri::command]
async fn release_address(engine: State<'_, Arc<Engine>>, port: u16) -> Answer<()> {
    engine.release(port).await
}

#[tauri::command]
async fn cloudflared() -> Option<Cloudflared> {
    localrun_core::cloudflared().await
}

#[tauri::command]
fn copy(text: &str) -> Answer<()> {
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn open_url(handle: AppHandle, url: &str) -> Answer<()> {
    if !url.starts_with("https://") && !url.starts_with("http://localhost:") {
        return Err("Not a web address".into());
    }
    handle
        .opener()
        .open_url(url, None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn open_folder(handle: AppHandle, engine: State<'_, Arc<Engine>>, port: u16) -> Answer<()> {
    let folder = engine.folder(port).ok_or("The app is not running")?;
    handle
        .opener()
        .open_path(folder, None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn opens_at_login(handle: AppHandle) -> bool {
    handle.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_opens_at_login(handle: AppHandle, enabled: bool) -> Answer<()> {
    let launcher = handle.autolaunch();
    let result = if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    };
    result.map_err(|error| error.to_string())
}

fn show(handle: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = handle.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(window) = handle.get_webview_window(WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Leaves only the icon of the menu bar. The tunnels stay open.
fn hide(handle: &AppHandle) {
    if let Some(window) = handle.get_webview_window(WINDOW) {
        let _ = window.hide();
    }
    #[cfg(target_os = "macos")]
    let _ = handle.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let open_item = MenuItem::with_id(app, "open", "Open LocalRun", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit LocalRun", true, None::<&str>)?;
    TrayIconBuilder::new()
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("LocalRun")
        .menu(&Menu::with_items(app, &[&open_item, &quit_item])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|handle, event| match event.id.as_ref() {
            "open" => show(handle),
            "quit" => handle.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show(tray.app_handle());
            }
        })
        .build(app)?;
    let engine = Arc::new(Engine::load());
    let history = engine.clone();
    tauri::async_runtime::spawn(async move { history.keep_history().await });
    tauri::async_runtime::spawn(engine.clone().keep_open());
    let handle = app.handle().clone();
    let approvals = Arc::new(Approvals::new(move || {
        let shown = handle.clone();
        let _ = handle.run_on_main_thread(move || show(&shown));
    }));
    let agents = Agents::load(engine.clone(), approvals)?;
    app.manage(Awake::load(engine.clone()));
    app.manage(engine);
    app.manage(agents);
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move { handle.state::<Agents>().restore().await });

    if std::env::args().any(|argument| argument == HIDDEN) {
        hide(app.handle());
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|handle, _, _| {
            show(handle)
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![HIDDEN]),
        ))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            apps,
            publish,
            unpublish,
            events,
            usage,
            traffic,
            summary,
            offers,
            providers,
            connect_provider,
            disconnect_provider,
            set_way,
            accounts,
            add_account,
            remove_account,
            assign_address,
            release_address,
            agents::agents,
            agents::set_agents_enabled,
            agents::renew_agents_token,
            agents::approvals,
            agents::answer_approval,
            cloudflared,
            copy,
            open_url,
            open_folder,
            awake::keeps_awake,
            awake::set_keeps_awake,
            opens_at_login,
            set_opens_at_login
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                hide(window.app_handle());
            }
        })
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("LocalRun could not start")
        .run(|handle, event| match event {
            RunEvent::Exit => {
                tauri::async_runtime::block_on(handle.state::<Arc<Engine>>().close_all());
            }
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => show(handle),
            _ => {}
        });
}
