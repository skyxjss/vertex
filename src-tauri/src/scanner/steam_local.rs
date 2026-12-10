//! Rückfall ohne API-Key: Spiele, die in den lokalen Steam-Dateien eines Kontos vorkommen.
//! Unvollständig: Nie gestartete oder nie angesehene Spiele fehlen.

use std::collections::HashSet;
use std::fs;

use super::steam::{self, IGNORED_APPIDS};
use super::{appinfo, Game, Store};

const STEAM_ID64_BASE: u64 = 76_561_197_960_265_728;

/// `steam_id`: SteamID64; leer = zuletzt benutztes Konto.
pub fn library_guess(steam_id: &str) -> Vec<Game> {
    let Some(root) = steam::steam_path() else {
        return Vec::new();
    };
    let id64 = if steam_id.is_empty() {
        steam::accounts().into_iter().next().map(|a| a.steam_id).unwrap_or_default()
    } else {
        steam_id.to_string()
    };
    let Some(id32) = id64.parse::<u64>().ok().and_then(|id| id.checked_sub(STEAM_ID64_BASE)) else {
        return Vec::new();
    };
    let config = root.join("userdata").join(id32.to_string()).join("config");

    // 1. Apps mit Aktivität (Spielzeit, Cloud, Start) aus localconfig.vdf.
    let activity = fs::read_to_string(config.join("localconfig.vdf"))
        .map(|src| steam::activity_from(&src))
        .unwrap_or_default();
    let mut ids: HashSet<u32> = activity.keys().filter_map(|k| k.parse().ok()).collect();

    // 2. Spiele, deren Bibliotheksseite geöffnet wurde (librarycache/<appid>.json).
    if let Ok(entries) = fs::read_dir(config.join("librarycache")) {
        for e in entries.flatten() {
            let name = e.file_name();
            if let Some(id) = name.to_string_lossy().strip_suffix(".json").and_then(|s| s.parse().ok()) {
                ids.insert(id);
            }
        }
    }
    // 3. Favoriten-Sammlung; ausgeblendete Spiele bleiben ausgeblendet.
    let (favorites, hidden) = collections(&config);
    ids.extend(favorites);
    ids.retain(|id| *id != 0 && !hidden.contains(id) && !IGNORED_APPIDS.contains(&id.to_string().as_str()));

    // Name und Typ aus dem App-Cache; ohne Eintrag wissen wir nicht, ob es ein Spiel ist.
    let Ok(data) = fs::read(root.join("appcache").join("appinfo.vdf")) else {
        return Vec::new();
    };
    let meta = appinfo::read(&data, &ids);

    let mut games: Vec<Game> = meta
        .into_iter()
        .filter(|(_, m)| m.kind == "game")
        .map(|(id, m)| {
            let a = activity.get(&id.to_string()).copied().unwrap_or_default();
            Game {
                id: format!("steam:{id}"),
                title: m.name,
                store: Store::Steam,
                install_dir: String::new(),
                size_bytes: None,
                last_played: a.last_played,
                playtime_minutes: a.playtime_minutes,
                installed: false,
                cover: m.cover,
                header: m.header,
                hero: m.hero,
                logo: m.logo,
                icon: m.icon,
                kind: Some(m.kind),
            }
        })
        .collect();
    games.sort_by_key(|g| g.title.to_lowercase());
    games
}

/// App-IDs aus den Sammlungen "Favoriten" und "Versteckt" (cloud-storage-namespace-1.json).
fn collections(config: &std::path::Path) -> (Vec<u32>, HashSet<u32>) {
    let mut fav = Vec::new();
    let mut hidden = HashSet::new();
    let file = config.join("cloudstorage").join("cloud-storage-namespace-1.json");
    let Ok(src) = fs::read_to_string(file) else {
        return (fav, hidden);
    };
    let Ok(entries) = serde_json::from_str::<Vec<(String, serde_json::Value)>>(&src) else {
        return (fav, hidden);
    };
    for (key, entry) in entries {
        let target = match key.as_str() {
            "user-collections.favorite" => 0,
            "user-collections.hidden" => 1,
            _ => continue,
        };
        if entry.get("is_deleted").and_then(|d| d.as_bool()) == Some(true) {
            continue;
        }
        let Some(value) = entry.get("value").and_then(|v| v.as_str()) else { continue };
        let Ok(col) = serde_json::from_str::<serde_json::Value>(value) else { continue };
        let added = col.get("added").and_then(|a| a.as_array()).into_iter().flatten();
        for id in added.filter_map(|v| v.as_u64()).filter_map(|v| u32::try_from(v).ok()) {
            if target == 0 {
                fav.push(id);
            } else {
                hidden.insert(id);
            }
        }
    }
    (fav, hidden)
}
