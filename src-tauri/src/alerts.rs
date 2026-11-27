use island_core::state::IslandSnapshot;

pub fn with_startup_error(error: Option<IslandSnapshot>, current: IslandSnapshot) -> IslandSnapshot {
    match error {
        Some(e) if current.alerts.is_empty() => IslandSnapshot { overdue: current.overdue, ..e },
        _ => current,
    }
}

pub fn visibility_change(pref_visible: bool, has_alert: bool, shown: bool) -> Option<bool> {
    match (has_alert, shown) {
        (true, false) => Some(true),
        (false, true) if !pref_visible => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use island_core::state::{AlertView, FaceState, IslandSnapshot};

    fn snap(face: FaceState, alerts: Vec<AlertView>, overdue: bool) -> IslandSnapshot {
        IslandSnapshot { face, primary: None, decisions: vec![], sessions: 0, alerts, overdue }
    }

    fn alert() -> AlertView {
        AlertView { task_id: "t".into(), title: "x".into(), description: String::new(), date: "2026-11-26".into(), time: "16:00".into(), due_at: "2026-11-26T16:00".into(), alert_at: "2026-11-26T15:55".into() }
    }

    #[test]
    fn startup_error_gives_way_to_alerts() {
        let error = snap(FaceState::Error, vec![], false);
        assert_eq!(with_startup_error(Some(error.clone()), snap(FaceState::Idle, vec![], true)), IslandSnapshot { overdue: true, ..error.clone() });
        let current = snap(FaceState::Surprised, vec![alert()], false);
        assert_eq!(with_startup_error(Some(error), current.clone()), current);
        assert_eq!(with_startup_error(None, current.clone()), current);
    }

    #[test]
    fn visibility_follows_alerts_over_the_user_choice() {
        let cases = [
            ((false, true, false), Some(true)),
            ((false, false, true), Some(false)),
            ((true, false, true), None),
            ((false, true, true), None),
            ((true, true, true), None),
            ((false, false, false), None),
            ((true, false, false), None),
        ];
        for ((pref, alert, shown), expected) in cases {
            assert_eq!(visibility_change(pref, alert, shown), expected, "{pref} {alert} {shown}");
        }
    }
}
