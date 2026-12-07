use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, State};
use axum::http::{Extensions, HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde_json::json;

use crate::config::{AppConfig, DecisionMode};
use crate::decisions::{DecisionQueue, Verdict};
use crate::hooks::{HookEvent, parse};
use crate::state::{FaceState, IslandSnapshot, SessionStore};
use crate::tasks::{TaskBook, alert_views, has_snoozed_overdue};

const DENY_MESSAGE: &str = "Negado pelo usuário na NEX Island.";

pub struct Shared {
    pub config: AppConfig,
    pub store: Mutex<SessionStore>,
    pub queue: Mutex<DecisionQueue>,
    pub on_change: Box<dyn Fn(IslandSnapshot) + Send + Sync>,
    pub clock: Box<dyn Fn() -> u64 + Send + Sync>,
    pub peer_pid: Box<dyn Fn(SocketAddr) -> Option<u32> + Send + Sync>,
    pub tasks: Mutex<TaskBook>,
    pub local_now: Box<dyn Fn() -> chrono::NaiveDateTime + Send + Sync>,
}

impl Shared {
    pub fn notify(&self) {
        (self.on_change)(current_snapshot(self));
    }
}

pub fn router(shared: Arc<Shared>) -> Router {
    Router::new().route("/hooks/{event}", post(handle)).with_state(shared)
}

pub fn current_snapshot(shared: &Shared) -> IslandSnapshot {
    let store = shared.store.lock().unwrap();
    let decisions = shared.queue.lock().unwrap().views();
    let mut snap = store.snapshot(decisions, (shared.clock)());
    let now = (shared.local_now)();
    let tasks = shared.tasks.lock().unwrap();
    snap.alerts = alert_views(tasks.tasks(), now);
    snap.overdue = has_snoozed_overdue(tasks.tasks(), now);
    if !snap.alerts.is_empty() {
        snap.face = FaceState::Surprised;
    }
    snap
}

pub async fn serve(shared: Arc<Shared>, listener: tokio::net::TcpListener) -> anyhow::Result<()> {
    axum::serve(listener, router(shared).into_make_service_with_connect_info::<SocketAddr>()).await?;
    Ok(())
}

fn authorized(shared: &Shared, headers: &HeaderMap) -> bool {
    let expected = format!("Bearer {}", shared.config.token);
    headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) == Some(expected.as_str())
}

fn ends_pending_decisions(e: &HookEvent) -> bool {
    matches!(
        e,
        HookEvent::PostToolUse
            | HookEvent::PostToolUseFailure { .. }
            | HookEvent::PermissionDenied
            | HookEvent::Stop { .. }
            | HookEvent::SessionEnd
    )
}

fn decision_body(v: Verdict) -> Response {
    let decision = match v {
        Verdict::Allow => json!({ "behavior": "allow" }),
        Verdict::Deny => json!({ "behavior": "deny", "message": DENY_MESSAGE }),
    };
    axum::Json(json!({
        "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision }
    }))
    .into_response()
}

struct PendingGuard {
    shared: Arc<Shared>,
    id: String,
}

impl Drop for PendingGuard {
    fn drop(&mut self) {
        let removed = self.shared.queue.lock().unwrap().remove(&self.id);
        if removed {
            self.shared.notify();
        }
    }
}

async fn handle(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    extensions: Extensions,
    body: Bytes,
) -> Response {
    if !authorized(&shared, &headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Some((session, event)) = parse(&body) else {
        return StatusCode::OK.into_response();
    };
    let now = (shared.clock)();
    let known = shared.store.lock().unwrap().pid_of(&session.session_id).is_some();
    let pid = if known {
        None
    } else {
        extensions.get::<ConnectInfo<SocketAddr>>().and_then(|ConnectInfo(addr)| (shared.peer_pid)(*addr))
    };
    {
        let mut store = shared.store.lock().unwrap();
        store.apply(&session, &event, now);
        if let Some(pid) = pid {
            store.record_pid(&session.session_id, pid);
        }
        if ends_pending_decisions(&event) {
            shared.queue.lock().unwrap().discard_session(&session.session_id);
        }
    }
    let HookEvent::PermissionRequest { tool_name, summary } = &event else {
        shared.notify();
        return StatusCode::OK.into_response();
    };
    if shared.config.decision_mode == DecisionMode::NotifyOnly {
        shared.notify();
        return StatusCode::OK.into_response();
    }
    let (id, rx) = shared.queue.lock().unwrap().push(&session, tool_name, summary, now);
    shared.notify();
    let _guard = PendingGuard { shared: shared.clone(), id };
    let hold = Duration::from_secs(shared.config.hold_seconds);
    match tokio::time::timeout(hold, rx).await {
        Ok(Ok(verdict)) => {
            shared.notify();
            decision_body(verdict)
        }
        _ => StatusCode::OK.into_response(),
    }
}
