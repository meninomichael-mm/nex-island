mod focus;
mod settings;
mod tray;
mod window;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use island_core::config::{self, AppConfig, UiPrefs};
use island_core::decisions::{DecisionQueue, Verdict};
use island_core::hooks::project_of;
use island_core::icon;
use island_core::server::{self, Shared};
use island_core::state::{FaceState, IslandSnapshot, SessionStore, SessionView};
use tauri::{AppHandle, Emitter, Manager, State};

const SNAPSHOT_EVENT: &str = "island://snapshot";

pub struct AppState {
    pub shared: Arc<Shared>,
    pub startup_error: Mutex<Option<IslandSnapshot>>,
    pub config_dir: PathBuf,
    pub ui: Mutex<UiPrefs>,
    pub island_size: Mutex<(f64, f64)>,
    pub drag_origin: Mutex<Option<(f64, f64, f64)>>,
}

const INITIAL_SIZE: (f64, f64) = (348.0, 68.0);
const TRAY_FRAME_MS: u64 = 350;

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn error_snapshot(title: &str, detail: &str) -> IslandSnapshot {
    IslandSnapshot {
        face: FaceState::Error,
        primary: Some(SessionView {
            session_id: String::new(),
            project: "Claude Island".into(),
            state: FaceState::Error,
            source: None,
            title: title.into(),
            detail: detail.into(),
            updated_at: now_ms(),
        }),
        decisions: vec![],
        sessions: 0,
    }
}

pub fn emit_error(app: &AppHandle, title: &str, detail: &str) {
    let _ = app.emit(SNAPSHOT_EVENT, error_snapshot(title, detail));
}

fn config_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("claude-island")
}

#[tauri::command]
fn resolve_decision(id: String, approve: bool, state: State<AppState>) -> bool {
    let verdict = if approve { Verdict::Allow } else { Verdict::Deny };
    let resolved = state.shared.queue.lock().unwrap().resolve(&id, verdict);
    state.shared.notify();
    resolved
}

#[tauri::command]
fn open_session(session_id: String, state: State<AppState>) -> bool {
    let (cwd, pid) = {
        let store = state.shared.store.lock().unwrap();
        (store.cwd_of(&session_id), store.pid_of(&session_id))
    };
    let Some(cwd) = cwd else { return false };
    focus::focus_session(pid, &project_of(&cwd))
}

#[tauri::command]
fn get_snapshot(state: State<AppState>) -> IslandSnapshot {
    if let Some(err) = state.startup_error.lock().unwrap().clone() {
        return err;
    }
    server::current_snapshot(&state.shared)
}

fn start_server(app: &AppHandle, shared: Arc<Shared>) -> Result<(), String> {
    let port = shared.config.port;
    let listener = std::net::TcpListener::bind(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let handle = app.clone();
    let serve_shared = shared.clone();
    tauri::async_runtime::spawn(async move {
        let result = match tokio::net::TcpListener::from_std(listener) {
            Ok(l) => server::serve(serve_shared, l).await,
            Err(e) => Err(e.into()),
        };
        if let Err(e) = result {
            emit_error(&handle, "Servidor parou", &format!("{e:#}"));
        }
    });
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;
            let changed = shared.store.lock().unwrap().tick(now_ms());
            if changed {
                shared.notify();
            }
        }
    });
    Ok(())
}

fn animate_tray(app: &AppHandle, shared: Arc<Shared>) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(TRAY_FRAME_MS));
        let mut tick = 0usize;
        let mut shown: Option<(FaceState, usize)> = None;
        loop {
            interval.tick().await;
            tick = tick.wrapping_add(1);
            let face = server::current_snapshot(&shared).face;
            let frame = tick % icon::frame_count(face);
            if shown != Some((face, frame)) {
                tray::set_face(&handle, face, frame);
                shown = Some((face, frame));
            }
        }
    });
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    let dir = config_dir();
    let (config, config_error) = match config::load_or_create(&dir) {
        Ok(c) => (c, None),
        Err(e) => (AppConfig::default(), Some(format!("{e:#}"))),
    };
    let prefs = config.ui.clone();
    let emitter = handle.clone();
    let shared = Arc::new(Shared {
        store: Mutex::new(SessionStore::new(config.happy_seconds * 1_000, config.sleep_minutes * 60_000)),
        queue: Mutex::new(DecisionQueue::new()),
        config,
        on_change: Box::new(move |snap| {
            let _ = emitter.emit(SNAPSHOT_EVENT, snap);
        }),
        clock: Box::new(now_ms),
        peer_pid: Box::new(focus::pid_of_peer),
    });

    let startup_error = match (config_error, start_server(&handle, shared.clone())) {
        (Some(e), _) => Some(error_snapshot("Erro na configuração", &e)),
        (None, Err(e)) => Some(error_snapshot(&format!("Porta {} ocupada", shared.config.port), &e)),
        (None, Ok(())) => None,
    };
    let tooltip = startup_error.as_ref().and_then(|s| s.primary.as_ref()).map(|p| p.title.clone());
    app.manage(AppState {
        shared: shared.clone(),
        startup_error: Mutex::new(startup_error),
        config_dir: dir,
        ui: Mutex::new(prefs.clone()),
        island_size: Mutex::new(INITIAL_SIZE),
        drag_origin: Mutex::new(None),
    });

    tray::build(&handle)?;
    if let Some(t) = tooltip {
        tray::set_tooltip(&handle, &t);
    }
    animate_tray(&handle, shared);

    if let Some(w) = app.get_webview_window("main") {
        window::make_non_activating(&w);
        let _ = window::place(&w, INITIAL_SIZE.0, INITIAL_SIZE.1, &prefs);
        let _ = w.show();
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
            }
        }))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .invoke_handler(tauri::generate_handler![
            resolve_decision,
            open_session,
            get_snapshot,
            settings::set_island_size,
            settings::get_ui_prefs,
            window::set_hit_region,
            settings::begin_drag,
            settings::drag_island,
            settings::end_drag,
            settings::get_settings,
            settings::save_ui_prefs,
            settings::set_hooks,
            settings::set_autostart,
            settings::set_island_visible
        ])
        .setup(setup)
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
