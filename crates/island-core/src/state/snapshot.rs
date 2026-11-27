use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FaceState {
    Sleeping,
    Idle,
    Thinking,
    Happy,
    Error,
    Surprised,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    #[default]
    Claude,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub session_id: String,
    pub project: String,
    pub state: FaceState,
    pub source: Option<Source>,
    pub title: String,
    pub detail: String,
    pub updated_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionView {
    pub id: String,
    pub session_id: String,
    pub project: String,
    pub tool_name: String,
    pub summary: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertView {
    pub task_id: String,
    pub title: String,
    pub description: String,
    pub date: String,
    pub time: String,
    pub due_at: String,
    pub alert_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IslandSnapshot {
    pub face: FaceState,
    pub primary: Option<SessionView>,
    pub decisions: Vec<DecisionView>,
    pub sessions: usize,
    pub alerts: Vec<AlertView>,
    pub overdue: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_serializes_camel_case_and_lowercase_face() {
        let snap = IslandSnapshot {
            face: FaceState::Surprised,
            primary: Some(SessionView {
                session_id: "a".into(),
                project: "p".into(),
                state: FaceState::Thinking,
                source: Some(Source::Claude),
                title: "t".into(),
                detail: "d".into(),
                updated_at: 1,
            }),
            decisions: vec![],
            sessions: 1,
            alerts: vec![],
            overdue: false,
        };
        let v = serde_json::to_value(&snap).unwrap();
        assert_eq!(v["face"], "surprised");
        assert_eq!(v["primary"]["sessionId"], "a");
        assert_eq!(v["primary"]["updatedAt"], 1);
        assert_eq!(v["primary"]["state"], "thinking");
        assert_eq!(v["primary"]["source"], "claude");
        assert_eq!(v["alerts"], serde_json::json!([]));
        assert_eq!(v["overdue"], false);
    }
}
