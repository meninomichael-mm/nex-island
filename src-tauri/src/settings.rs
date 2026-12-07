use island_core::config::{self, Anchor, Shape, UiPrefs};
use island_core::installer;
use island_core::layout;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;

use crate::{AppState, tray, window};

pub const PREFS_EVENT: &str = "island://prefs";
const SETTINGS_LABEL: &str = "settings";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorOption {
    name: String,
    label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    prefs: UiPrefs,
    monitors: Vec<MonitorOption>,
    current_monitor: String,
    hooks_installed: bool,
    autostart: bool,
    island_visible: bool,
    platform: &'static str,
}

fn island(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

fn set_island_topmost(app: &AppHandle, enabled: bool) -> tauri::Result<()> {
    if let Some(w) = island(app) {
        window::set_topmost(&w, enabled)?;
    }
    Ok(())
}

fn restore_island_topmost(app: &AppHandle) {
    if let Err(error) = set_island_topmost(app, true) {
        eprintln!("Não foi possível restaurar a ilha sempre no topo: {error}");
    }
}

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    set_island_topmost(app, false)?;
    if let Some(w) = app.get_webview_window(SETTINGS_LABEL) {
        if let Err(error) = w.unminimize().and_then(|_| w.show()) {
            restore_island_topmost(app);
            return Err(error);
        }
        w.set_focus()?;
        return Ok(());
    }
    let builder =
        WebviewWindowBuilder::new(app, SETTINGS_LABEL, WebviewUrl::App("settings.html".into()))
            .title("Configurações · NEX Island")
            .inner_size(1_040.0, 720.0)
            .min_inner_size(720.0, 560.0)
            .resizable(true)
            .maximizable(false)
            .visible(false)
            .center();
    let result = builder.icon(tray::app_icon()).and_then(|b| b.build());
    match result {
        Ok(w) => {
            let handle = app.clone();
            w.on_window_event(move |event| {
                if matches!(event, tauri::WindowEvent::Destroyed) {
                    restore_island_topmost(&handle);
                }
            });
            if let Err(error) = w.show().and_then(|_| w.set_focus()) {
                let _ = w.close();
                restore_island_topmost(app);
                return Err(error);
            }
            Ok(())
        }
        Err(error) => {
            restore_island_topmost(app);
            Err(error)
        }
    }
}

fn place_island(app: &AppHandle, state: &AppState) {
    if let Some(w) = island(app) {
        let (width, height) = *state.island_size.lock().unwrap();
        let prefs = state.ui.lock().unwrap().clone();
        let _ = window::place(&w, width, height, &prefs);
    }
}

fn apply(app: &AppHandle, state: &AppState, prefs: UiPrefs) -> Result<(), String> {
    *state.ui.lock().unwrap() = prefs.clone();
    let mut cfg = config::load_or_create(&state.config_dir).map_err(|e| format!("{e:#}"))?;
    cfg.ui = prefs.clone();
    config::save(&state.config_dir, &cfg).map_err(|e| format!("{e:#}"))?;
    place_island(app, state);
    let _ = app.emit(PREFS_EVENT, prefs);
    Ok(())
}

#[tauri::command]
pub fn get_ui_prefs(state: State<AppState>) -> UiPrefs {
    state.ui.lock().unwrap().clone()
}

#[tauri::command]
pub fn set_island_size(width: f64, height: f64, app: AppHandle, state: State<AppState>) {
    *state.island_size.lock().unwrap() = (width, height);
    if state.drag_origin.lock().unwrap().is_none() {
        place_island(&app, &state);
    }
}

#[tauri::command]
pub fn begin_drag(window: WebviewWindow, state: State<AppState>) {
    let (Ok(pos), Ok(scale)) = (window.outer_position(), window.scale_factor()) else {
        return;
    };
    *state.drag_origin.lock().unwrap() = Some((pos.x as f64, pos.y as f64, scale));
}

#[tauri::command]
pub fn drag_island(dx: f64, dy: f64, window: WebviewWindow, state: State<AppState>) {
    let Some((x, y, scale)) = *state.drag_origin.lock().unwrap() else {
        return;
    };
    let notch = state.ui.lock().unwrap().shape == Shape::Notch;
    let top = if notch { y } else { y + dy * scale };
    let _ = window.set_position(PhysicalPosition::new((x + dx * scale).round() as i32, top.round() as i32));
}

#[tauri::command]
pub fn end_drag(window: WebviewWindow, app: AppHandle, state: State<AppState>) -> Result<(), String> {
    if state.drag_origin.lock().unwrap().take().is_none() {
        return Ok(());
    }
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let size = window.outer_size().map_err(|e| e.to_string())?;
    let monitors = window::monitor_boxes(&window);
    let Some(p) = layout::placement_of(&monitors, pos.x as f64, pos.y as f64, size.width as f64, size.height as f64)
    else {
        return Ok(());
    };
    let mut prefs = state.ui.lock().unwrap().clone();
    prefs.monitor = Some(p.monitor);
    prefs.anchor = Anchor::Left;
    prefs.left = None;
    prefs.right = None;
    prefs.center = Some(p.center);
    if prefs.shape == Shape::Floating {
        prefs.y = Some(p.y);
    }
    apply(&app, &state, prefs)
}

#[tauri::command]
pub fn get_settings(app: AppHandle, state: State<AppState>) -> SettingsView {
    let prefs = state.ui.lock().unwrap().clone();
    let boxes = island(&app).map(|w| window::monitor_boxes(&w)).unwrap_or_default();
    let current_monitor =
        layout::pick_monitor(&boxes, prefs.monitor.as_deref()).map(|m| m.name.clone()).unwrap_or_default();
    let monitors = boxes
        .iter()
        .enumerate()
        .map(|(i, m)| MonitorOption {
            name: m.name.clone(),
            label: format!(
                "Monitor {} · {}×{}{}",
                i + 1,
                (m.w / m.scale).round(),
                (m.h / m.scale).round(),
                if m.primary { " · principal" } else { "" }
            ),
        })
        .collect();
    SettingsView {
        prefs,
        monitors,
        current_monitor,
        hooks_installed: installer::is_installed(&tray::settings_path(), state.shared.config.port).unwrap_or(false),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        island_visible: state.user_visible.load(std::sync::atomic::Ordering::SeqCst),
        platform: if cfg!(target_os = "macos") { "macos" } else { "windows" },
    }
}

#[tauri::command]
pub fn save_ui_prefs(prefs: UiPrefs, app: AppHandle, state: State<AppState>) -> Result<(), String> {
    apply(&app, &state, prefs)
}

#[tauri::command]
pub fn set_hooks(enabled: bool, state: State<AppState>) -> Result<bool, String> {
    let config = &state.shared.config;
    let path = tray::settings_path();
    let result = if enabled {
        installer::install(&path, config.port, &config.token)
    } else {
        installer::uninstall(&path, config.port)
    };
    result.map_err(|e| format!("{e:#}"))?;
    installer::is_installed(&path, config.port).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn set_autostart(enabled: bool, app: AppHandle) -> Result<bool, String> {
    let launcher = app.autolaunch();
    let result = if enabled { launcher.enable() } else { launcher.disable() };
    result.map_err(|e| e.to_string())?;
    launcher.is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_island_visible(visible: bool, app: AppHandle, state: State<AppState>) -> bool {
    state.user_visible.store(visible, std::sync::atomic::Ordering::SeqCst);
    let Some(w) = island(&app) else {
        return false;
    };
    let _ = if visible { w.show() } else { w.hide() };
    w.is_visible().unwrap_or(false)
}
