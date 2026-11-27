use chrono::NaiveDateTime;

use super::model::{Task, alert_at, due_at, is_active_alert, is_snoozed_overdue};
use crate::state::AlertView;

const STAMP: &str = "%Y-%m-%dT%H:%M";

pub fn alert_views(tasks: &[Task], now: NaiveDateTime) -> Vec<AlertView> {
    let mut active: Vec<&Task> = tasks.iter().filter(|t| is_active_alert(t, now)).collect();
    active.sort_by_key(|t| (alert_at(t), due_at(t)));
    active
        .into_iter()
        .map(|t| AlertView {
            task_id: t.id.clone(),
            title: t.title.clone(),
            description: t.description.clone(),
            date: t.date.clone(),
            time: t.time.clone(),
            due_at: due_at(t).map(|d| d.format(STAMP).to_string()).unwrap_or_default(),
            alert_at: alert_at(t).map(|d| d.format(STAMP).to_string()).unwrap_or_default(),
        })
        .collect()
}

pub fn has_snoozed_overdue(tasks: &[Task], now: NaiveDateTime) -> bool {
    tasks.iter().any(|t| is_snoozed_overdue(t, now))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::{Task, TaskSource};
    use chrono::NaiveDateTime;

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn task(id: &str, time: &str, lead: u32) -> Task {
        Task { id: id.into(), title: format!("T {id}"), description: "d".into(), date: "2026-11-26".into(), time: time.into(), lead_minutes: lead, source: TaskSource::Manual, done_at: None, alert_ack_at: None, created_at: 1 }
    }

    #[test]
    fn alert_views_lists_only_active_alerts_in_order() {
        let tasks = vec![
            task("late", "16:00", 0),
            task("early", "15:58", 5),
            task("future", "17:00", 5),
            Task { done_at: Some(1), ..task("done", "15:00", 5) },
            Task { alert_ack_at: Some(1), ..task("acked", "15:00", 5) },
        ];
        let views = alert_views(&tasks, at("2026-11-26 16:00"));
        let ids: Vec<_> = views.iter().map(|v| v.task_id.as_str()).collect();
        assert_eq!(ids, ["early", "late"]);
        assert_eq!(views[0].alert_at, "2026-11-26T15:53");
        assert_eq!(views[0].due_at, "2026-11-26T15:58");
        assert_eq!(views[0].title, "T early");
    }

    #[test]
    fn overdue_flag_tracks_snoozed_tasks() {
        let acked = Task { alert_ack_at: Some(1), ..task("a", "16:00", 5) };
        assert!(!has_snoozed_overdue(&[acked.clone()], at("2026-11-26 15:00")));
        assert!(has_snoozed_overdue(&[acked], at("2026-11-26 15:56")));
        assert!(!has_snoozed_overdue(&[task("b", "16:00", 5)], at("2026-11-26 16:30")));
    }
}
