use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Windows,
    MacOs,
}

impl Os {
    pub const CURRENT: Os = if cfg!(target_os = "macos") { Os::MacOs } else { Os::Windows };
}

pub fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_else(std::env::temp_dir)
}

pub fn data_base(os: Os, home: &Path, appdata: Option<PathBuf>) -> PathBuf {
    match os {
        Os::Windows => appdata.unwrap_or_else(|| home.join("AppData").join("Roaming")),
        Os::MacOs => home.join("Library").join("Application Support"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_uses_appdata() {
        let appdata = PathBuf::from(r"C:\u\AppData\Roaming");
        assert_eq!(data_base(Os::Windows, Path::new(r"C:\u"), Some(appdata.clone())), appdata);
    }

    #[test]
    fn windows_without_appdata_falls_back_to_roaming() {
        let home = Path::new(r"C:\u");
        assert_eq!(data_base(Os::Windows, home, None), home.join("AppData").join("Roaming"));
    }

    #[test]
    fn macos_uses_application_support() {
        let home = Path::new("/Users/g");
        assert_eq!(data_base(Os::MacOs, home, None), home.join("Library").join("Application Support"));
    }
}
