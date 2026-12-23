#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use std::time::{Duration, Instant};

use localrun_core::{AppView, Engine};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Manager, PhysicalPosition, Rect, RunEvent, State, WebviewWindow, WindowEvent,
};
use tauri_plugin_opener::OpenerExt;

const WINDOW: &str = "main";
/// A click on the icon takes the focus away first, which already hides the window.
const SAME_CLICK: Duration = Duration::from_millis(250);

#[derive(Default)]
struct LastHidden(Mutex<Option<Instant>>);

#[tauri::command]
async fn apps(engine: State<'_, Engine>) -> Result<Vec<AppView>, String> {
    Ok(engine.apps().await)
}

/// Publishes the app and copies its address.
#[tauri::command]
async fn publish(engine: State<'_, Engine>, port: u16) -> Result<bool, String> {
    let url = engine.publish(port).await?;
    Ok(copy_text(&url).is_ok())
}

#[tauri::command]
async fn unpublish(engine: State<'_, Engine>, port: u16) -> Result<(), String> {
    engine.unpublish(port).await;
    Ok(())
}

#[tauri::command]
fn copy(url: &str) -> Result<(), String> {
    copy_text(url)
}

#[tauri::command]
fn open(handle: AppHandle, url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Not a web address".into());
    }
    handle
        .opener()
        .open_url(url, None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn quit(handle: AppHandle) {
    handle.exit(0);
}

fn copy_text(text: &str) -> Result<(), String> {
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text))
        .map_err(|error| error.to_string())
}

fn show(window: &WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
}

/// Opens the window next to the icon, inside the screen.
fn toggle(window: &WebviewWindow, icon: Rect) {
    let just_hidden = lock_hidden(window).is_some_and(|hidden| hidden.elapsed() < SAME_CLICK);
    if just_hidden || window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        return;
    }
    if let Some(position) = beside(window, icon) {
        let _ = window.set_position(position);
    }
    show(window);
}

fn lock_hidden(window: &WebviewWindow) -> Option<Instant> {
    window
        .state::<LastHidden>()
        .0
        .lock()
        .ok()
        .and_then(|hidden| *hidden)
}

fn beside(window: &WebviewWindow, icon: Rect) -> Option<PhysicalPosition<f64>> {
    let corner = icon.position.to_physical::<f64>(1.0);
    let monitor = window.monitor_from_point(corner.x, corner.y).ok()??;
    let icon_size = icon.size.to_physical::<f64>(1.0);
    let size = window.outer_size().ok()?.cast::<f64>();
    let left = f64::from(monitor.position().x);
    let top = f64::from(monitor.position().y);
    let right = left + f64::from(monitor.size().width);
    let x = (corner.x + icon_size.width / 2.0 - size.width / 2.0)
        .min(right - size.width)
        .max(left);
    let bar_is_at_the_top = corner.y - top < f64::from(monitor.size().height) / 2.0;
    let y = if bar_is_at_the_top {
        corner.y + icon_size.height
    } else {
        corner.y - size.height
    };
    Some(PhysicalPosition::new(x, y))
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);

    let open_item = MenuItem::with_id(app, "open", "Open LocalRun", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit LocalRun", true, None::<&str>)?;
    TrayIconBuilder::new()
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("LocalRun")
        .menu(&Menu::with_items(app, &[&open_item, &quit_item])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|handle, event| match event.id.as_ref() {
            "open" => {
                if let Some(window) = handle.get_webview_window(WINDOW) {
                    show(&window);
                }
            }
            "quit" => handle.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                if let Some(window) = tray.app_handle().get_webview_window(WINDOW) {
                    toggle(&window, rect);
                }
            }
        })
        .build(app)?;
    // The first time there is no other sign that it started
    if let Some(window) = app.get_webview_window(WINDOW) {
        show(&window);
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|handle, _, _| {
            if let Some(window) = handle.get_webview_window(WINDOW) {
                show(&window);
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .manage(Engine::default())
        .manage(LastHidden::default())
        .invoke_handler(tauri::generate_handler![
            apps, publish, unpublish, copy, open, quit
        ])
        .on_window_event(|window, event| match event {
            WindowEvent::Focused(false) => {
                let _ = window.hide();
                if let Ok(mut hidden) = window.state::<LastHidden>().0.lock() {
                    *hidden = Some(Instant::now());
                }
            }
            // Closing the window keeps the tunnels open
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            _ => {}
        })
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("LocalRun could not start")
        .run(|handle, event| {
            if let RunEvent::Exit = event {
                tauri::async_runtime::block_on(handle.state::<Engine>().close_all());
            }
        });
}
