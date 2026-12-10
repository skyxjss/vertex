//! Erkennung installierter Spiele (Steam, Epic).

mod appinfo;
mod epic;
pub mod steam;
pub mod steam_local;
mod vdf;

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Store {
    Steam,
    Epic,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    /// Store-eindeutige ID, z. B. "steam:730" oder "epic:Fortnite".
    pub id: String,
    pub title: String,
    pub store: Store,
    pub install_dir: String,
    /// Größe laut Store-Manifest.
    pub size_bytes: Option<u64>,
    /// Unix-Sekunden; nur Steam (localconfig.vdf).
    pub last_played: Option<i64>,
    /// Gesamtspielzeit; nur Steam.
    pub playtime_minutes: Option<u64>,
    /// false: in der Steam-Bibliothek, aber nicht installiert.
    pub installed: bool,
}

/// Scannt alle unterstützten Stores. Ein fehlender Store liefert einfach keine Spiele.
pub fn scan_all() -> Vec<Game> {
    let mut games = steam::scan();
    games.extend(epic::scan());
    games.sort_by_key(|g| g.title.to_lowercase());
    games
}
