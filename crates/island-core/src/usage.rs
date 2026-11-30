use serde::Serialize;
use serde_json::Value;
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UsageBar {
    pub percent: f64,
    pub resets_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum UsageView {
    Ok { session: UsageBar, weekly: UsageBar },
    Unavailable { reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageError {
    NoLogin,
    Expired,
    Network,
    Unexpected,
}

impl UsageError {
    pub fn reason(&self) -> &'static str {
        match self {
            UsageError::NoLogin => "faça login no Claude Code",
            UsageError::Expired => "abra o Claude Code para renovar o login",
            UsageError::Network => "sem conexão com a Anthropic",
            UsageError::Unexpected => "resposta inesperada",
        }
    }
}

impl From<UsageError> for UsageView {
    fn from(e: UsageError) -> Self {
        UsageView::Unavailable { reason: e.reason().to_string() }
    }
}

pub fn read_token(credentials_json: Option<&str>, now_ms: i64) -> Result<String, UsageError> {
    let value: Value = credentials_json
        .and_then(|text| serde_json::from_str(text).ok())
        .ok_or(UsageError::NoLogin)?;
    let oauth = &value["claudeAiOauth"];
    let token = oauth["accessToken"].as_str().filter(|t| !t.is_empty()).ok_or(UsageError::NoLogin)?;
    if oauth["expiresAt"].as_i64().is_some_and(|exp| exp <= now_ms) {
        return Err(UsageError::Expired);
    }
    Ok(token.to_string())
}

fn bar(window: &Value) -> Option<UsageBar> {
    match window {
        Value::Null => Some(UsageBar { percent: 0.0, resets_at: None }),
        Value::Object(_) => Some(UsageBar {
            percent: window["utilization"].as_f64().unwrap_or(0.0),
            resets_at: window["resets_at"].as_str().map(str::to_string),
        }),
        _ => None,
    }
}

pub fn parse_usage(body: &str) -> Result<UsageView, UsageError> {
    let value: Value = serde_json::from_str(body).map_err(|_| UsageError::Unexpected)?;
    let obj = value.as_object().ok_or(UsageError::Unexpected)?;
    if !obj.contains_key("five_hour") && !obj.contains_key("seven_day") {
        return Err(UsageError::Unexpected);
    }
    let session = bar(&value["five_hour"]).ok_or(UsageError::Unexpected)?;
    let weekly = bar(&value["seven_day"]).ok_or(UsageError::Unexpected)?;
    Ok(UsageView::Ok { session, weekly })
}

#[derive(Debug, Default)]
pub struct UsageCache {
    entry: Option<(Instant, UsageView)>,
}

impl UsageCache {
    pub fn get(&self, now: Instant) -> Option<UsageView> {
        self.entry
            .as_ref()
            .filter(|(at, _)| now.saturating_duration_since(*at) < CACHE_TTL)
            .map(|(_, view)| view.clone())
    }

    pub fn put(&mut self, now: Instant, view: UsageView) {
        if matches!(view, UsageView::Ok { .. }) {
            self.entry = Some((now, view));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_access_token() {
        let json = r#"{"claudeAiOauth":{"accessToken":"abc","expiresAt":2000}}"#;
        assert_eq!(read_token(Some(json), 1000), Ok("abc".to_string()));
    }

    #[test]
    fn missing_file_is_no_login() {
        assert_eq!(read_token(None, 1000), Err(UsageError::NoLogin));
        assert_eq!(read_token(Some("{}"), 1000), Err(UsageError::NoLogin));
    }

    #[test]
    fn expired_token() {
        let json = r#"{"claudeAiOauth":{"accessToken":"abc","expiresAt":1000}}"#;
        assert_eq!(read_token(Some(json), 2000), Err(UsageError::Expired));
    }

    #[test]
    fn parses_both_windows() {
        let body = r#"{"five_hour":{"utilization":36.0,"resets_at":"2026-11-30T16:10:00+00:00"},"seven_day":{"utilization":6.0,"resets_at":"2026-12-05T08:00:00+00:00"}}"#;
        assert_eq!(
            parse_usage(body),
            Ok(UsageView::Ok {
                session: UsageBar { percent: 36.0, resets_at: Some("2026-11-30T16:10:00+00:00".into()) },
                weekly: UsageBar { percent: 6.0, resets_at: Some("2026-12-05T08:00:00+00:00".into()) },
            })
        );
    }

    #[test]
    fn null_window_is_zero() {
        let body = r#"{"five_hour":null,"seven_day":{"utilization":6.0,"resets_at":null}}"#;
        assert_eq!(
            parse_usage(body),
            Ok(UsageView::Ok {
                session: UsageBar { percent: 0.0, resets_at: None },
                weekly: UsageBar { percent: 6.0, resets_at: None },
            })
        );
    }

    #[test]
    fn garbage_is_unexpected() {
        assert_eq!(parse_usage("oops"), Err(UsageError::Unexpected));
        assert_eq!(parse_usage(r#"{"x":1}"#), Err(UsageError::Unexpected));
    }

    fn sample() -> UsageView {
        UsageView::Ok {
            session: UsageBar { percent: 1.0, resets_at: None },
            weekly: UsageBar { percent: 2.0, resets_at: None },
        }
    }

    #[test]
    fn cache_keeps_ok_for_two_minutes() {
        let mut cache = UsageCache::default();
        let t0 = Instant::now();
        cache.put(t0, sample());
        assert_eq!(cache.get(t0 + Duration::from_secs(119)), Some(sample()));
        assert_eq!(cache.get(t0 + Duration::from_secs(121)), None);
    }

    #[test]
    fn cache_ignores_unavailable() {
        let mut cache = UsageCache::default();
        let t0 = Instant::now();
        cache.put(t0, UsageError::Network.into());
        assert_eq!(cache.get(t0), None);
    }

    #[test]
    fn serializes_with_status_tag() {
        let ok = serde_json::to_value(sample()).unwrap();
        assert_eq!(ok["status"], "ok");
        assert_eq!(ok["session"]["percent"], 1.0);
        let off = serde_json::to_value(UsageView::from(UsageError::NoLogin)).unwrap();
        assert_eq!(off["status"], "unavailable");
        assert_eq!(off["reason"], "faça login no Claude Code");
    }
}
