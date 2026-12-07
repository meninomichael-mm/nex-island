mod alerts;
mod claude;
mod focus;
mod mac_window;
mod paths;
mod settings;
mod task_commands;
mod tray;
mod window;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use island_core::config::{self, AppConfig, UiPrefs};
use island_core::decisions::{DecisionQueue, Verdict};
use island_core::hooks::project_of;
use island_core::icon;
use island_core::server::{self, Shared};
use island_core::state::{FaceState, IslandSnapshot, SessionStore, SessionView};
use island_core::tasks::{self, alert_views};
use tauri::{AppHandle, Emitter, Manager, State};

const SNAPSHOT_EVENT: &str = "island://snapshot";

pub struct AppState {
    pub shared: Arc<Shared>,
    pub startup_error: Mutex<Option<IslandSnapshot>>,
    pub config_dir: PathBuf,
    pub ui: Mutex<UiPrefs>,
    pub island_size: Mutex<(f64, f64)>,
    pub drag_origin: Mutex<Option<(f64, f64, f64)>>,
    pub user_visible: AtomicBool,
}

const INITIAL_SIZE: (f64, f64) = (348.0, 68.0);
const TRAY_FRAME_MS: u64 = 350;

pub(crate) fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn error_snapshot(title: &str, detail: &str) -> IslandSnapshot {
    IslandSnapshot {
        face: FaceState::Error,
        primary: Some(SessionView {
            session_id: String::new(),
            project: "NEX Island".into(),
            state: FaceState::Error,
            source: None,
            title: title.into(),
            detail: detail.into(),
            updated_at: now_ms(),
        }),
        decisions: vec![],
        sessions: 0,
        alerts: vec![],
        overdue: false,
    }
}

pub fn emit_error(app: &AppHandle, title: &str, detail: &str) {
    let _ = app.emit(SNAPSHOT_EVENT, error_snapshot(title, detail));
}

fn migrate_config_dir(base: &Path) -> (PathBuf, Option<String>) {
    let current = base.join("nex-island");
    let legacy = base.join("claude-island");

    if !legacy.exists() {
        return (current, None);
    }

    if !current.exists() {
        return match std::fs::rename(&legacy, &current) {
            Ok(()) => (current, None),
            Err(e) => (
                legacy.clone(),
                Some(format!(
                    "Não foi possível migrar os dados de {} para {} ({e}); o app continuará usando a pasta antiga",
                    legacy.display(),
                    current.display()
                )),
            ),
        };
    }

    for file in ["config.json", "tasks.json"] {
        let source = legacy.join(file);
        let destination = current.join(file);
        if source.exists() && !destination.exists() {
            if let Err(e) = std::fs::copy(&source, &destination) {
                return (
                    legacy.clone(),
                    Some(format!(
                        "Não foi possível migrar {} para {} ({e}); o app continuará usando a pasta antiga",
                        source.display(),
                        destination.display()
                    )),
                );
            }
        }
    }

    (current, None)
}

fn config_dir() -> (PathBuf, Option<String>) {
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
    let base = paths::data_base(paths::Os::CURRENT, &paths::home(), appdata);
    migrate_config_dir(&base)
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
    let project = project_of(&cwd);
    if cfg!(target_os = "macos") {
        // osascript can take seconds; keep the island responsive.
        let shared = state.shared.clone();
        std::thread::spawn(move || focus_and_notify(&shared, pid, &project));
        return true;
    }
    focus_and_notify(&state.shared, pid, &project)
}

fn focus_and_notify(shared: &Shared, pid: Option<u32>, project: &str) -> bool {
    let focused = focus::focus_session(pid, project);
    if !focused {
        if let Some((title, detail)) = focus::focus_blocker() {
            shared.store.lock().unwrap().notice(title, detail, now_ms());
            shared.notify();
        }
    }
    focused
}

#[tauri::command]
fn get_snapshot(state: State<AppState>) -> IslandSnapshot {
    let error = state.startup_error.lock().unwrap().clone();
    alerts::with_startup_error(error, server::current_snapshot(&state.shared))
}

fn start_server(app: &AppHandle, shared: Arc<Shared>) -> Result<(), String> {
    let port = shared.config.port;
    let listener = std::net::TcpListener::bind(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let server_handle = app.clone();
    let serve_shared = shared.clone();
    tauri::async_runtime::spawn(async move {
        let result = match tokio::net::TcpListener::from_std(listener) {
            Ok(l) => server::serve(serve_shared, l).await,
            Err(e) => Err(e.into()),
        };
        if let Err(e) = result {
            emit_error(&server_handle, "Servidor parou", &format!("{e:#}"));
        }
    });
    Ok(())
}

fn start_ticker(app: &AppHandle, shared: Arc<Shared>) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        let mut shown_alerts: Vec<String> = Vec::new();
        loop {
            interval.tick().await;
            let changed = shared.store.lock().unwrap().tick(now_ms());
            let alerts: Vec<String> = alert_views(shared.tasks.lock().unwrap().tasks(), task_commands::local_now())
                .into_iter()
                .map(|a| a.task_id)
                .collect();
            if changed || alerts != shown_alerts {
                shared.notify();
            }
            shown_alerts = alerts;
            sync_visibility(&handle, !shown_alerts.is_empty());
        }
    });
}

fn sync_visibility(app: &AppHandle, has_alert: bool) {
    let (Some(state), Some(w)) = (app.try_state::<AppState>(), app.get_webview_window("main")) else {
        return;
    };
    let shown = w.is_visible().unwrap_or(false);
    match alerts::visibility_change(state.user_visible.load(Ordering::SeqCst), has_alert, shown) {
        Some(true) => {
            let _ = w.show();
        }
        Some(false) => {
            let _ = w.hide();
        }
        None => {}
    }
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
    let (dir, migration_error) = config_dir();
    let (config, config_error) = match (migration_error, config::load_or_create(&dir)) {
        (migration_error, Ok(config)) => (config, migration_error),
        (migration_error, Err(e)) => {
            let error = match migration_error {
                Some(migration) => format!("{migration}; erro ao carregar configuração: {e:#}"),
                None => format!("{e:#}"),
            };
            (AppConfig::default(), Some(error))
        }
    };
    let prefs = config.ui.clone();
    let (task_book, tasks_error) = tasks::load(&dir, now_ms());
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
        tasks: Mutex::new(task_book),
        local_now: Box::new(task_commands::local_now),
    });
    if let Some(e) = tasks_error {
        shared.store.lock().unwrap().notice("Tarefas", &e, now_ms());
    }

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
        user_visible: AtomicBool::new(true),
    });

    app.manage(claude::UsageState::default());
    start_ticker(&handle, shared.clone());
    tray::build(&handle)?;
    if let Some(t) = tooltip {
        tray::set_tooltip(&handle, &t);
    }
    animate_tray(&handle, shared);

    #[cfg(target_os = "macos")]
    {
        app.set_activation_policy(tauri::ActivationPolicy::Accessory);
        window::start_cursor_watch(&handle);
    }

    if let Some(w) = app.get_webview_window("main") {
        window::make_non_activating(&w);
        let _ = window::place(&w, INITIAL_SIZE.0, INITIAL_SIZE.1, &prefs);
        w.set_background_color(Some(tauri::window::Color(0, 0, 0, 0)))?;
        let _ = w.show();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir() -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("nex-island-migration-{unique}"));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn moves_legacy_data_when_new_directory_is_missing() {
        let base = scratch_dir();
        let legacy = base.join("claude-island");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("config.json"), r#"{"port":47823}"#).unwrap();
        std::fs::write(legacy.join("tasks.json"), r#"{"tasks":[]}"#).unwrap();

        let (current, error) = migrate_config_dir(&base);

        assert!(error.is_none());
        assert_eq!(current, base.join("nex-island"));
        assert_eq!(
            std::fs::read_to_string(current.join("config.json")).unwrap(),
            r#"{"port":47823}"#
        );
        assert_eq!(
            std::fs::read_to_string(current.join("tasks.json")).unwrap(),
            r#"{"tasks":[]}"#
        );
        assert!(!legacy.exists());
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn copies_missing_files_without_overwriting_existing_data() {
        let base = scratch_dir();
        let legacy = base.join("claude-island");
        let current = base.join("nex-island");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::create_dir_all(&current).unwrap();
        std::fs::write(legacy.join("config.json"), "legacy config").unwrap();
        std::fs::write(legacy.join("tasks.json"), "legacy tasks").unwrap();
        std::fs::write(current.join("config.json"), "current config").unwrap();

        let (migrated, error) = migrate_config_dir(&base);

        assert!(error.is_none());
        assert_eq!(migrated, current);
        assert_eq!(
            std::fs::read_to_string(current.join("config.json")).unwrap(),
            "current config"
        );
        assert_eq!(
            std::fs::read_to_string(current.join("tasks.json")).unwrap(),
            "legacy tasks"
        );
        assert!(legacy.exists());
        std::fs::remove_dir_all(base).unwrap();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                app.state::<AppState>().user_visible.store(true, Ordering::SeqCst);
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
            settings::set_island_visible,
            window::set_keyboard_focus,
            task_commands::list_tasks,
            task_commands::save_task,
            task_commands::set_task_done,
            task_commands::snooze_alert,
            task_commands::delete_task,
            claude::get_usage,
            claude::new_claude_session
        ])
        .setup(setup)
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
