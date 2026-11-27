use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};

pub const LEAD_OPTIONS: [u32; 6] = [0, 5, 10, 15, 30, 60];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskSource {
    #[default]
    Manual,
}

impl<'de> Deserialize<'de> for TaskSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?;
        Ok(TaskSource::Manual)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub date: String,
    pub time: String,
    pub lead_minutes: u32,
    #[serde(default)]
    pub source: TaskSource,
    #[serde(default)]
    pub done_at: Option<u64>,
    #[serde(default)]
    pub alert_ack_at: Option<u64>,
    pub created_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskInput {
    #[serde(default)]
    pub id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub date: String,
    pub time: String,
    pub lead_minutes: u32,
}

fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

fn parse_time(s: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(s, "%H:%M").ok()
}

pub fn due_at(t: &Task) -> Option<NaiveDateTime> {
    Some(parse_date(&t.date)?.and_time(parse_time(&t.time)?))
}

pub fn alert_at(t: &Task) -> Option<NaiveDateTime> {
    Some(due_at(t)? - Duration::minutes(t.lead_minutes as i64))
}

fn alert_passed(t: &Task, now: NaiveDateTime) -> bool {
    alert_at(t).is_some_and(|a| a <= now)
}

pub fn is_active_alert(t: &Task, now: NaiveDateTime) -> bool {
    t.done_at.is_none() && t.alert_ack_at.is_none() && alert_passed(t, now)
}

pub fn is_snoozed_overdue(t: &Task, now: NaiveDateTime) -> bool {
    t.done_at.is_none() && t.alert_ack_at.is_some() && alert_passed(t, now)
}

pub fn apply_input(existing: Option<&Task>, input: TaskInput, id: String, now_ms: u64, now: NaiveDateTime) -> Result<Task, String> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err("Informe o nome da tarefa".into());
    }
    if parse_date(&input.date).is_none() {
        return Err("Data inválida".into());
    }
    if parse_time(&input.time).is_none() {
        return Err("Horário inválido".into());
    }
    if !LEAD_OPTIONS.contains(&input.lead_minutes) {
        return Err("Antecedência inválida".into());
    }
    let schedule_changed = existing.is_none_or(|e| e.date != input.date || e.time != input.time || e.lead_minutes != input.lead_minutes);
    let mut task = Task {
        id,
        title,
        description: input.description.trim().to_string(),
        date: input.date,
        time: input.time,
        lead_minutes: input.lead_minutes,
        source: existing.map(|e| e.source).unwrap_or_default(),
        done_at: existing.and_then(|e| e.done_at),
        alert_ack_at: existing.and_then(|e| e.alert_ack_at),
        created_at: existing.map(|e| e.created_at).unwrap_or(now_ms),
    };
    if schedule_changed {
        task.alert_ack_at = (task.done_at.is_none() && alert_passed(&task, now)).then_some(now_ms);
    }
    Ok(task)
}

fn by_schedule(a: &Task, b: &Task) -> std::cmp::Ordering {
    (&a.date, &a.time).cmp(&(&b.date, &b.time))
}

pub fn day_list(tasks: &[Task], day: NaiveDate, today: NaiveDate) -> Vec<Task> {
    let key = day.format("%Y-%m-%d").to_string();
    let mut overdue: Vec<Task> = if day == today {
        tasks.iter().filter(|t| t.done_at.is_none() && parse_date(&t.date).is_some_and(|d| d < today)).cloned().collect()
    } else {
        vec![]
    };
    let mut open: Vec<Task> = tasks.iter().filter(|t| t.date == key && t.done_at.is_none()).cloned().collect();
    let mut done: Vec<Task> = tasks.iter().filter(|t| t.date == key && t.done_at.is_some()).cloned().collect();
    overdue.sort_by(by_schedule);
    open.sort_by(by_schedule);
    done.sort_by(by_schedule);
    overdue.into_iter().chain(open).chain(done).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, NaiveDateTime};

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn task(id: &str, date: &str, time: &str, lead: u32) -> Task {
        Task {
            id: id.into(),
            title: id.into(),
            description: String::new(),
            date: date.into(),
            time: time.into(),
            lead_minutes: lead,
            source: TaskSource::Manual,
            done_at: None,
            alert_ack_at: None,
            created_at: 1,
        }
    }

    fn input(title: &str, date: &str, time: &str, lead: u32) -> TaskInput {
        TaskInput { id: None, title: title.into(), description: String::new(), date: date.into(), time: time.into(), lead_minutes: lead }
    }

    #[test]
    fn alert_at_subtracts_lead() {
        assert_eq!(alert_at(&task("a", "2026-11-26", "16:00", 5)), Some(at("2026-11-26 15:55")));
        assert_eq!(due_at(&task("a", "2026-11-26", "16:00", 5)), Some(at("2026-11-26 16:00")));
    }

    #[test]
    fn alert_at_crosses_midnight() {
        assert_eq!(alert_at(&task("a", "2026-11-27", "00:03", 5)), Some(at("2026-11-26 23:58")));
    }

    #[test]
    fn active_only_after_alert_time() {
        let t = task("a", "2026-11-26", "16:00", 5);
        assert!(!is_active_alert(&t, at("2026-11-26 15:54")));
        assert!(is_active_alert(&t, at("2026-11-26 15:55")));
        assert!(!is_active_alert(&Task { done_at: Some(9), ..t.clone() }, at("2026-11-26 15:55")));
        assert!(!is_active_alert(&Task { alert_ack_at: Some(9), ..t }, at("2026-11-26 15:55")));
    }

    #[test]
    fn snoozed_overdue_needs_ack_and_past_alert() {
        let t = task("a", "2026-11-26", "16:00", 5);
        assert!(!is_snoozed_overdue(&t, at("2026-11-26 16:30")));
        let acked = Task { alert_ack_at: Some(9), ..t };
        assert!(!is_snoozed_overdue(&acked, at("2026-11-26 15:00")));
        assert!(is_snoozed_overdue(&acked, at("2026-11-26 15:56")));
        assert!(!is_snoozed_overdue(&Task { done_at: Some(9), ..acked }, at("2026-11-26 15:56")));
    }

    #[test]
    fn edit_rearms_only_on_schedule_change() {
        let now = at("2026-11-26 15:56");
        let acked = Task { alert_ack_at: Some(9), ..task("a", "2026-11-26", "16:00", 5) };
        let renamed = apply_input(Some(&acked), TaskInput { id: Some("a".into()), ..input("novo", "2026-11-26", "16:00", 5) }, "a".into(), 100, now).unwrap();
        assert_eq!(renamed.title, "novo");
        assert_eq!(renamed.alert_ack_at, Some(9));
        let moved = apply_input(Some(&acked), TaskInput { id: Some("a".into()), ..input("a", "2026-11-26", "17:00", 5) }, "a".into(), 100, now).unwrap();
        assert_eq!(moved.alert_ack_at, None);
        assert_eq!(moved.created_at, 1);
    }

    #[test]
    fn new_task_in_the_past_is_born_acknowledged() {
        let now = at("2026-11-26 15:00");
        let past = apply_input(None, input("x", "2026-11-26", "10:00", 5), "id".into(), 100, now).unwrap();
        assert_eq!(past.alert_ack_at, Some(100));
        assert_eq!(past.created_at, 100);
        let future = apply_input(None, input("x", "2026-11-26", "16:00", 5), "id".into(), 100, now).unwrap();
        assert_eq!(future.alert_ack_at, None);
    }

    #[test]
    fn rejects_empty_title_and_bad_lead() {
        let now = at("2026-11-26 15:00");
        assert!(apply_input(None, input("  ", "2026-11-26", "16:00", 5), "id".into(), 1, now).is_err());
        assert!(apply_input(None, input("x", "2026-11-26", "16:00", 7), "id".into(), 1, now).is_err());
        assert!(apply_input(None, input("x", "2026-11-26", "25:00", 5), "id".into(), 1, now).is_err());
        assert!(apply_input(None, input("x", "26/11/2026", "16:00", 5), "id".into(), 1, now).is_err());
        let ok = apply_input(None, input(" x ", "2026-11-26", "16:00", 0), "id".into(), 1, now).unwrap();
        assert_eq!(ok.title, "x");
    }

    #[test]
    fn day_list_orders_overdue_open_done() {
        let tasks = vec![
            task("t1730", "2026-11-26", "17:30", 5),
            Task { done_at: Some(5), ..task("done", "2026-11-26", "09:00", 5) },
            task("yesterday", "2026-11-25", "10:00", 5),
            task("t1600", "2026-11-26", "16:00", 5),
            task("tomorrow", "2026-11-27", "08:00", 5),
            Task { done_at: Some(5), ..task("olddone", "2026-11-25", "08:00", 5) },
        ];
        let ids = |v: Vec<Task>| v.into_iter().map(|t| t.id).collect::<Vec<_>>();
        assert_eq!(ids(day_list(&tasks, day("2026-11-26"), day("2026-11-26"))), ["yesterday", "t1600", "t1730", "done"]);
        assert_eq!(ids(day_list(&tasks, day("2026-11-27"), day("2026-11-26"))), ["tomorrow"]);
        assert_eq!(ids(day_list(&tasks, day("2026-11-25"), day("2026-11-26"))), ["yesterday", "olddone"]);
    }

    #[test]
    fn unknown_source_falls_back_to_manual() {
        let v = serde_json::json!({"id":"a","title":"a","description":"","date":"2026-11-26","time":"16:00","leadMinutes":5,"source":"outlook","doneAt":null,"alertAckAt":null,"createdAt":1});
        let t: Task = serde_json::from_value(v).unwrap();
        assert_eq!(t.source, TaskSource::Manual);
        assert_eq!(serde_json::to_value(&t).unwrap()["source"], "manual");
    }
}
