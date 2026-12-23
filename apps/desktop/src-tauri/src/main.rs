#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use localrun_core::{AppView, Cloudflared, Engine, Event, Usage};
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
async fn apps(engine: State<'_, Engine>) -> Answer<Vec<AppView>> {
    Ok(engine.apps().await)
}

/// Publishes the app and copies its address. Answers whether it was copied.
#[tauri::command]
async fn publish(engine: State<'_, Engine>, port: u16) -> Answer<bool> {
    let url = engine.publish(port).await?;
    Ok(copy(&url).is_ok())
}

#[tauri::command]
async fn unpublish(engine: State<'_, Engine>, port: u16) -> Answer<()> {
    engine.unpublish(port).await;
    Ok(())
}

#[tauri::command]
fn events(engine: State<'_, Engine>) -> Vec<Event> {
    engine.events()
}

#[tauri::command]
fn usage(engine: State<'_, Engine>, port: u16) -> Option<Usage> {
    engine.usage(port)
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
fn open_folder(handle: AppHandle, engine: State<'_, Engine>, port: u16) -> Answer<()> {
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
        .manage(Engine::default())
        .invoke_handler(tauri::generate_handler![
            apps,
            publish,
            unpublish,
            events,
            usage,
            cloudflared,
            copy,
            open_url,
            open_folder,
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
                tauri::async_runtime::block_on(handle.state::<Engine>().close_all());
            }
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => show(handle),
            _ => {}
        });
}
