//! Steam-Bibliothek (auch nicht installierte Spiele) über die offizielle Steam Web API.

use std::time::Duration;

use serde::Deserialize;

use crate::scanner::{steam::IGNORED_APPIDS, Game, Store};

#[derive(Deserialize)]
struct Envelope {
    response: Response,
}

#[derive(Deserialize)]
struct Response {
    games: Option<Vec<Owned>>,
}

#[derive(Deserialize)]
struct Owned {
    appid: u64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    playtime_forever: u64,
    #[serde(default)]
    rtime_last_played: i64,
}

pub fn is_valid_key(key: &str) -> bool {
    key.len() == 32 && key.chars().all(|c| c.is_ascii_hexdigit())
}

/// Alle Spiele des Kontos als `Game` mit `installed: false`.
pub fn owned_games(key: &str, steam_id: &str) -> Result<Vec<Game>, String> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .new_agent();
    let mut res = agent
        .get("https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/")
        .query("key", key)
        .query("steamid", steam_id)
        .query("include_appinfo", "1")
        .query("include_played_free_games", "1")
        .query("format", "json")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401 | 403) => "Der API-Key wurde von Steam abgelehnt.".to_string(),
            ureq::Error::StatusCode(code) => format!("Steam antwortet mit Fehler {code}."),
            _ => "Steam ist gerade nicht erreichbar.".to_string(),
        })?;
    let body: Envelope = res
        .body_mut()
        .read_json()
        .map_err(|_| "Unerwartete Antwort von Steam.".to_string())?;

    // Ohne "games" ist das Profil (Spieldetails) privat oder das Konto hat keine Spiele.
    let games = body.response.games.ok_or_else(|| {
        "Steam liefert keine Spiele. Stell in deinem Steam-Profil unter Privatsphäre die Spieldetails auf „Öffentlich“."
            .to_string()
    })?;

    Ok(games
        .into_iter()
        .filter(|g| !g.name.is_empty() && !IGNORED_APPIDS.contains(&g.appid.to_string().as_str()))
        .map(|g| Game {
            id: format!("steam:{}", g.appid),
            title: g.name,
            store: Store::Steam,
            install_dir: String::new(),
            size_bytes: None,
            last_played: (g.rtime_last_played > 0).then_some(g.rtime_last_played),
            playtime_minutes: (g.playtime_forever > 0).then_some(g.playtime_forever),
            installed: false,
            cover: None,
            header: None,
            hero: None,
            logo: None,
            icon: None,
            kind: None,
        })
        .collect())
}
