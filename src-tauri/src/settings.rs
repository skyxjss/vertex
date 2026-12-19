//! Einstellungen als JSON im App-Konfigurationsordner (%APPDATA%\<identifier>\settings.json).

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Steam-Web-API-Key; bleibt lokal und geht nur an api.steampowered.com.
    pub steam_api_key: String,
    /// Gewähltes Steam-Konto (SteamID64); leer = zuletzt benutztes.
    pub steam_id: String,
    /// Spielzeit lokal mitschreiben (Prozesse beobachten).
    pub track_playtime: bool,
    /// Pro Sitzung FPS, CPU und Arbeitsspeicher mitschreiben (braucht `track_playtime`).
    pub track_performance: bool,
    /// Gerätename des Bildschirms (z. B. `\\.\DISPLAY2`), auf dem Spiele erscheinen sollen; leer = nicht verschieben.
    pub game_monitor: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            steam_api_key: String::new(),
            steam_id: String::new(),
            track_playtime: true,
            track_performance: true,
            game_monitor: String::new(),
        }
    }
}

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_config_dir().map_err(|e| e.to_string())?.join("settings.json"))
}

pub fn load(app: &AppHandle) -> Settings {
    path(app)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let p = path(app)?;
    if let Some(dir) = p.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(p, json).map_err(|e| e.to_string())
}
