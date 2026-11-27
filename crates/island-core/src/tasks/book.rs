use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use super::model::{Task, TaskInput, alert_at, apply_input};

const FILE: &str = "tasks.json";
const KEEP_DONE_MS: u64 = 30 * 86_400_000;

#[derive(Serialize, Deserialize, Default)]
struct TaskFile {
    tasks: Vec<Task>,
}

pub struct TaskBook {
    path: PathBuf,
    tasks: Vec<Task>,
    read_only: bool,
}

pub fn load(dir: &Path, now_ms: u64) -> (TaskBook, Option<String>) {
    let path = dir.join(FILE);
    let (mut tasks, error, read_only) = match std::fs::read(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (vec![], None, false),
        Err(e) => (vec![], Some(format!("tasks.json não pôde ser lido ({e}); as tarefas não serão salvas até reiniciar")), true),
        Ok(bytes) => match serde_json::from_slice::<TaskFile>(&bytes) {
            Ok(file) => (file.tasks, None, false),
            Err(e) => {
                let backup = dir.join(format!("{FILE}.bak-{now_ms}"));
                match std::fs::rename(&path, &backup) {
                    Ok(()) => (vec![], Some(format!("tasks.json inválido ({e}); arquivo salvo como {}", backup.display())), false),
                    Err(m) => (vec![], Some(format!("tasks.json inválido ({e}) e o backup falhou ({m}); as tarefas não serão salvas")), true),
                }
            }
        },
    };
    let cutoff = now_ms.saturating_sub(KEEP_DONE_MS);
    tasks.retain(|t| t.done_at.is_none_or(|d| d >= cutoff));
    (TaskBook { path, tasks, read_only }, error)
}

fn new_id() -> String {
    let bytes: [u8; 8] = rand::random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl TaskBook {
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    fn persist(&self, tasks: &[Task]) -> Result<(), String> {
        if self.read_only {
            return Err("O arquivo de tarefas não pôde ser lido; reinicie o app".into());
        }
        let text = serde_json::to_string_pretty(&TaskFile { tasks: tasks.to_vec() }).map_err(|e| e.to_string())?;
        let tmp = self.path.with_extension("json.tmp");
        let mut file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        file.write_all(text.as_bytes()).and_then(|_| file.sync_all()).map_err(|e| e.to_string())?;
        drop(file);
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }

    fn commit(&mut self, next: Vec<Task>) -> Result<(), String> {
        self.persist(&next)?;
        self.tasks = next;
        Ok(())
    }

    fn update(&mut self, id: &str, change: impl FnOnce(&mut Task)) -> bool {
        let Some(pos) = self.tasks.iter().position(|t| t.id == id) else { return false };
        let mut next = self.tasks.clone();
        change(&mut next[pos]);
        self.commit(next).is_ok()
    }

    pub fn save_task(&mut self, input: TaskInput, now_ms: u64, now: NaiveDateTime) -> Result<Task, String> {
        let mut next = self.tasks.clone();
        let task = match input.id.clone() {
            Some(id) => {
                let pos = next.iter().position(|t| t.id == id).ok_or("Tarefa não encontrada")?;
                let task = apply_input(Some(&next[pos]), input, id, now_ms, now)?;
                next[pos] = task.clone();
                task
            }
            None => {
                let task = apply_input(None, input, new_id(), now_ms, now)?;
                next.push(task.clone());
                task
            }
        };
        self.commit(next)?;
        Ok(task)
    }

    pub fn set_done(&mut self, id: &str, done: bool, now_ms: u64, now: NaiveDateTime) -> bool {
        self.update(id, |t| {
            if done {
                t.done_at = Some(now_ms);
            } else {
                t.done_at = None;
                if alert_at(t).is_some_and(|a| a <= now) {
                    t.alert_ack_at = Some(now_ms);
                }
            }
        })
    }

    pub fn snooze(&mut self, id: &str, now_ms: u64) -> bool {
        self.update(id, |t| t.alert_ack_at = Some(now_ms))
    }

    pub fn delete(&mut self, id: &str) -> bool {
        if !self.tasks.iter().any(|t| t.id == id) {
            return false;
        }
        let next = self.tasks.iter().filter(|t| t.id != id).cloned().collect();
        self.commit(next).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDateTime;

    const DAY_MS: u64 = 86_400_000;
    const NOW_MS: u64 = 100 * DAY_MS;

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn input(title: &str, time: &str) -> TaskInput {
        TaskInput { id: None, title: title.into(), description: "d".into(), date: "2026-11-26".into(), time: time.into(), lead_minutes: 5 }
    }

    #[test]
    fn missing_file_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let (book, err) = load(dir.path(), NOW_MS);
        assert!(book.tasks().is_empty());
        assert!(err.is_none());
    }

    #[test]
    fn save_then_reload_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let (mut book, _) = load(dir.path(), NOW_MS);
        let saved = book.save_task(input("Reunião", "16:00"), NOW_MS, at("2026-11-26 15:00")).unwrap();
        assert_eq!(saved.id.len(), 16);
        let edited = book.save_task(TaskInput { id: Some(saved.id.clone()), ..input("Reunião de deploy", "16:00") }, NOW_MS, at("2026-11-26 15:00")).unwrap();
        assert_eq!(edited.id, saved.id);
        let (again, err) = load(dir.path(), NOW_MS);
        assert!(err.is_none());
        assert_eq!(again.tasks(), &[edited]);
    }

    #[test]
    fn save_rejects_unknown_id() {
        let dir = tempfile::tempdir().unwrap();
        let (mut book, _) = load(dir.path(), NOW_MS);
        assert!(book.save_task(TaskInput { id: Some("nope".into()), ..input("x", "16:00") }, NOW_MS, at("2026-11-26 15:00")).is_err());
    }

    #[test]
    fn corrupt_file_is_backed_up_and_starts_empty() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("tasks.json"), "{oops").unwrap();
        let (book, err) = load(dir.path(), NOW_MS);
        assert!(book.tasks().is_empty());
        assert!(err.is_some());
        let backup = dir.path().join(format!("tasks.json.bak-{NOW_MS}"));
        assert_eq!(std::fs::read_to_string(backup).unwrap(), "{oops");
        assert!(!dir.path().join("tasks.json").exists());
    }

    #[test]
    fn invalid_utf8_is_backed_up_like_corrupt_json() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("tasks.json"), [0xff, 0xfe, 0x00]).unwrap();
        let (book, err) = load(dir.path(), NOW_MS);
        assert!(book.tasks().is_empty());
        assert!(err.is_some());
        assert!(dir.path().join(format!("tasks.json.bak-{NOW_MS}")).exists());
    }

    #[test]
    fn unreadable_file_is_kept_and_the_book_refuses_to_save() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        std::fs::create_dir(&path).unwrap();
        let (mut book, err) = load(dir.path(), NOW_MS);
        assert!(err.is_some());
        assert!(book.save_task(input("x", "16:00"), NOW_MS, at("2026-11-26 15:00")).is_err());
        assert!(path.is_dir());
    }

    #[test]
    fn purges_done_older_than_30_days() {
        let dir = tempfile::tempdir().unwrap();
        let (mut book, _) = load(dir.path(), NOW_MS);
        let now = at("2026-11-26 15:00");
        let old = book.save_task(input("old", "08:00"), NOW_MS, now).unwrap();
        let recent = book.save_task(input("recent", "09:00"), NOW_MS, now).unwrap();
        let open = book.save_task(input("open", "10:00"), NOW_MS, now).unwrap();
        book.set_done(&old.id, true, NOW_MS - 31 * DAY_MS, now);
        book.set_done(&recent.id, true, NOW_MS - 29 * DAY_MS, now);
        let (again, _) = load(dir.path(), NOW_MS);
        let ids: Vec<_> = again.tasks().iter().map(|t| t.id.clone()).collect();
        assert_eq!(ids, [recent.id, open.id]);
    }

    #[test]
    fn reopen_past_task_stays_acknowledged() {
        let dir = tempfile::tempdir().unwrap();
        let (mut book, _) = load(dir.path(), NOW_MS);
        let t = book.save_task(input("x", "16:00"), NOW_MS, at("2026-11-26 15:00")).unwrap();
        assert!(book.set_done(&t.id, true, NOW_MS, at("2026-11-26 15:10")));
        assert!(book.set_done(&t.id, false, NOW_MS + 1, at("2026-11-26 17:00")));
        let reopened = &book.tasks()[0];
        assert_eq!(reopened.done_at, None);
        assert_eq!(reopened.alert_ack_at, Some(NOW_MS + 1));
    }

    #[test]
    fn snooze_marks_the_alert_acknowledged() {
        let dir = tempfile::tempdir().unwrap();
        let (mut book, _) = load(dir.path(), NOW_MS);
        let t = book.save_task(input("x", "16:00"), NOW_MS, at("2026-11-26 15:00")).unwrap();
        assert!(book.snooze(&t.id, NOW_MS + 5));
        assert_eq!(book.tasks()[0].alert_ack_at, Some(NOW_MS + 5));
    }

    #[test]
    fn snooze_and_delete_return_false_for_unknown_id() {
        let dir = tempfile::tempdir().unwrap();
        let (mut book, _) = load(dir.path(), NOW_MS);
        let t = book.save_task(input("x", "16:00"), NOW_MS, at("2026-11-26 15:00")).unwrap();
        assert!(!book.snooze("nope", NOW_MS));
        assert!(!book.delete("nope"));
        assert!(!book.set_done("nope", true, NOW_MS, at("2026-11-26 15:00")));
        assert!(book.delete(&t.id));
        assert!(load(dir.path(), NOW_MS).0.tasks().is_empty());
    }
}
