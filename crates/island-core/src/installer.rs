use std::path::Path;

use anyhow::Context;
use serde_json::{Value, json};

pub const EVENTS: [&str; 10] = [
    "SessionStart",
    "SessionEnd",
    "UserPromptSubmit",
    "Stop",
    "StopFailure",
    "PostToolUse",
    "PostToolUseFailure",
    "PermissionRequest",
    "PermissionDenied",
    "Notification",
];

const WITH_MATCHER: [&str; 3] = ["PermissionRequest", "PostToolUse", "PostToolUseFailure"];
const HOOK_TIMEOUT_SECONDS: u64 = 600;

fn prefix(port: u16) -> String {
    format!("http://127.0.0.1:{port}/hooks/")
}

fn load(path: &Path) -> anyhow::Result<Option<Value>> {
    match std::fs::read_to_string(path) {
        Ok(text) if text.trim().is_empty() => Ok(Some(json!({}))),
        Ok(text) => {
            let v: Value = serde_json::from_str(&text)
                .with_context(|| format!("{} não é um JSON válido", path.display()))?;
            anyhow::ensure!(v.is_object(), "{} não é um objeto JSON", path.display());
            Ok(Some(v))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn save(path: &Path, v: &Value) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if path.exists() {
        let mut backup = path.as_os_str().to_owned();
        backup.push(".claude-island.bak");
        let backup = std::path::PathBuf::from(backup);
        if !backup.exists() {
            std::fs::copy(path, &backup)?;
        }
    }
    std::fs::write(path, serde_json::to_string_pretty(v)? + "\n")?;
    Ok(())
}

fn is_ours(hook: &Value, port: u16) -> bool {
    hook.get("url").and_then(Value::as_str).is_some_and(|u| u.starts_with(&prefix(port)))
}

fn strip_ours(root: &mut Value, port: u16) {
    let Some(hooks) = root.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    for groups in hooks.values_mut() {
        let Some(list) = groups.as_array_mut() else { continue };
        list.retain_mut(|group| {
            let Some(inner) = group.get_mut("hooks").and_then(Value::as_array_mut) else { return true };
            let before = inner.len();
            inner.retain(|h| !is_ours(h, port));
            !(inner.is_empty() && before > 0)
        });
    }
    hooks.retain(|_, groups| groups.as_array().is_none_or(|a| !a.is_empty()));
    if hooks.is_empty() {
        root.as_object_mut().map(|o| o.remove("hooks"));
    }
}

fn our_group(event: &str, port: u16, token: &str) -> Value {
    let hook = json!({
        "type": "http",
        "url": format!("{}{event}", prefix(port)),
        "headers": { "Authorization": format!("Bearer {token}") },
        "timeout": HOOK_TIMEOUT_SECONDS,
    });
    if WITH_MATCHER.contains(&event) {
        json!({ "matcher": "*", "hooks": [hook] })
    } else {
        json!({ "hooks": [hook] })
    }
}

pub fn install(settings_path: &Path, port: u16, token: &str) -> anyhow::Result<()> {
    let mut root = load(settings_path)?.unwrap_or_else(|| json!({}));
    strip_ours(&mut root, port);
    let obj = root.as_object_mut().expect("checked in load");
    let hooks = obj.entry("hooks").or_insert_with(|| json!({}));
    anyhow::ensure!(hooks.is_object(), "\"hooks\" em {} não é um objeto", settings_path.display());
    for event in EVENTS {
        let list = hooks.as_object_mut().unwrap().entry(event).or_insert_with(|| json!([]));
        anyhow::ensure!(list.is_array(), "\"hooks.{event}\" não é uma lista");
        list.as_array_mut().unwrap().push(our_group(event, port, token));
    }
    save(settings_path, &root)
}

pub fn uninstall(settings_path: &Path, port: u16) -> anyhow::Result<()> {
    let Some(mut root) = load(settings_path)? else { return Ok(()) };
    let before = root.clone();
    strip_ours(&mut root, port);
    if root != before {
        save(settings_path, &root)?;
    }
    Ok(())
}

pub fn is_installed(settings_path: &Path, port: u16) -> anyhow::Result<bool> {
    let Some(root) = load(settings_path)? else { return Ok(false) };
    let found = root
        .get("hooks")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|h| h.values())
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(|g| g.get("hooks").and_then(Value::as_array))
        .flatten()
        .any(|h| is_ours(h, port));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn read(p: &Path) -> Value {
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    fn ours_count(v: &Value, event: &str) -> usize {
        v["hooks"][event]
            .as_array()
            .map(|groups| {
                groups
                    .iter()
                    .flat_map(|g| g["hooks"].as_array().cloned().unwrap_or_default())
                    .filter(|h| h["url"].as_str().is_some_and(|u| u.starts_with("http://127.0.0.1:47823/hooks/")))
                    .count()
            })
            .unwrap_or(0)
    }

    #[test]
    fn install_creates_file_when_missing() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join(".claude").join("settings.json");
        install(&p, 47823, "tok").unwrap();
        let v = read(&p);
        for e in EVENTS {
            assert_eq!(ours_count(&v, e), 1, "{e}");
        }
        let hook = &v["hooks"]["PermissionRequest"][0];
        assert_eq!(hook["matcher"], "*");
        assert_eq!(hook["hooks"][0]["type"], "http");
        assert_eq!(hook["hooks"][0]["url"], "http://127.0.0.1:47823/hooks/PermissionRequest");
        assert_eq!(hook["hooks"][0]["headers"]["Authorization"], "Bearer tok");
        assert_eq!(hook["hooks"][0]["timeout"], 600);
        assert!(v["hooks"]["Stop"][0].get("matcher").is_none());
        assert!(is_installed(&p, 47823).unwrap());
    }

    #[test]
    fn install_preserves_other_keys_and_foreign_hooks() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        let original = json!({
            "model": "opus",
            "hooks": { "Stop": [ { "hooks": [ { "type": "command", "command": "echo done" } ] } ] }
        });
        std::fs::write(&p, serde_json::to_string_pretty(&original).unwrap()).unwrap();
        install(&p, 47823, "tok").unwrap();
        let v = read(&p);
        assert_eq!(v["model"], "opus");
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["command"], "echo done");
        assert_eq!(ours_count(&v, "Stop"), 1);
        assert!(dir.path().join("settings.json.claude-island.bak").exists());
        let backup: Value = read(&dir.path().join("settings.json.claude-island.bak"));
        assert_eq!(backup, original);
    }

    #[test]
    fn install_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        install(&p, 47823, "tok").unwrap();
        install(&p, 47823, "tok").unwrap();
        let v = read(&p);
        for e in EVENTS {
            assert_eq!(ours_count(&v, e), 1, "{e}");
        }
    }

    #[test]
    fn install_refreshes_token() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        install(&p, 47823, "old").unwrap();
        install(&p, 47823, "new").unwrap();
        let v = read(&p);
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["headers"]["Authorization"], "Bearer new");
    }

    #[test]
    fn uninstall_removes_only_ours_and_empty_event_arrays() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        let original = json!({
            "hooks": { "Stop": [ { "hooks": [ { "type": "command", "command": "echo done" } ] } ] }
        });
        std::fs::write(&p, original.to_string()).unwrap();
        install(&p, 47823, "tok").unwrap();
        uninstall(&p, 47823).unwrap();
        let v = read(&p);
        assert_eq!(v, original);
        assert!(!is_installed(&p, 47823).unwrap());
    }

    #[test]
    fn uninstall_drops_empty_hooks_object() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        std::fs::write(&p, r#"{"model":"opus"}"#).unwrap();
        install(&p, 47823, "tok").unwrap();
        uninstall(&p, 47823).unwrap();
        assert_eq!(read(&p), json!({ "model": "opus" }));
    }

    #[test]
    fn invalid_json_is_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        std::fs::write(&p, "{ broken").unwrap();
        assert!(install(&p, 47823, "tok").is_err());
        assert!(uninstall(&p, 47823).is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "{ broken");
    }

    #[test]
    fn is_installed_false_when_file_missing() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!is_installed(&dir.path().join("settings.json"), 47823).unwrap());
    }
}
