use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use island_core::config::{AppConfig, DecisionMode};
use island_core::decisions::{DecisionQueue, Verdict};
use island_core::server::{Shared, current_snapshot, serve};
use island_core::state::{FaceState, SessionStore};
use serde_json::{Value, json};

const TOKEN: &str = "test-token";

const PEER_PID: u32 = 4242;

struct Harness {
    shared: Arc<Shared>,
    peers: Arc<std::sync::Mutex<Vec<SocketAddr>>>,
    base: String,
    changes: Arc<AtomicUsize>,
}

async fn start(mode: DecisionMode, hold_seconds: u64) -> Harness {
    let config = AppConfig {
        port: 0,
        token: TOKEN.into(),
        decision_mode: mode,
        hold_seconds,
        happy_seconds: 5,
        sleep_minutes: 30,
        ui: Default::default(),
    };
    let changes = Arc::new(AtomicUsize::new(0));
    let counter = changes.clone();
    let peers = Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = peers.clone();
    let shared = Arc::new(Shared {
        config,
        store: std::sync::Mutex::new(SessionStore::new(5_000, 1_800_000)),
        queue: std::sync::Mutex::new(DecisionQueue::new()),
        on_change: Box::new(move |_| {
            counter.fetch_add(1, Ordering::SeqCst);
        }),
        clock: Box::new(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64),
        peer_pid: Box::new(move |addr| {
            seen.lock().unwrap().push(addr);
            Some(PEER_PID)
        }),
        tasks: std::sync::Mutex::new(island_core::tasks::load(&task_dir(), 0).0),
        local_now: Box::new(|| chrono::NaiveDateTime::parse_from_str("2026-11-26 16:00", "%Y-%m-%d %H:%M").unwrap()),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(serve(shared.clone(), listener));
    Harness { shared, peers, base, changes }
}

fn task_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("island-test-{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn client() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().build().unwrap()
}

fn event(name: &str, session: &str, extra: Value) -> Value {
    let mut v = json!({ "hook_event_name": name, "session_id": session, "cwd": "C:\\w\\api-mate" });
    if let (Some(obj), Some(more)) = (v.as_object_mut(), extra.as_object()) {
        obj.extend(more.clone());
    }
    v
}

fn bash_request(session: &str) -> Value {
    event("PermissionRequest", session, json!({ "tool_name": "Bash", "tool_input": { "command": "npm i" } }))
}

async fn post(h: &Harness, name: &str, body: &Value) -> reqwest::Response {
    client()
        .post(format!("{}/hooks/{name}", h.base))
        .bearer_auth(TOKEN)
        .json(body)
        .send()
        .await
        .unwrap()
}

async fn wait_for_decisions(h: &Harness, n: usize) -> Vec<String> {
    for _ in 0..200 {
        let views = h.shared.queue.lock().unwrap().views();
        if views.len() == n {
            return views.into_iter().map(|v| v.id).collect();
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("expected {n} pending decisions");
}

#[tokio::test]
async fn missing_token_returns_401() {
    let h = start(DecisionMode::Hold, 30).await;
    let res = client()
        .post(format!("{}/hooks/Stop", h.base))
        .json(&event("Stop", "a", json!({})))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 401);
    let res = client()
        .post(format!("{}/hooks/Stop", h.base))
        .bearer_auth("wrong")
        .json(&event("Stop", "a", json!({})))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 401);
}

#[tokio::test]
async fn malformed_body_returns_200_empty() {
    let h = start(DecisionMode::Hold, 30).await;
    let res = client()
        .post(format!("{}/hooks/Stop", h.base))
        .bearer_auth(TOKEN)
        .body("not json")
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    assert_eq!(res.text().await.unwrap(), "");
}

#[tokio::test]
async fn prompt_submit_sets_thinking() {
    let h = start(DecisionMode::Hold, 30).await;
    let res = post(&h, "UserPromptSubmit", &event("UserPromptSubmit", "a", json!({ "prompt": "Fix login" }))).await;
    assert_eq!(res.status(), 200);
    let snap = current_snapshot(&h.shared);
    assert_eq!(snap.face, FaceState::Thinking);
    assert_eq!(snap.primary.unwrap().title, "Fix login");
    assert!(h.changes.load(Ordering::SeqCst) >= 1);
}

#[tokio::test]
async fn records_the_pid_of_the_calling_process() {
    let h = start(DecisionMode::Hold, 30).await;
    post(&h, "UserPromptSubmit", &event("UserPromptSubmit", "a", json!({ "prompt": "Fix" }))).await;
    assert_eq!(h.shared.store.lock().unwrap().pid_of("a"), Some(PEER_PID));
    let peers = h.peers.lock().unwrap();
    assert_eq!(peers.len(), 1);
    assert!(peers[0].ip().is_loopback());
}

#[tokio::test]
async fn looks_up_the_pid_once_per_session() {
    let h = start(DecisionMode::Hold, 30).await;
    post(&h, "UserPromptSubmit", &event("UserPromptSubmit", "a", json!({ "prompt": "Fix" }))).await;
    post(&h, "UserPromptSubmit", &event("UserPromptSubmit", "a", json!({ "prompt": "Again" }))).await;
    post(&h, "UserPromptSubmit", &event("UserPromptSubmit", "b", json!({ "prompt": "Other" }))).await;
    assert_eq!(h.peers.lock().unwrap().len(), 2);
    assert_eq!(h.shared.store.lock().unwrap().pid_of("a"), Some(PEER_PID));
    assert_eq!(h.shared.store.lock().unwrap().pid_of("b"), Some(PEER_PID));
}

#[tokio::test]
async fn allow_click_returns_allow_json() {
    let h = start(DecisionMode::Hold, 30).await;
    let pending = {
        let body = bash_request("a");
        let base = h.base.clone();
        tokio::spawn(async move {
            client().post(format!("{base}/hooks/PermissionRequest")).bearer_auth(TOKEN).json(&body).send().await
        })
    };
    let ids = wait_for_decisions(&h, 1).await;
    assert_eq!(current_snapshot(&h.shared).face, FaceState::Surprised);
    assert!(h.shared.queue.lock().unwrap().resolve(&ids[0], Verdict::Allow));
    let res = pending.await.unwrap().unwrap();
    assert_eq!(res.status(), 200);
    let body: Value = res.json().await.unwrap();
    assert_eq!(
        body,
        json!({"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}})
    );
}

#[tokio::test]
async fn deny_click_returns_deny_json_with_message() {
    let h = start(DecisionMode::Hold, 30).await;
    let pending = {
        let body = bash_request("a");
        let base = h.base.clone();
        tokio::spawn(async move {
            client().post(format!("{base}/hooks/PermissionRequest")).bearer_auth(TOKEN).json(&body).send().await
        })
    };
    let ids = wait_for_decisions(&h, 1).await;
    assert!(h.shared.queue.lock().unwrap().resolve(&ids[0], Verdict::Deny));
    let body: Value = pending.await.unwrap().unwrap().json().await.unwrap();
    assert_eq!(
        body,
        json!({"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{
            "behavior":"deny","message":"Negado pelo usuário na NEX Island."}}})
    );
}

#[tokio::test]
async fn hold_timeout_returns_empty_200() {
    let h = start(DecisionMode::Hold, 1).await;
    let res = post(&h, "PermissionRequest", &bash_request("a")).await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.text().await.unwrap(), "");
    assert!(h.shared.queue.lock().unwrap().views().is_empty());
    assert_eq!(current_snapshot(&h.shared).face, FaceState::Surprised);
}

#[tokio::test]
async fn client_disconnect_removes_decision() {
    let h = start(DecisionMode::Hold, 30).await;
    let pending = {
        let body = bash_request("a");
        let base = h.base.clone();
        tokio::spawn(async move {
            reqwest::Client::builder()
                .timeout(Duration::from_millis(500))
                .no_proxy()
                .build()
                .unwrap()
                .post(format!("{base}/hooks/PermissionRequest"))
                .bearer_auth(TOKEN)
                .json(&body)
                .send()
                .await
        })
    };
    wait_for_decisions(&h, 1).await;
    let before = h.changes.load(Ordering::SeqCst);
    assert!(pending.await.unwrap().is_err());
    wait_for_decisions(&h, 0).await;
    assert!(h.changes.load(Ordering::SeqCst) > before);
}

#[tokio::test]
async fn later_event_discards_pending_decision() {
    let h = start(DecisionMode::Hold, 30).await;
    let pending = {
        let body = bash_request("a");
        let base = h.base.clone();
        tokio::spawn(async move {
            client().post(format!("{base}/hooks/PermissionRequest")).bearer_auth(TOKEN).json(&body).send().await
        })
    };
    wait_for_decisions(&h, 1).await;
    post(&h, "PostToolUse", &event("PostToolUse", "a", json!({ "tool_name": "Bash" }))).await;
    assert!(h.shared.queue.lock().unwrap().views().is_empty());
    let res = pending.await.unwrap().unwrap();
    assert_eq!(res.status(), 200);
    assert_eq!(res.text().await.unwrap(), "");
}

#[tokio::test]
async fn notify_only_does_not_hold() {
    let h = start(DecisionMode::NotifyOnly, 30).await;
    let started = std::time::Instant::now();
    let res = post(&h, "PermissionRequest", &bash_request("a")).await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.text().await.unwrap(), "");
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(h.shared.queue.lock().unwrap().views().is_empty());
    assert_eq!(current_snapshot(&h.shared).face, FaceState::Surprised);
}

#[tokio::test]
async fn snapshot_is_surprised_while_an_alert_is_active() {
    let h = start(DecisionMode::Hold, 60).await;
    assert_ne!(current_snapshot(&h.shared).face, FaceState::Surprised);
    let input = island_core::tasks::TaskInput { id: None, title: "Deploy".into(), description: String::new(), date: "2026-11-26".into(), time: "16:30".into(), lead_minutes: 30 };
    let now = chrono::NaiveDateTime::parse_from_str("2026-11-26 15:00", "%Y-%m-%d %H:%M").unwrap();
    h.shared.tasks.lock().unwrap().save_task(input, 1, now).unwrap();
    let snap = current_snapshot(&h.shared);
    assert_eq!(snap.face, FaceState::Surprised);
    assert_eq!(snap.alerts.len(), 1);
    assert_eq!(snap.alerts[0].title, "Deploy");
    assert!(!snap.overdue);
}
