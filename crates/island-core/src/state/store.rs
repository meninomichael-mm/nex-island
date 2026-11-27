use crate::hooks::{HookEvent, SessionRef};

use std::collections::HashMap;

use super::{DecisionView, FaceState, IslandSnapshot, SessionView, Source};

struct Session {
    project: String,
    cwd: String,
    pid: Option<u32>,
    source: Source,
    state: FaceState,
    prompt_title: String,
    detail: String,
    updated_at: u64,
}

pub struct SessionStore {
    happy_ms: u64,
    sleep_ms: u64,
    sessions: HashMap<String, Session>,
    asleep: bool,
    notice: Option<Notice>,
}

struct Notice {
    title: String,
    detail: String,
    until: u64,
}

const NOTICE_MS: u64 = 10_000;

fn default_title(state: FaceState) -> &'static str {
    match state {
        FaceState::Sleeping => "Zzz",
        FaceState::Idle => "Tudo tranquilo",
        FaceState::Thinking => "Trabalhando…",
        FaceState::Happy => "Pronto!",
        FaceState::Error => "Deu ruim",
        FaceState::Surprised => "Preciso de você",
    }
}

fn joined(prefix: &str, text: &str) -> String {
    match (prefix.is_empty(), text.is_empty()) {
        (true, _) => text.to_string(),
        (false, true) => prefix.to_string(),
        (false, false) => format!("{prefix}: {text}"),
    }
}

impl SessionStore {
    pub fn new(happy_ms: u64, sleep_ms: u64) -> Self {
        Self { happy_ms, sleep_ms, sessions: HashMap::new(), asleep: true, notice: None }
    }

    pub fn notice(&mut self, title: &str, detail: &str, now_ms: u64) {
        self.notice = Some(Notice { title: title.into(), detail: detail.into(), until: now_ms + NOTICE_MS });
    }

    pub fn apply(&mut self, s: &SessionRef, e: &HookEvent, now_ms: u64) {
        self.apply_event(s, e, now_ms);
        self.asleep = self.is_asleep(now_ms);
    }

    fn apply_event(&mut self, s: &SessionRef, e: &HookEvent, now_ms: u64) {
        if *e == HookEvent::SessionEnd {
            self.sessions.remove(&s.session_id);
            return;
        }
        let session = self.sessions.entry(s.session_id.clone()).or_insert_with(|| Session {
            project: s.project.clone(),
            cwd: s.cwd.clone(),
            pid: None,
            source: Source::Claude,
            state: FaceState::Idle,
            prompt_title: String::new(),
            detail: String::new(),
            updated_at: now_ms,
        });
        if !s.cwd.is_empty() {
            session.cwd = s.cwd.clone();
            session.project = s.project.clone();
        }
        session.updated_at = now_ms;
        let (state, detail) = match e {
            HookEvent::SessionStart => (FaceState::Idle, String::new()),
            HookEvent::UserPromptSubmit { title } => {
                session.prompt_title = title.clone();
                (FaceState::Thinking, String::new())
            }
            HookEvent::Stop { summary } => (FaceState::Happy, summary.clone()),
            HookEvent::StopFailure { error } => (FaceState::Error, error.clone()),
            HookEvent::PostToolUseFailure { tool_name, error } => (FaceState::Error, joined(tool_name, error)),
            HookEvent::PermissionRequest { tool_name, summary } => (FaceState::Surprised, joined(tool_name, summary)),
            HookEvent::Notification { kind, .. }
                if kind == "permission_prompt" && session.state == FaceState::Surprised =>
            {
                return;
            }
            HookEvent::Notification { message, .. } => (FaceState::Surprised, message.clone()),
            HookEvent::PostToolUse | HookEvent::PermissionDenied => (FaceState::Thinking, String::new()),
            HookEvent::SessionEnd => unreachable!(),
        };
        session.state = state;
        session.detail = detail;
    }

    pub fn tick(&mut self, now_ms: u64) -> bool {
        let mut changed = false;
        for s in self.sessions.values_mut() {
            if s.state == FaceState::Happy && now_ms >= s.updated_at + self.happy_ms {
                s.state = FaceState::Idle;
                s.detail.clear();
                changed = true;
            }
        }
        if self.notice.as_ref().is_some_and(|n| now_ms > n.until) {
            self.notice = None;
            changed = true;
        }
        let asleep = self.is_asleep(now_ms);
        if asleep != self.asleep {
            self.asleep = asleep;
            changed = true;
        }
        changed
    }

    fn is_asleep(&self, now_ms: u64) -> bool {
        self.sessions
            .values()
            .all(|s| s.state == FaceState::Idle && now_ms >= s.updated_at + self.sleep_ms)
    }

    pub fn snapshot(&self, decisions: Vec<DecisionView>, now_ms: u64) -> IslandSnapshot {
        let primary = self
            .sessions
            .iter()
            .max_by_key(|(_, s)| (s.state, s.updated_at))
            .map(|(id, s)| SessionView {
                session_id: id.clone(),
                project: s.project.clone(),
                state: s.state,
                source: Some(s.source),
                title: if s.state == FaceState::Thinking && !s.prompt_title.is_empty() {
                    s.prompt_title.clone()
                } else {
                    default_title(s.state).to_string()
                },
                detail: s.detail.clone(),
                updated_at: s.updated_at,
            });
        let notice = self.notice.as_ref().filter(|n| now_ms <= n.until).map(|n| SessionView {
            session_id: String::new(),
            project: String::new(),
            state: FaceState::Error,
            source: None,
            title: n.title.clone(),
            detail: n.detail.clone(),
            updated_at: now_ms,
        });
        let primary = notice.or(primary);
        let face = if !decisions.is_empty() {
            FaceState::Surprised
        } else if primary.as_ref().is_some_and(|p| p.state == FaceState::Error && p.session_id.is_empty()) {
            FaceState::Error
        } else if self.is_asleep(now_ms) {
            FaceState::Sleeping
        } else {
            primary.as_ref().map_or(FaceState::Sleeping, |p| p.state)
        };
        IslandSnapshot { face, primary, decisions, sessions: self.sessions.len(), alerts: vec![], overdue: false }
    }

    pub fn cwd_of(&self, session_id: &str) -> Option<String> {
        self.sessions.get(session_id).map(|s| s.cwd.clone())
    }

    pub fn record_pid(&mut self, session_id: &str, pid: u32) {
        if let Some(s) = self.sessions.get_mut(session_id) {
            s.pid = Some(pid);
        }
    }

    pub fn pid_of(&self, session_id: &str) -> Option<u32> {
        self.sessions.get(session_id).and_then(|s| s.pid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{FaceState, Source};

    fn sref(id: &str) -> SessionRef {
        SessionRef {
            session_id: id.into(),
            project: format!("p-{id}"),
            cwd: format!("C:\\w\\p-{id}"),
        }
    }

    fn store() -> SessionStore {
        SessionStore::new(5_000, 1_800_000)
    }

    fn ask(tool: &str, summary: &str) -> HookEvent {
        HookEvent::PermissionRequest { tool_name: tool.into(), summary: summary.into() }
    }

    #[test]
    fn notice_shows_error_for_ten_seconds() {
        let mut st = store();
        st.notice("Tarefas", "arquivo inválido", 1_000);
        let snap = st.snapshot(vec![], 10_000);
        assert_eq!(snap.face, FaceState::Error);
        let p = snap.primary.unwrap();
        assert_eq!(p.title, "Tarefas");
        assert_eq!(p.detail, "arquivo inválido");
        assert_eq!(p.source, None);
        assert!(!st.tick(10_000));
        assert!(st.tick(11_001));
        assert_ne!(st.snapshot(vec![], 11_001).face, FaceState::Error);
    }

    #[test]
    fn notice_does_not_hide_decisions() {
        let mut st = store();
        st.notice("Tarefas", "x", 1_000);
        let d = DecisionView { id: "d".into(), session_id: "a".into(), project: "p".into(), tool_name: "Bash".into(), summary: "ls".into(), created_at: 1 };
        let snap = st.snapshot(vec![d], 2_000);
        assert_eq!(snap.face, FaceState::Surprised);
        assert_eq!(snap.decisions.len(), 1);
    }

    #[test]
    fn event_without_session_start_creates_session() {
        let mut st = store();
        st.apply(&sref("a"), &HookEvent::UserPromptSubmit { title: "Fix".into() }, 1_000);
        let snap = st.snapshot(vec![], 1_000);
        assert_eq!(snap.sessions, 1);
        assert_eq!(snap.face, FaceState::Thinking);
        let p = snap.primary.unwrap();
        assert_eq!(p.project, "p-a");
        assert_eq!(p.title, "Fix");
        assert_eq!(p.source, Some(Source::Claude));
        assert_eq!(st.cwd_of("a").as_deref(), Some("C:\\w\\p-a"));
    }

    #[test]
    fn remembers_the_process_that_sent_the_hooks() {
        let mut st = store();
        st.apply(&sref("a"), &HookEvent::SessionStart, 1_000);
        assert_eq!(st.pid_of("a"), None);
        st.record_pid("a", 4242);
        assert_eq!(st.pid_of("a"), Some(4242));
        st.record_pid("missing", 1);
        assert_eq!(st.pid_of("missing"), None);
    }

    #[test]
    fn stop_shows_happy_then_idle_after_happy_ms() {
        let mut st = store();
        st.apply(&sref("a"), &HookEvent::Stop { summary: "Done".into() }, 1_000);
        let p = st.snapshot(vec![], 1_000).primary.unwrap();
        assert_eq!(p.state, FaceState::Happy);
        assert_eq!(p.title, "Pronto!");
        assert_eq!(p.detail, "Done");
        assert!(!st.tick(5_999));
        assert_eq!(st.snapshot(vec![], 5_999).face, FaceState::Happy);
        assert!(st.tick(6_000));
        assert_eq!(st.snapshot(vec![], 6_000).face, FaceState::Idle);
    }

    #[test]
    fn surprised_beats_error_beats_thinking() {
        let mut st = store();
        st.apply(&sref("a"), &HookEvent::UserPromptSubmit { title: "t".into() }, 1);
        st.apply(&sref("b"), &HookEvent::StopFailure { error: "boom".into() }, 2);
        st.apply(&sref("c"), &ask("Bash", "ls"), 3);
        st.apply(&sref("a"), &HookEvent::PostToolUse, 4);
        let snap = st.snapshot(vec![], 4);
        assert_eq!(snap.face, FaceState::Surprised);
        assert_eq!(snap.primary.unwrap().session_id, "c");
        assert_eq!(snap.sessions, 3);
    }

    #[test]
    fn error_shows_error_message() {
        let mut st = store();
        let e = HookEvent::PostToolUseFailure { tool_name: "Bash".into(), error: "exit 1".into() };
        st.apply(&sref("a"), &e, 1);
        let p = st.snapshot(vec![], 1).primary.unwrap();
        assert_eq!(p.state, FaceState::Error);
        assert_eq!(p.title, "Deu ruim");
        assert_eq!(p.detail, "Bash: exit 1");
    }

    #[test]
    fn ties_pick_most_recent() {
        let mut st = store();
        st.apply(&sref("a"), &HookEvent::UserPromptSubmit { title: "t".into() }, 1);
        st.apply(&sref("b"), &HookEvent::UserPromptSubmit { title: "u".into() }, 2);
        assert_eq!(st.snapshot(vec![], 2).primary.unwrap().session_id, "b");
    }

    #[test]
    fn permission_prompt_notification_does_not_override_pending_request_detail() {
        let mut st = store();
        st.apply(&sref("a"), &ask("Bash", "npm i"), 1);
        let n = HookEvent::Notification {
            kind: "permission_prompt".into(),
            message: "Claude needs permission".into(),
        };
        st.apply(&sref("a"), &n, 2);
        let p = st.snapshot(vec![], 2).primary.unwrap();
        assert_eq!(p.state, FaceState::Surprised);
        assert_eq!(p.title, "Preciso de você");
        assert_eq!(p.detail, "Bash: npm i");
    }

    #[test]
    fn idle_notification_becomes_surprised_with_message() {
        let mut st = store();
        let n = HookEvent::Notification { kind: "idle_prompt".into(), message: "Waiting".into() };
        st.apply(&sref("a"), &n, 1);
        let p = st.snapshot(vec![], 1).primary.unwrap();
        assert_eq!(p.state, FaceState::Surprised);
        assert_eq!(p.detail, "Waiting");
        assert_eq!(p.title, "Preciso de você");
    }

    #[test]
    fn idle_sessions_fall_asleep_after_sleep_ms() {
        let mut st = store();
        st.apply(&sref("a"), &HookEvent::SessionStart, 0);
        assert_eq!(st.snapshot(vec![], 1_799_999).face, FaceState::Idle);
        assert_eq!(st.snapshot(vec![], 1_800_000).face, FaceState::Sleeping);
    }

    #[test]
    fn no_sessions_is_sleeping() {
        assert_eq!(store().snapshot(vec![], 0).face, FaceState::Sleeping);
    }

    #[test]
    fn session_end_removes_session() {
        let mut st = store();
        st.apply(&sref("a"), &HookEvent::SessionStart, 0);
        st.apply(&sref("a"), &HookEvent::SessionEnd, 1);
        let snap = st.snapshot(vec![], 1);
        assert_eq!(snap.sessions, 0);
        assert!(snap.primary.is_none());
        assert!(st.cwd_of("a").is_none());
    }

    #[test]
    fn pending_decisions_force_surprised_face() {
        let mut st = store();
        st.apply(&sref("a"), &HookEvent::SessionStart, 0);
        let d = DecisionView {
            id: "d".into(),
            session_id: "a".into(),
            project: "p-a".into(),
            tool_name: "Bash".into(),
            summary: "ls".into(),
            created_at: 0,
        };
        let snap = st.snapshot(vec![d], 1);
        assert_eq!(snap.face, FaceState::Surprised);
        assert_eq!(snap.decisions.len(), 1);
    }
}
