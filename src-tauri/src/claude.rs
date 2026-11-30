use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use island_core::usage::{parse_usage, read_token, UsageCache, UsageError, UsageView};
use tauri::State;

use crate::AppState;

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
const OAUTH_BETA: &str = "oauth-2025-04-20";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Default)]
pub struct UsageState(pub Mutex<UsageCache>);

fn home() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

pub fn session_dir(configured: Option<&str>, home: &Path) -> PathBuf {
    if let Some(dir) = configured.map(str::trim).filter(|d| !d.is_empty()).map(PathBuf::from) {
        if dir.is_dir() {
            return dir;
        }
    }
    let github = home.join("Documents").join("GitHub");
    if github.is_dir() { github } else { home.to_path_buf() }
}

pub fn launch_commands(dir: &Path) -> [(String, Vec<String>); 2] {
    let dir = dir.to_string_lossy().to_string();
    let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    [
        ("wt.exe".into(), args(&["-w", "0", "nt", "-d", &dir, "claude"])),
        ("cmd".into(), args(&["/c", "start", "", "/D", &dir, "cmd", "/k", "claude"])),
    ]
}

#[cfg(windows)]
fn spawn(program: &str, args: &[String]) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut cmd = std::process::Command::new(program);
    cmd.args(args);
    if program == "cmd" {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().is_ok()
}

#[cfg(not(windows))]
fn spawn(program: &str, args: &[String]) -> bool {
    std::process::Command::new(program).args(args).spawn().is_ok()
}

#[tauri::command]
pub fn new_claude_session(state: State<AppState>) -> bool {
    let configured = state.ui.lock().unwrap().session_dir.clone();
    let dir = session_dir(configured.as_deref(), &home());
    launch_commands(&dir).iter().any(|(program, args)| spawn(program, args))
}

async fn fetch_usage() -> Result<UsageView, UsageError> {
    let credentials = std::fs::read_to_string(home().join(".claude").join(".credentials.json")).ok();
    let token = read_token(credentials.as_deref(), crate::now_ms() as i64)?;
    let client = reqwest::Client::builder().timeout(REQUEST_TIMEOUT).build().map_err(|_| UsageError::Network)?;
    let response = client
        .get(USAGE_URL)
        .bearer_auth(token)
        .header("anthropic-beta", OAUTH_BETA)
        .send()
        .await
        .map_err(|_| UsageError::Network)?;
    match response.status().as_u16() {
        401 => return Err(UsageError::Expired),
        s if !(200..300).contains(&s) => return Err(UsageError::Network),
        _ => {}
    }
    let body = response.text().await.map_err(|_| UsageError::Network)?;
    parse_usage(&body)
}

#[tauri::command]
pub async fn get_usage(state: State<'_, UsageState>) -> Result<UsageView, ()> {
    if let Some(view) = state.0.lock().unwrap().get(Instant::now()) {
        return Ok(view);
    }
    let view = fetch_usage().await.unwrap_or_else(UsageView::from);
    state.0.lock().unwrap().put(Instant::now(), view.clone());
    Ok(view)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("claude-island-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn session_dir_prefers_configured() {
        let home = scratch("pref");
        let custom = home.join("work");
        std::fs::create_dir_all(&custom).unwrap();
        assert_eq!(session_dir(Some(custom.to_str().unwrap()), &home), custom);
    }

    #[test]
    fn session_dir_falls_back_to_github_then_home() {
        let home = scratch("fallback");
        let missing = home.join("nope");
        assert_eq!(session_dir(Some(missing.to_str().unwrap()), &home), home);
        let github = home.join("Documents").join("GitHub");
        std::fs::create_dir_all(&github).unwrap();
        assert_eq!(session_dir(Some(missing.to_str().unwrap()), &home), github);
        assert_eq!(session_dir(None, &home), github);
        assert_eq!(session_dir(Some(""), &home), github);
    }

    #[test]
    fn launch_uses_windows_terminal_first() {
        let dir = Path::new(r"C:\code");
        let [wt, cmd] = launch_commands(dir);
        assert_eq!(wt.0, "wt.exe");
        assert_eq!(wt.1, ["-w", "0", "nt", "-d", r"C:\code", "claude"]);
        assert_eq!(cmd.0, "cmd");
        assert_eq!(cmd.1, ["/c", "start", "", "/D", r"C:\code", "cmd", "/k", "claude"]);
    }
}
