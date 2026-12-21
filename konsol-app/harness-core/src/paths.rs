//! Cross-platform user home, configuration, and data folders for Savant-Harness.
//!
//! Linux keeps the historical XDG paths (`~/.config/savant-harness` and
//! `~/.local/share/savant-harness`). macOS uses `~/Library/Application Support`,
//! and Windows uses `%APPDATA%` (config) and `%LOCALAPPDATA%` (data).

use std::path::PathBuf;

pub const APP_DIR: &str = "savant-harness";

/// The user's home folder on Linux, macOS, and Windows.
/// `HOME` takes precedence when set (including tests on any OS).
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .or_else(|| std::env::var_os("USERPROFILE").filter(|h| !h.is_empty()))
        .map(PathBuf::from)
}

/// Per-user configuration directory (`pricing.toml`, `methods/`, optional `api-key`).
pub fn config_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        return home_dir().map(|h| h.join("Library").join("Application Support").join(APP_DIR));
    }
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("APPDATA")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|h| h.join("AppData").join("Roaming")));
        return base.map(|b| b.join(APP_DIR));
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let xdg = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute());
        xdg.or_else(|| home_dir().map(|h| h.join(".config")))
            .map(|b| b.join(APP_DIR))
    }
}

/// Per-user data directory (`history.json`, `cli-usage.jsonl`).
pub fn data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        return home_dir().map(|h| h.join("Library").join("Application Support").join(APP_DIR));
    }
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("APPDATA").filter(|v| !v.is_empty()).map(PathBuf::from))
            .or_else(|| home_dir().map(|h| h.join("AppData").join("Local")));
        return base.map(|b| b.join(APP_DIR));
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let xdg = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute());
        xdg.or_else(|| home_dir().map(|h| h.join(".local").join("share")))
            .map(|b| b.join(APP_DIR))
    }
}

/// Display label for the optional fallback API key file path.
pub fn api_key_label() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        return "~/Library/Application Support/savant-harness/api-key";
    }
    #[cfg(target_os = "windows")]
    {
        return "%APPDATA%\\savant-harness\\api-key";
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "~/.config/savant-harness/api-key"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_platform_dirs_ending_in_app_name() {
        if let Some(cfg) = config_dir() {
            assert!(cfg.ends_with(APP_DIR), "{cfg:?}");
        }
        if let Some(data) = data_dir() {
            assert!(data.ends_with(APP_DIR), "{data:?}");
        }
        assert!(api_key_label().contains(APP_DIR));
    }
}
