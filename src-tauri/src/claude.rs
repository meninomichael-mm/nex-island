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

pub fn session_dir(configured: Option<&str>, home: &Path) -> PathBuf {
    if let Some(dir) = configured.map(str::trim).filter(|d| !d.is_empty()).map(PathBuf::from) {
        if dir.is_dir() {
            return dir;
        }
    }
    let github = home.join("Documents").join("GitHub");
    if github.is_dir() { github } else { home.to_path_buf() }
}

#[cfg(windows)]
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

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn command_script(dir: &Path) -> String {
    format!("#!/bin/zsh -l\ncd {} && exec claude\n", shell_quote(&dir.to_string_lossy()))
}

pub fn pick_credentials(file: Option<String>, keychain: impl FnOnce() -> Option<String>) -> Option<String> {
    let present = |text: Option<String>| text.filter(|t| !t.trim().is_empty());
    present(file).or_else(|| present(keychain()))
}

#[cfg(target_os = "macos")]
fn open_in_terminal(dir: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let script = std::env::temp_dir().join("nex-island-claude.command");
    let written = std::fs::write(&script, command_script(dir))
        .and_then(|_| std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)));
    written.is_ok()
        && std::process::Command::new("open").arg("-a").arg("Terminal").arg(&script).spawn().is_ok()
}

#[cfg(target_os = "macos")]
fn keychain_credentials() -> Option<String> {
    let out = std::process::Command::new("security")
        .args(["find-generic-password", "-s", "Claude Code-credentials", "-w"])
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(not(target_os = "macos"))]
fn keychain_credentials() -> Option<String> {
    None
}

#[tauri::command]
pub fn new_claude_session(state: State<AppState>) -> bool {
    let configured = state.ui.lock().unwrap().session_dir.clone();
    let dir = session_dir(configured.as_deref(), &crate::paths::home());
    open_session_terminal(&dir)
}

#[cfg(windows)]
fn open_session_terminal(dir: &Path) -> bool {
    launch_commands(dir).iter().any(|(program, args)| spawn(program, args))
}

#[cfg(target_os = "macos")]
fn open_session_terminal(dir: &Path) -> bool {
    open_in_terminal(dir)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn open_session_terminal(_dir: &Path) -> bool {
    false
}

async fn fetch_usage() -> Result<UsageView, UsageError> {
    let file = std::fs::read_to_string(crate::paths::home().join(".claude").join(".credentials.json")).ok();
    let credentials = pick_credentials(file, keychain_credentials);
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
        let dir = std::env::temp_dir().join(format!("nex-island-{name}-{}", std::process::id()));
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
    fn quotes_spaces_and_single_quotes() {
        assert_eq!(shell_quote("/Users/a/My Projects/o'neil"), r"'/Users/a/My Projects/o'\''neil'");
    }

    #[test]
    fn script_cds_and_runs_claude() {
        let script = command_script(Path::new("/Users/g/Documents/GitHub"));
        assert!(script.starts_with("#!/bin/zsh -l\n"));
        assert!(script.contains("cd '/Users/g/Documents/GitHub' && exec claude"));
    }

    #[test]
    fn credentials_prefer_file() {
        let asked = std::cell::Cell::new(false);
        let picked = pick_credentials(Some("file".into()), || {
            asked.set(true);
            Some("keychain".into())
        });
        assert_eq!(picked.as_deref(), Some("file"));
        assert!(!asked.get());
    }

    #[test]
    fn credentials_fall_back_to_keychain() {
        assert_eq!(pick_credentials(None, || Some("keychain".into())).as_deref(), Some("keychain"));
    }

    #[test]
    fn credentials_none_when_both_missing_or_empty() {
        let picked = pick_credentials(Some(String::new()), || None);
        assert_eq!(picked, None);
        assert_eq!(read_token(picked.as_deref(), 0), Err(UsageError::NoLogin));
        assert_eq!(pick_credentials(None, || Some("  ".into())), None);
    }

    #[cfg(windows)]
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
