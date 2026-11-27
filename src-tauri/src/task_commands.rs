use chrono::{Local, NaiveDate, NaiveDateTime};
use island_core::tasks::{Task, TaskInput, day_list};
use tauri::{AppHandle, Emitter, State};

use crate::{AppState, now_ms};

const TASKS_EVENT: &str = "island://tasks";

pub fn local_now() -> NaiveDateTime {
    Local::now().naive_local()
}

fn finish<T>(app: &AppHandle, state: &AppState, ok: bool, value: T) -> T {
    if ok {
        let _ = app.emit(TASKS_EVENT, ());
        state.shared.notify();
    }
    value
}

#[tauri::command]
pub fn list_tasks(date: String, state: State<AppState>) -> Result<Vec<Task>, String> {
    let day = NaiveDate::parse_from_str(&date, "%Y-%m-%d").map_err(|e| e.to_string())?;
    let book = state.shared.tasks.lock().unwrap();
    Ok(day_list(book.tasks(), day, Local::now().date_naive()))
}

#[tauri::command]
pub fn save_task(input: TaskInput, app: AppHandle, state: State<AppState>) -> Result<Task, String> {
    let result = state.shared.tasks.lock().unwrap().save_task(input, now_ms(), local_now());
    finish(&app, &state, result.is_ok(), result)
}

#[tauri::command]
pub fn set_task_done(id: String, done: bool, app: AppHandle, state: State<AppState>) -> bool {
    let ok = state.shared.tasks.lock().unwrap().set_done(&id, done, now_ms(), local_now());
    finish(&app, &state, ok, ok)
}

#[tauri::command]
pub fn snooze_alert(id: String, app: AppHandle, state: State<AppState>) -> bool {
    let ok = state.shared.tasks.lock().unwrap().snooze(&id, now_ms());
    finish(&app, &state, ok, ok)
}

#[tauri::command]
pub fn delete_task(id: String, app: AppHandle, state: State<AppState>) -> bool {
    let ok = state.shared.tasks.lock().unwrap().delete(&id);
    finish(&app, &state, ok, ok)
}
