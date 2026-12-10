//! Erkennung installierter Spiele (Steam, Epic).

mod appinfo;
pub mod epic;
pub mod steam;
pub mod steam_local;
mod vdf;

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Store {
    Steam,
    Epic,
    /// Von Hand hinzugefügte .exe.
    Custom,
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
    /// Bild-URLs aus Steams App-Cache; ohne sie nutzt das Frontend die klassischen CDN-Pfade.
    pub cover: Option<String>,
    pub header: Option<String>,
    pub hero: Option<String>,
    pub logo: Option<String>,
    pub icon: Option<String>,
    /// Steam-Typ aus dem App-Cache ("game", "application", "tool" …); None = unbekannt.
    pub kind: Option<String>,
}

/// Ergänzt die Bild-URLs von Steam-Spielen aus appcache/appinfo.vdf.
pub fn add_steam_art(games: &mut [Game]) {
    let ids: std::collections::HashSet<u32> = games.iter().filter_map(|g| g.id.strip_prefix("steam:")?.parse().ok()).collect();
    if ids.is_empty() {
        return;
    }
    let Some(root) = steam::steam_path() else { return };
    let Ok(data) = std::fs::read(root.join("appcache").join("appinfo.vdf")) else { return };
    let meta = appinfo::read(&data, &ids);
    for g in games.iter_mut() {
        let Some(m) = g.id.strip_prefix("steam:").and_then(|id| id.parse().ok()).and_then(|id: u32| meta.get(&id)) else {
            continue;
        };
        g.cover = g.cover.take().or_else(|| m.cover.clone());
        g.header = g.header.take().or_else(|| m.header.clone());
        g.hero = g.hero.take().or_else(|| m.hero.clone());
        g.logo = g.logo.take().or_else(|| m.logo.clone());
        g.icon = g.icon.take().or_else(|| m.icon.clone());
        g.kind = g.kind.take().or_else(|| Some(m.kind.clone()).filter(|k| !k.is_empty()));
    }
}

/// Scannt alle unterstützten Stores. Ein fehlender Store liefert einfach keine Spiele.
pub fn scan_all() -> Vec<Game> {
    let mut games = steam::scan();
    games.extend(epic::scan());
    games.sort_by_key(|g| g.title.to_lowercase());
    add_steam_art(&mut games);
    games
}
