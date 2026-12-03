// Configuration management – persisted as TOML in the user's data directory.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ── Appearance ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Theme {
    Dark,
    Light,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Dark
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceConfig {
    pub theme: Theme,
    /// RGB accent colour stored as [r, g, b] 0–255.
    pub accent_color: [u8; 3],
    /// 0.0 (fully opaque) – 1.0 (fully transparent).
    pub transparency: f32,
    /// 0.0 (no blur/glass) – 1.0 (maximum glass).
    pub glass_intensity: f32,
    /// Enable smooth animations.
    pub animations: bool,
    pub window_width: f32,
    pub window_height: f32,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            accent_color: [100, 160, 240],
            transparency: 0.15,
            glass_intensity: 0.85,
            animations: true,
            window_width: 720.0,
            window_height: 500.0,
        }
    }
}

// ── General ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub start_with_windows: bool,
    pub hotkey: String,
    pub minimize_to_tray: bool,
    pub hide_on_launch: bool,
    pub search_as_you_type: bool,
    pub max_results: usize,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            hotkey: "ctrl+space".to_string(),
            minimize_to_tray: true,
            hide_on_launch: true,
            search_as_you_type: true,
            max_results: 20,
        }
    }
}

// ── Applications ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationsConfig {
    pub discover_start_menu: bool,
    pub discover_desktop: bool,
    pub discover_path: bool,
    pub extra_search_paths: Vec<String>,
    pub max_recent: usize,
}

impl Default for ApplicationsConfig {
    fn default() -> Self {
        Self {
            discover_start_menu: true,
            discover_desktop: true,
            discover_path: false,
            extra_search_paths: vec![],
            max_recent: 10,
        }
    }
}

// ── Privacy ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacyConfig {
    pub disable_search_history: bool,
    pub no_telemetry: bool,
}

impl Default for PrivacyConfig {
    fn default() -> Self {
        Self {
            disable_search_history: false,
            no_telemetry: true,
        }
    }
}

// ── Root config ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub appearance: AppearanceConfig,
    pub general: GeneralConfig,
    pub applications: ApplicationsConfig,
    pub privacy: PrivacyConfig,
}

impl Config {
    pub fn config_path() -> PathBuf {
        let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("QuickDeck");
        std::fs::create_dir_all(&path).ok();
        path.push("config.toml");
        path
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).unwrap_or_default(),
            Err(_) => {
                let default = Self::default();
                default.save().ok();
                default
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();
        let text = toml::to_string_pretty(self)?;
        std::fs::write(path, text)?;
        Ok(())
    }

    /// Accent colour as an egui::Color32.
    pub fn accent_egui(&self) -> egui::Color32 {
        let [r, g, b] = self.appearance.accent_color;
        egui::Color32::from_rgb(r, g, b)
    }
}
