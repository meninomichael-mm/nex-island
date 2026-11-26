use tokio::sync::oneshot;

use crate::hooks::SessionRef;
use crate::state::DecisionView;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny,
}

struct Entry {
    view: DecisionView,
    tx: oneshot::Sender<Verdict>,
}

#[derive(Default)]
pub struct DecisionQueue {
    entries: Vec<Entry>,
}

impl DecisionQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(
        &mut self,
        s: &SessionRef,
        tool_name: &str,
        summary: &str,
        now_ms: u64,
    ) -> (String, oneshot::Receiver<Verdict>) {
        let (tx, rx) = oneshot::channel();
        let id = uuid::Uuid::new_v4().to_string();
        let view = DecisionView {
            id: id.clone(),
            session_id: s.session_id.clone(),
            project: s.project.clone(),
            tool_name: tool_name.to_string(),
            summary: summary.to_string(),
            created_at: now_ms,
        };
        self.entries.push(Entry { view, tx });
        (id, rx)
    }

    fn take(&mut self, id: &str) -> Option<Entry> {
        let pos = self.entries.iter().position(|e| e.view.id == id)?;
        Some(self.entries.remove(pos))
    }

    pub fn resolve(&mut self, id: &str, v: Verdict) -> bool {
        self.take(id).is_some_and(|e| e.tx.send(v).is_ok())
    }

    pub fn remove(&mut self, id: &str) -> bool {
        self.take(id).is_some()
    }

    pub fn discard_session(&mut self, session_id: &str) -> usize {
        let before = self.entries.len();
        self.entries.retain(|e| e.view.session_id != session_id);
        before - self.entries.len()
    }

    pub fn views(&self) -> Vec<DecisionView> {
        self.entries.iter().map(|e| e.view.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sref(id: &str) -> SessionRef {
        SessionRef { session_id: id.into(), project: format!("p-{id}"), cwd: format!("/w/p-{id}") }
    }

    #[test]
    fn resolve_delivers_verdict_and_removes() {
        let mut q = DecisionQueue::new();
        let (id, mut rx) = q.push(&sref("a"), "Bash", "ls", 1);
        assert_eq!(q.views().len(), 1);
        assert!(q.resolve(&id, Verdict::Allow));
        assert_eq!(rx.try_recv().unwrap(), Verdict::Allow);
        assert!(q.views().is_empty());
    }

    #[test]
    fn resolve_unknown_id_returns_false() {
        let mut q = DecisionQueue::new();
        assert!(!q.resolve("nope", Verdict::Deny));
    }

    #[test]
    fn resolve_twice_returns_false_second_time() {
        let mut q = DecisionQueue::new();
        let (id, _rx) = q.push(&sref("a"), "Bash", "ls", 1);
        assert!(q.resolve(&id, Verdict::Deny));
        assert!(!q.resolve(&id, Verdict::Allow));
    }

    #[test]
    fn resolve_after_receiver_dropped_returns_false() {
        let mut q = DecisionQueue::new();
        let (id, rx) = q.push(&sref("a"), "Bash", "ls", 1);
        drop(rx);
        assert!(!q.resolve(&id, Verdict::Allow));
        assert!(q.views().is_empty());
    }

    #[test]
    fn views_are_oldest_first_with_fields() {
        let mut q = DecisionQueue::new();
        let (first, _r1) = q.push(&sref("b"), "Write", "/a.ts", 5);
        let (second, _r2) = q.push(&sref("a"), "Bash", "ls", 9);
        let v = q.views();
        assert_eq!(v[0].id, first);
        assert_eq!(v[1].id, second);
        assert_eq!(v[0].project, "p-b");
        assert_eq!(v[0].tool_name, "Write");
        assert_eq!(v[0].summary, "/a.ts");
        assert_eq!(v[0].created_at, 5);
        assert_ne!(first, second);
    }

    #[test]
    fn remove_drops_entry() {
        let mut q = DecisionQueue::new();
        let (id, _rx) = q.push(&sref("a"), "Bash", "ls", 1);
        assert!(q.remove(&id));
        assert!(!q.remove(&id));
        assert!(q.views().is_empty());
    }

    #[test]
    fn discard_session_drops_only_that_session() {
        let mut q = DecisionQueue::new();
        let (_, mut ra) = q.push(&sref("a"), "Bash", "ls", 1);
        let (_, mut rb) = q.push(&sref("b"), "Bash", "pwd", 2);
        let (_, mut ra2) = q.push(&sref("a"), "Bash", "dir", 3);
        assert_eq!(q.discard_session("a"), 2);
        assert!(matches!(ra.try_recv(), Err(oneshot::error::TryRecvError::Closed)));
        assert!(matches!(ra2.try_recv(), Err(oneshot::error::TryRecvError::Closed)));
        assert!(matches!(rb.try_recv(), Err(oneshot::error::TryRecvError::Empty)));
        assert_eq!(q.views().len(), 1);
    }
}
