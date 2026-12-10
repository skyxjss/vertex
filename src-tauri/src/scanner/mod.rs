//! Erkennung installierter Spiele (Steam, Epic).

mod epic;
mod steam;
mod vdf;

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Store {
    Steam,
    Epic,
}

#[derive(Debug, Clone, Serialize)]
pub struct Game {
    /// Store-eindeutige ID, z. B. "steam:730" oder "epic:Fortnite".
    pub id: String,
    pub title: String,
    pub store: Store,
    pub install_dir: String,
}

/// Scannt alle unterstützten Stores. Ein fehlender Store liefert einfach keine Spiele.
pub fn scan_all() -> Vec<Game> {
    let mut games = steam::scan();
    games.extend(epic::scan());
    games.sort_by_key(|g| g.title.to_lowercase());
    games
}
