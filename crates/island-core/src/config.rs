use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionMode {
    Hold,
    NotifyOnly,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub port: u16,
    pub token: String,
    pub decision_mode: DecisionMode,
    pub hold_seconds: u64,
    pub happy_seconds: u64,
    pub sleep_minutes: u64,
    pub ui: UiPrefs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Floating,
    Notch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefaultSize {
    Minimal,
    #[default]
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    #[default]
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Classic,
    Xmas,
    Pixel,
    Cat,
    Nezuko,
    Muzan,
    Douma,
    Madara,
}

impl<'de> Deserialize<'de> for Theme {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let key = String::deserialize(deserializer)?;
        Ok(match key.as_str() {
            "xmas" => Theme::Xmas,
            "pixel" => Theme::Pixel,
            "cat" => Theme::Cat,
            "nezuko" => Theme::Nezuko,
            "muzan" => Theme::Muzan,
            "douma" => Theme::Douma,
            "madara" => Theme::Madara,
            _ => Theme::Classic,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FaceThemes {
    pub idle: Theme,
    pub thinking: Theme,
    pub happy: Theme,
    pub surprised: Theme,
    pub error: Theme,
    pub sleeping: Theme,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPrefs {
    pub shape: Shape,
    pub default_size: DefaultSize,
    pub monitor: Option<String>,
    pub anchor: Anchor,
    pub left: Option<f64>,
    pub right: Option<f64>,
    pub center: Option<f64>,
    pub y: Option<f64>,
    pub themes: FaceThemes,
    pub session_dir: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            port: 47823,
            token: new_token(),
            decision_mode: DecisionMode::Hold,
            hold_seconds: 570,
            happy_seconds: 5,
            sleep_minutes: 30,
            ui: UiPrefs::default(),
        }
    }
}

fn new_token() -> String {
    let bytes: [u8; 32] = rand::random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn load_or_create(dir: &Path) -> anyhow::Result<AppConfig> {
    let path = dir.join("config.json");
    let cfg = match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => AppConfig::default(),
        Err(e) => return Err(e.into()),
    };
    save(dir, &cfg)?;
    Ok(cfg)
}

pub fn save(dir: &Path, cfg: &AppConfig) -> anyhow::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("config.json"), serde_json::to_string_pretty(cfg)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_hex(s: &str) -> bool {
        s.chars().all(|c| c.is_ascii_hexdigit())
    }

    #[test]
    fn creates_defaults_when_missing() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = load_or_create(dir.path()).unwrap();
        assert_eq!(cfg.port, 47823);
        assert_eq!(cfg.hold_seconds, 570);
        assert_eq!(cfg.happy_seconds, 5);
        assert_eq!(cfg.sleep_minutes, 30);
        assert_eq!(cfg.decision_mode, DecisionMode::Hold);
        assert_eq!(cfg.token.len(), 64);
        assert!(is_hex(&cfg.token));
        assert!(dir.path().join("config.json").exists());
    }

    #[test]
    fn keeps_existing_values() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.json"),
            r#"{"port":50000,"token":"abc","decision_mode":"notify_only","hold_seconds":10,"happy_seconds":2,"sleep_minutes":1}"#,
        )
        .unwrap();
        let first = load_or_create(dir.path()).unwrap();
        let second = load_or_create(dir.path()).unwrap();
        assert_eq!(first.port, 50000);
        assert_eq!(first.token, "abc");
        assert_eq!(first.decision_mode, DecisionMode::NotifyOnly);
        assert_eq!(first, second);
    }

    #[test]
    fn fills_missing_fields_with_defaults() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.json"), r#"{"port":50001}"#).unwrap();
        let cfg = load_or_create(dir.path()).unwrap();
        assert_eq!(cfg.port, 50001);
        assert_eq!(cfg.hold_seconds, 570);
        assert_eq!(cfg.token.len(), 64);
        let again = load_or_create(dir.path()).unwrap();
        assert_eq!(again.token, cfg.token);
    }

    #[test]
    fn ui_prefs_default_to_floating_compact_centered() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.json"), r#"{"port":50002}"#).unwrap();
        let cfg = load_or_create(dir.path()).unwrap();
        assert_eq!(cfg.ui.shape, Shape::Floating);
        assert_eq!(cfg.ui.default_size, DefaultSize::Compact);
        assert_eq!(cfg.ui.monitor, None);
        assert_eq!(cfg.ui.left, None);
        assert_eq!(cfg.ui.y, None);
    }

    #[test]
    fn ui_prefs_without_session_dir_loads() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.json"), r#"{"ui":{"shape":"notch"}}"#).unwrap();
        let cfg = load_or_create(dir.path()).unwrap();
        assert_eq!(cfg.ui.session_dir, None);
        let json: serde_json::Value = serde_json::to_value(&cfg.ui).unwrap();
        assert!(json["session_dir"].is_null());
    }

    #[test]
    fn drops_the_old_center_based_x() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.json"), r#"{"ui":{"x":900.0,"y":10.0}}"#).unwrap();
        let cfg = load_or_create(dir.path()).unwrap();
        assert_eq!(cfg.ui.left, None);
        assert_eq!(cfg.ui.y, Some(10.0));
    }

    #[test]
    fn save_persists_ui_prefs() {
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = load_or_create(dir.path()).unwrap();
        cfg.ui = UiPrefs {
            shape: Shape::Notch,
            default_size: DefaultSize::Minimal,
            monitor: Some("DISPLAY2".into()),
            anchor: Anchor::Left,
            left: Some(640.0),
            right: None,
            center: Some(700.0),
            y: Some(12.0),
            themes: FaceThemes { happy: Theme::Cat, ..FaceThemes::default() },
            session_dir: Some(r"C:\code".into()),
        };
        save(dir.path(), &cfg).unwrap();
        let text = std::fs::read_to_string(dir.path().join("config.json")).unwrap();
        assert!(text.contains("\"shape\": \"notch\""));
        assert!(text.contains("\"default_size\": \"minimal\""));
        assert!(text.contains("\"happy\": \"cat\""));
        assert_eq!(load_or_create(dir.path()).unwrap(), cfg);
    }

    #[test]
    fn anime_themes_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = load_or_create(dir.path()).unwrap();
        cfg.ui.themes = FaceThemes {
            idle: Theme::Nezuko,
            thinking: Theme::Muzan,
            happy: Theme::Douma,
            error: Theme::Madara,
            ..FaceThemes::default()
        };
        save(dir.path(), &cfg).unwrap();
        let text = std::fs::read_to_string(dir.path().join("config.json")).unwrap();
        assert!(text.contains("\"idle\": \"nezuko\""));
        assert!(text.contains("\"error\": \"madara\""));
        assert_eq!(load_or_create(dir.path()).unwrap(), cfg);
    }

    #[test]
    fn themes_default_to_classic() {
        let t = UiPrefs::default().themes;
        for theme in [t.idle, t.thinking, t.happy, t.surprised, t.error, t.sleeping] {
            assert_eq!(theme, Theme::Classic);
        }
    }

    #[test]
    fn partial_themes_fill_with_classic() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.json"), r#"{"ui":{"themes":{"thinking":"xmas"}}}"#).unwrap();
        let cfg = load_or_create(dir.path()).unwrap();
        assert_eq!(cfg.ui.themes.thinking, Theme::Xmas);
        assert_eq!(cfg.ui.themes.idle, Theme::Classic);
    }

    #[test]
    fn unknown_theme_falls_back_to_classic() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.json"),
            r#"{"port":50003,"ui":{"themes":{"thinking":"lava","happy":"pixel"}}}"#,
        )
        .unwrap();
        let cfg = load_or_create(dir.path()).unwrap();
        assert_eq!(cfg.port, 50003);
        assert_eq!(cfg.ui.themes.thinking, Theme::Classic);
        assert_eq!(cfg.ui.themes.happy, Theme::Pixel);
    }
}
