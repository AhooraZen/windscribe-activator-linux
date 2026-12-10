use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Supported UI/CLI languages matching the original C# `CultureInfo` toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Fa,
}

impl Lang {
    /// Parses `"en"` or `"fa"` (case-insensitive).
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "en" | "en-us" => Some(Self::En),
            "fa" | "fa-ir" => Some(Self::Fa),
            _ => None,
        }
    }

    /// Returns the persisted config token (`"en"` or `"fa"`).
    pub const fn as_code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fa => "fa",
        }
    }
}

/// Resolved directories used for app config and Windscribe Linux state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    pub app_config_dir: Option<PathBuf>,
    pub windscribe_config_dir: Option<PathBuf>,
    pub windscribe_data_dir: Option<PathBuf>,
}

impl AppPaths {
    /// Resolves directories from environment overrides and XDG defaults.
    pub fn from_env() -> Self {
        Self {
            app_config_dir: app_config_dir(),
            windscribe_config_dir: windscribe_config_dir(),
            windscribe_data_dir: windscribe_data_dir(),
        }
    }
}

fn xdg_dir(env_key: &str, fallback_suffix: &[&str]) -> Option<PathBuf> {
    if let Some(val) = env::var_os(env_key)
        && !val.is_empty()
    {
        return Some(PathBuf::from(val));
    }
    let home = env::var_os("HOME").filter(|v| !v.is_empty())?;
    let mut path = PathBuf::from(home);
    for seg in fallback_suffix {
        path.push(seg);
    }
    Some(path)
}

/// Directory holding `lang.cfg` (`$WINDSCRIBE_ACTIVATOR_CONFIG_DIR` or `$XDG_CONFIG_HOME/WindscribeActivator`).
pub fn app_config_dir() -> Option<PathBuf> {
    if let Some(val) = env::var_os("WINDSCRIBE_ACTIVATOR_CONFIG_DIR")
        && !val.is_empty()
    {
        return Some(PathBuf::from(val));
    }
    xdg_dir("XDG_CONFIG_HOME", &[".config"]).map(|p| p.join("WindscribeActivator"))
}

/// Linux Windscribe config directory (`$WINDSCRIBE_CONFIG_DIR` or `$XDG_CONFIG_HOME/Windscribe`).
pub fn windscribe_config_dir() -> Option<PathBuf> {
    if let Some(val) = env::var_os("WINDSCRIBE_CONFIG_DIR")
        && !val.is_empty()
    {
        return Some(PathBuf::from(val));
    }
    xdg_dir("XDG_CONFIG_HOME", &[".config"]).map(|p| p.join("Windscribe"))
}

/// Linux Windscribe data directory (`$WINDSCRIBE_DATA_DIR` or `$XDG_DATA_HOME/Windscribe`).
pub fn windscribe_data_dir() -> Option<PathBuf> {
    if let Some(val) = env::var_os("WINDSCRIBE_DATA_DIR")
        && !val.is_empty()
    {
        return Some(PathBuf::from(val));
    }
    xdg_dir("XDG_DATA_HOME", &[".local", "share"]).map(|p| p.join("Windscribe"))
}

/// Loads saved language from `lang.cfg` inside `dir`, defaulting to `Lang::En`.
pub fn load_lang_from(dir: Option<&Path>) -> Lang {
    let Some(dir) = dir else {
        return Lang::En;
    };
    let Ok(raw) = fs::read_to_string(dir.join("lang.cfg")) else {
        return Lang::En;
    };
    if raw.trim() == "fa" {
        Lang::Fa
    } else {
        Lang::En
    }
}

/// Persists `"en"` or `"fa"` into `lang.cfg` inside `dir`, creating parent directories as needed.
pub fn save_lang_to(dir: Option<&Path>, lang: Lang) -> io::Result<PathBuf> {
    let dir =
        dir.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME directory is not set"))?;
    fs::create_dir_all(dir)?;
    let path = dir.join("lang.cfg");
    fs::write(&path, lang.as_code())?;
    Ok(path)
}
