use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRef {
    pub session_id: String,
    pub project: String,
    pub cwd: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookEvent {
    SessionStart,
    SessionEnd,
    UserPromptSubmit { title: String },
    Stop { summary: String },
    StopFailure { error: String },
    PostToolUse,
    PostToolUseFailure { tool_name: String, error: String },
    PermissionRequest { tool_name: String, summary: String },
    PermissionDenied,
    Notification { kind: String, message: String },
}

const TITLE_MAX: usize = 80;
const SUMMARY_MAX: usize = 120;
const TOOL_SUMMARY_MAX: usize = 2_000;

pub fn parse(body: &[u8]) -> Option<(SessionRef, HookEvent)> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let session_id = non_empty(str_of(&v, "session_id"))?;
    let cwd = str_of(&v, "cwd").to_string();
    let event = match str_of(&v, "hook_event_name") {
        "SessionStart" => HookEvent::SessionStart,
        "SessionEnd" => HookEvent::SessionEnd,
        "UserPromptSubmit" => {
            let source = non_empty(str_of(&v, "session_title")).unwrap_or(str_of(&v, "prompt"));
            HookEvent::UserPromptSubmit { title: first_line(source, TITLE_MAX) }
        }
        "Stop" => HookEvent::Stop {
            summary: first_line(str_of(&v, "last_assistant_message"), SUMMARY_MAX),
        },
        "StopFailure" => HookEvent::StopFailure { error: first_line(str_of(&v, "error"), SUMMARY_MAX) },
        "PostToolUse" => HookEvent::PostToolUse,
        "PostToolUseFailure" => HookEvent::PostToolUseFailure {
            tool_name: str_of(&v, "tool_name").to_string(),
            error: first_line(str_of(&v, "error"), SUMMARY_MAX),
        },
        "PermissionRequest" => {
            let tool_name = str_of(&v, "tool_name").to_string();
            let summary = tool_summary(&tool_name, v.get("tool_input"));
            HookEvent::PermissionRequest { tool_name, summary }
        }
        "PermissionDenied" => HookEvent::PermissionDenied,
        "Notification" => HookEvent::Notification {
            kind: str_of(&v, "notification_type").to_string(),
            message: first_line(str_of(&v, "message"), SUMMARY_MAX),
        },
        _ => return None,
    };
    let session = SessionRef { session_id: session_id.to_string(), project: project_of(&cwd), cwd };
    Some((session, event))
}

fn str_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn non_empty(s: &str) -> Option<&str> {
    if s.trim().is_empty() { None } else { Some(s) }
}

pub fn project_of(cwd: &str) -> String {
    cwd.split(['\\', '/']).filter(|p| !p.is_empty()).next_back().unwrap_or("").to_string()
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max).collect();
    out.push('…');
    out
}

fn first_line(s: &str, max: usize) -> String {
    let line = s.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    truncate(line, max)
}

fn main_field(tool_name: &str) -> Option<&'static str> {
    match tool_name {
        "Bash" | "PowerShell" => Some("command"),
        "Edit" | "Write" | "Read" | "NotebookEdit" => Some("file_path"),
        "WebFetch" => Some("url"),
        "WebSearch" => Some("query"),
        "Grep" | "Glob" => Some("pattern"),
        "Agent" | "Task" => Some("description"),
        "Skill" => Some("skill"),
        "ExitPlanMode" => Some("plan"),
        _ => None,
    }
}

fn questions_text(input: &Value) -> Option<String> {
    let questions = input.get("questions")?.as_array()?;
    let blocks: Vec<String> = questions
        .iter()
        .map(|q| {
            let mut lines = vec![str_of(q, "question").to_string()];
            for o in q.get("options").and_then(Value::as_array).into_iter().flatten() {
                let label = str_of(o, "label");
                lines.push(match non_empty(str_of(o, "description")) {
                    Some(d) => format!("• {label}: {d}"),
                    None => format!("• {label}"),
                });
            }
            lines.join("\n")
        })
        .collect();
    Some(blocks.join("\n\n"))
}

fn key_values(input: &Value) -> String {
    match input.as_object() {
        Some(map) => map
            .iter()
            .filter(|(_, v)| !v.is_null())
            .map(|(k, v)| match v {
                Value::String(s) => format!("{k}: {s}"),
                other => format!("{k}: {}", serde_json::to_string(other).unwrap_or_default()),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        None => serde_json::to_string(input).unwrap_or_default(),
    }
}

fn tool_summary(tool_name: &str, input: Option<&Value>) -> String {
    let Some(input) = input else { return String::new() };
    let main = main_field(tool_name).and_then(|f| input.get(f)).and_then(Value::as_str);
    let text = if tool_name == "AskUserQuestion" {
        questions_text(input).unwrap_or_else(|| key_values(input))
    } else {
        match (main, tool_name) {
            (Some(pattern), "Grep") => match non_empty(str_of(input, "path")) {
                Some(path) => format!("{pattern}\nem {path}"),
                None => pattern.to_string(),
            },
            (Some(text), _) => text.to_string(),
            (None, _) => key_values(input),
        }
    };
    truncate(&text.replace("\r\n", "\n"), TOOL_SUMMARY_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn body(v: serde_json::Value) -> Vec<u8> {
        serde_json::to_vec(&v).unwrap()
    }

    #[test]
    fn parse_bash_permission_request() {
        let (s, e) = parse(&body(json!({
            "hook_event_name": "PermissionRequest",
            "session_id": "abc",
            "cwd": "C:\\Users\\x\\api-mate",
            "tool_name": "Bash",
            "tool_input": { "command": "npm install" }
        })))
        .unwrap();
        assert_eq!(s.session_id, "abc");
        assert_eq!(s.project, "api-mate");
        assert_eq!(
            e,
            HookEvent::PermissionRequest { tool_name: "Bash".into(), summary: "npm install".into() }
        );
    }

    #[test]
    fn parse_write_uses_file_path() {
        let (_, e) = parse(&body(json!({
            "hook_event_name": "PermissionRequest", "session_id": "a", "cwd": "/x/y",
            "tool_name": "Write", "tool_input": { "file_path": "/x/y/a.ts", "content": "..." }
        })))
        .unwrap();
        assert_eq!(
            e,
            HookEvent::PermissionRequest { tool_name: "Write".into(), summary: "/x/y/a.ts".into() }
        );
    }

    #[test]
    fn known_tools_show_their_main_field() {
        assert_eq!(tool_summary("WebFetch", Some(&json!({ "url": "https://a.b", "prompt": "x" }))), "https://a.b");
        assert_eq!(tool_summary("WebSearch", Some(&json!({ "query": "tauri focus" }))), "tauri focus");
        assert_eq!(tool_summary("Grep", Some(&json!({ "pattern": "fn main", "path": "src" }))), "fn main\nem src");
        assert_eq!(tool_summary("Glob", Some(&json!({ "pattern": "**/*.ts" }))), "**/*.ts");
        assert_eq!(tool_summary("Agent", Some(&json!({ "description": "Revisar", "prompt": "longo" }))), "Revisar");
        assert_eq!(tool_summary("Skill", Some(&json!({ "skill": "superpowers:brainstorming" }))), "superpowers:brainstorming");
        assert_eq!(tool_summary("ExitPlanMode", Some(&json!({ "plan": "1. a\n2. b" }))), "1. a\n2. b");
    }

    #[test]
    fn ask_user_question_shows_questions_and_options() {
        let input = json!({ "questions": [
            { "question": "Até onde o operador vê?", "header": "Operador", "options": [
                { "label": "Cego na contagem", "description": "Durante a contagem" },
                { "label": "Tudo" }
            ]},
            { "question": "Segunda?", "options": [] }
        ]});
        assert_eq!(
            tool_summary("AskUserQuestion", Some(&input)),
            "Até onde o operador vê?\n• Cego na contagem: Durante a contagem\n• Tudo\n\nSegunda?"
        );
    }

    #[test]
    fn unknown_tools_show_key_value_lines() {
        let input = json!({ "issue": "MATE-1", "fields": { "a": 1 }, "flag": true, "empty": null });
        assert_eq!(tool_summary("mcp__jira__update", Some(&input)), "issue: MATE-1\nfields: {\"a\":1}\nflag: true");
    }

    #[test]
    fn known_tool_without_its_field_falls_back_to_key_values() {
        assert_eq!(tool_summary("WebFetch", Some(&json!({ "uri": "x" }))), "uri: x");
    }

    #[test]
    fn parse_cwd_with_trailing_separator() {
        let (s, _) = parse(&body(json!({
            "hook_event_name": "SessionStart", "session_id": "a", "cwd": "C:\\a\\b\\"
        })))
        .unwrap();
        assert_eq!(s.project, "b");
    }

    #[test]
    fn parse_unknown_event_returns_none() {
        let b = body(json!({ "hook_event_name": "Nope", "session_id": "a", "cwd": "/a" }));
        assert!(parse(&b).is_none());
    }

    #[test]
    fn parse_missing_session_id_returns_none() {
        assert!(parse(&body(json!({ "hook_event_name": "Stop", "cwd": "/a" }))).is_none());
    }

    #[test]
    fn parse_malformed_body_returns_none() {
        assert!(parse(b"not json").is_none());
    }

    #[test]
    fn long_prompt_title_is_truncated() {
        let (_, e) = parse(&body(json!({
            "hook_event_name": "UserPromptSubmit", "session_id": "a", "cwd": "/a",
            "prompt": "x".repeat(200)
        })))
        .unwrap();
        let HookEvent::UserPromptSubmit { title } = e else { panic!("wrong event") };
        assert_eq!(title.chars().count(), 81);
        assert!(title.ends_with('…'));
    }

    #[test]
    fn permission_summary_keeps_long_multiline_commands() {
        let command = format!("echo start
{}", "x".repeat(400));
        let (_, e) = parse(&body(json!({
            "hook_event_name": "PermissionRequest", "session_id": "a", "cwd": "/a",
            "tool_name": "Bash", "tool_input": { "command": command }
        })))
        .unwrap();
        assert_eq!(e, HookEvent::PermissionRequest { tool_name: "Bash".into(), summary: command });
    }

    #[test]
    fn permission_summary_is_capped() {
        let (_, e) = parse(&body(json!({
            "hook_event_name": "PermissionRequest", "session_id": "a", "cwd": "/a",
            "tool_name": "Bash", "tool_input": { "command": "x".repeat(5_000) }
        })))
        .unwrap();
        let HookEvent::PermissionRequest { summary, .. } = e else { panic!("wrong event") };
        assert_eq!(summary.chars().count(), 2_001);
        assert!(summary.ends_with('…'));
    }

    #[test]
    fn session_title_wins_over_prompt() {
        let (_, e) = parse(&body(json!({
            "hook_event_name": "UserPromptSubmit", "session_id": "a", "cwd": "/a",
            "prompt": "first line\nsecond", "session_title": "Fix login"
        })))
        .unwrap();
        assert_eq!(e, HookEvent::UserPromptSubmit { title: "Fix login".into() });
    }

    #[test]
    fn stop_summary_is_first_non_empty_line() {
        let (_, e) = parse(&body(json!({
            "hook_event_name": "Stop", "session_id": "a", "cwd": "/a",
            "last_assistant_message": "\nDone.\nMore details"
        })))
        .unwrap();
        assert_eq!(e, HookEvent::Stop { summary: "Done.".into() });
    }

    #[test]
    fn notification_keeps_kind_and_message() {
        let (_, e) = parse(&body(json!({
            "hook_event_name": "Notification", "session_id": "a", "cwd": "/a",
            "notification_type": "idle_prompt", "message": "Waiting"
        })))
        .unwrap();
        assert_eq!(
            e,
            HookEvent::Notification { kind: "idle_prompt".into(), message: "Waiting".into() }
        );
    }
}
