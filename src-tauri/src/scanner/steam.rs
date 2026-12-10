use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use super::{vdf, Game, Store};

/// Steam-Tools, die keine Spiele sind.
pub const IGNORED_APPIDS: &[&str] = &[
    "480",     // Spacewar (Valves Test-App)
    "228980",  // Steamworks Common Redistributables
    "1070560", // Steam Linux Runtime
    "1391110", // Steam Linux Runtime - Soldier
    "1628350", // Steam Linux Runtime - Sniper
];

pub fn scan() -> Vec<Game> {
    let Some(steam_root) = steam_path() else {
        return Vec::new();
    };

    let activity = activity(&steam_root);
    let mut games = Vec::new();
    let mut seen = HashSet::new();
    for lib in library_folders(&steam_root) {
        let steamapps = lib.join("steamapps");
        let Ok(entries) = fs::read_dir(&steamapps) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !(name.starts_with("appmanifest_") && name.ends_with(".acf")) {
                continue;
            }
            if let Some(mut game) = parse_manifest(&entry.path(), &steamapps)
                && seen.insert(game.id.clone())
            {
                if let Some(a) = activity.get(&game.id["steam:".len()..]) {
                    game.last_played = a.last_played;
                    game.playtime_minutes = a.playtime_minutes;
                }
                games.push(game);
            }
        }
    }
    games
}

fn parse_manifest(path: &Path, steamapps: &Path) -> Option<Game> {
    let doc = vdf::parse(&fs::read_to_string(path).ok()?);
    let app = doc.get("AppState")?;
    let appid = app.str("appid")?;
    if IGNORED_APPIDS.contains(&appid) {
        return None;
    }
    let title = app.str("name").filter(|n| !n.is_empty())?;
    let install_dir = steamapps.join("common").join(app.str("installdir")?);
    Some(Game {
        id: format!("steam:{appid}"),
        title: title.to_string(),
        store: Store::Steam,
        install_dir: install_dir.to_string_lossy().into_owned(),
        size_bytes: app.str("SizeOnDisk").and_then(|s| s.parse().ok()).filter(|&s| s > 0),
        last_played: None,
        playtime_minutes: None,
        installed: true,
        cover: None,
        header: None,
        hero: None,
        logo: None,
        icon: None,
        kind: None,
    })
}

#[derive(Default, Clone, Copy)]
pub struct Activity {
    pub last_played: Option<i64>,
    pub playtime_minutes: Option<u64>,
}

/// Zuletzt gespielt und Spielzeit je App-ID aus userdata/<user>/config/localconfig.vdf.
/// Bei mehreren Steam-Konten auf dem PC gilt jeweils der höchste Wert.
fn activity(steam_root: &Path) -> HashMap<String, Activity> {
    let mut out: HashMap<String, Activity> = HashMap::new();
    let Ok(users) = fs::read_dir(steam_root.join("userdata")) else {
        return out;
    };
    for user in users.flatten() {
        let file = user.path().join("config").join("localconfig.vdf");
        let Ok(src) = fs::read_to_string(file) else { continue };
        for (appid, a) in activity_from(&src) {
            let entry = out.entry(appid).or_default();
            entry.last_played = entry.last_played.max(a.last_played);
            entry.playtime_minutes = entry.playtime_minutes.max(a.playtime_minutes);
        }
    }
    out
}

/// Alle Apps aus einer localconfig.vdf, mit Spielzeit und "zuletzt gespielt", falls vorhanden.
pub fn activity_from(src: &str) -> HashMap<String, Activity> {
    let doc = vdf::parse(src);
    let apps = ["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"]
        .iter()
        .try_fold(&doc, |node, key| node.get(key));
    let Some(apps) = apps else {
        return HashMap::new();
    };
    apps.entries()
        .filter(|(id, _)| id.chars().all(|c| c.is_ascii_digit()))
        .map(|(appid, app)| {
            let num = |k: &str| app.str(k).and_then(|v| v.parse::<i64>().ok()).filter(|&v| v > 0);
            let a = Activity { last_played: num("LastPlayed"), playtime_minutes: num("Playtime").map(|m| m as u64) };
            (appid.clone(), a)
        })
        .collect()
}

/// Alle Steam-Bibliotheken; die Hauptinstallation ist immer dabei.
fn library_folders(steam_root: &Path) -> Vec<PathBuf> {
    let mut libs = vec![steam_root.to_path_buf()];
    let file = steam_root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(src) = fs::read_to_string(file) {
        let doc = vdf::parse(&src);
        if let Some(folders) = doc.get("libraryfolders") {
            for (key, value) in folders.entries() {
                // Nur nummerierte Einträge; neues Format: Objekt mit "path", altes: direkter Pfad.
                if !key.chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                let path = match value {
                    vdf::Value::Str(p) => Some(p.as_str()),
                    vdf::Value::Obj(_) => value.str("path"),
                };
                if let Some(p) = path {
                    libs.push(PathBuf::from(p));
                }
            }
        }
    }
    let mut seen = HashSet::new();
    libs.retain(|p| seen.insert(normalize(p)));
    libs
}

fn normalize(p: &Path) -> String {
    p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

/// Ein auf diesem PC angemeldetes Steam-Konto (config/loginusers.vdf).
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub steam_id: String,
    pub persona: String,
    pub most_recent: bool,
}

/// Alle bekannten Konten, das zuletzt benutzte zuerst.
pub fn accounts() -> Vec<Account> {
    let Some(root) = steam_path() else {
        return Vec::new();
    };
    let Ok(src) = fs::read_to_string(root.join("config").join("loginusers.vdf")) else {
        return Vec::new();
    };
    let doc = vdf::parse(&src);
    let Some(users) = doc.get("users") else {
        return Vec::new();
    };
    let mut list: Vec<(Account, u64)> = users
        .entries()
        .filter(|(id, _)| id.chars().all(|c| c.is_ascii_digit()))
        .map(|(id, u)| {
            let account = Account {
                steam_id: id.clone(),
                persona: u.str("PersonaName").unwrap_or_default().to_string(),
                most_recent: false,
            };
            let mut rank = u.str("Timestamp").and_then(|t| t.parse().ok()).unwrap_or(0);
            if u.str("MostRecent") == Some("1") {
                rank = u64::MAX;
            }
            (account, rank)
        })
        .collect();
    list.sort_by(|a, b| b.1.cmp(&a.1));
    let mut out: Vec<Account> = list.into_iter().map(|(a, _)| a).collect();
    if let Some(first) = out.first_mut() {
        first.most_recent = true;
    }
    out
}

#[cfg(windows)]
pub fn steam_path() -> Option<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let candidates = [
        (HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
    ];
    candidates
        .iter()
        .filter_map(|(hive, key, value)| {
            RegKey::predef(*hive).open_subkey(key).ok()?.get_value::<String, _>(value).ok()
        })
        // HKCU\SteamPath steht als "c:/program files (x86)/steam" drin.
        .map(|p| PathBuf::from(p.replace('/', "\\")))
        .chain(std::iter::once(PathBuf::from(r"C:\Program Files (x86)\Steam")))
        .find(|p| p.join("steamapps").is_dir())
}

#[cfg(not(windows))]
pub fn steam_path() -> Option<PathBuf> {
    None
}
