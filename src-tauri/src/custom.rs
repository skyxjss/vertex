//! Eigene Spiele: beliebige .exe (Minecraft, Emulatoren, Spiele ohne Store), die Vertex selbst startet.
//!
//! Gespeichert in `<AppConfig>\custom_games.json`, Cover-Bilder als Kopie in `<AppConfig>\covers\`.
//! Gestartet wird nur, was hier eingetragen ist: das Frontend schickt die ID, nie einen Pfad.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::scanner::{self, Game, Store};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Custom {
    pub id: String,
    pub title: String,
    pub exe: String,
    /// Dateiname im covers-Ordner.
    #[serde(default)]
    pub cover: Option<String>,
}

const MAX_COVER_BYTES: u64 = 10 * 1024 * 1024;

fn config_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_config_dir().map_err(|e| e.to_string())
}

pub fn list(app: &AppHandle) -> Vec<Custom> {
    config_dir(app)
        .ok()
        .and_then(|d| fs::read_to_string(d.join("custom_games.json")).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save(app: &AppHandle, items: &[Custom]) -> Result<(), String> {
    let dir = config_dir(app)?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
    fs::write(dir.join("custom_games.json"), json).map_err(|e| e.to_string())
}

/// Store-Spiele plus eigene Spiele: Grundlage für Bibliothek und Tracking.
pub fn scan_all(app: &AppHandle) -> Vec<Game> {
    let mut games = scanner::scan_all();
    games.extend(games_of(app));
    games.sort_by_key(|g| g.title.to_lowercase());
    games
}

pub fn games_of(app: &AppHandle) -> Vec<Game> {
    let covers = config_dir(app).map(|d| d.join("covers")).ok();
    list(app)
        .into_iter()
        .map(|c| {
            let exe = Path::new(&c.exe);
            let cover = c.cover.as_ref().zip(covers.as_ref()).and_then(|(f, dir)| data_url(&dir.join(f)));
            Game {
                id: c.id,
                title: c.title,
                store: Store::Custom,
                install_dir: exe.parent().map(|p| p.display().to_string()).unwrap_or_default(),
                size_bytes: None,
                last_played: None,
                playtime_minutes: None,
                // Fehlt die .exe (Laufwerk getrennt, deinstalliert), bleibt der Eintrag sichtbar, aber "nicht installiert".
                installed: exe.is_file(),
                hero: cover.clone(),
                header: cover.clone(),
                cover,
                logo: None,
                icon: None,
                kind: None,
            }
        })
        .collect()
}

/// Vorschlag für den Titel aus dem Dateinamen: "MinecraftLauncher.exe" → "Minecraft Launcher".
pub fn suggest_title(exe: &Path) -> String {
    let stem = exe.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut out = String::new();
    let mut prev: Option<char> = None;
    for c in stem.chars() {
        let c = if c == '_' || c == '-' || c == '.' { ' ' } else { c };
        if let Some(p) = prev {
            if c.is_uppercase() && p.is_lowercase() {
                out.push(' ');
            }
        }
        out.push(c);
        prev = Some(c);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn id_for(exe: &str) -> String {
    // FNV-1a über den Pfad: dieselbe .exe bekommt immer dieselbe ID (für Tracking und Favoriten).
    let mut h: u64 = 0xcbf29ce484222325;
    for b in exe.to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("custom:{h:016x}")
}

pub fn add(app: &AppHandle, exe: &str, title: &str, cover: Option<&str>) -> Result<Game, String> {
    let path = Path::new(exe);
    if !path.is_file() || !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        return Err("Bitte eine .exe-Datei wählen.".into());
    }
    let title = title.trim();
    if title.is_empty() {
        return Err("Bitte einen Namen eingeben.".into());
    }
    let mut items = list(app);
    let id = id_for(exe);
    if items.iter().any(|c| c.id == id) {
        return Err("Dieses Spiel ist schon in der Bibliothek.".into());
    }
    let cover = match cover {
        Some(src) => Some(copy_cover(app, &id, Path::new(src))?),
        None => None,
    };
    items.push(Custom { id: id.clone(), title: title.to_string(), exe: exe.to_string(), cover });
    save(app, &items)?;
    games_of(app).into_iter().find(|g| g.id == id).ok_or_else(|| "Speichern fehlgeschlagen.".into())
}

/// Name und/oder Cover ändern. `cover`: Some(Pfad) = neues Bild, None = behalten.
pub fn update(app: &AppHandle, id: &str, title: Option<&str>, cover: Option<&str>) -> Result<(), String> {
    let mut items = list(app);
    let item = items.iter_mut().find(|c| c.id == id).ok_or("Eintrag nicht gefunden.")?;
    if let Some(t) = title.map(str::trim).filter(|t| !t.is_empty()) {
        item.title = t.to_string();
    }
    if let Some(src) = cover {
        let old = item.cover.take();
        item.cover = Some(copy_cover(app, id, Path::new(src))?);
        if let (Some(old), Ok(dir)) = (old, config_dir(app)) {
            if Some(&old) != item.cover.as_ref() {
                let _ = fs::remove_file(dir.join("covers").join(old));
            }
        }
    }
    save(app, &items)
}

pub fn remove(app: &AppHandle, id: &str) -> Result<(), String> {
    let mut items = list(app);
    let Some(pos) = items.iter().position(|c| c.id == id) else { return Ok(()) };
    let removed = items.remove(pos);
    if let (Some(f), Ok(dir)) = (removed.cover, config_dir(app)) {
        let _ = fs::remove_file(dir.join("covers").join(f));
    }
    save(app, &items)
}

/// Startet die eingetragene .exe im eigenen Ordner (viele Spiele erwarten das als Arbeitsverzeichnis).
pub fn launch(app: &AppHandle, id: &str) -> Result<(), String> {
    let item = list(app).into_iter().find(|c| c.id == id).ok_or("Spiel nicht gefunden.")?;
    let exe = Path::new(&item.exe);
    if !exe.is_file() {
        return Err(format!("{} fehlt: {}", item.title, item.exe));
    }
    let mut cmd = Command::new(exe);
    if let Some(dir) = exe.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn().map(|_| ()).map_err(|e| format!("Start fehlgeschlagen: {e}"))
}

fn copy_cover(app: &AppHandle, id: &str, src: &Path) -> Result<String, String> {
    let ext = src
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .filter(|e| ["png", "jpg", "jpeg", "webp"].contains(&e.as_str()))
        .ok_or("Cover: bitte PNG, JPG oder WebP wählen.")?;
    let size = fs::metadata(src).map_err(|e| e.to_string())?.len();
    if size > MAX_COVER_BYTES {
        return Err("Cover: das Bild ist größer als 10 MB.".into());
    }
    let dir = config_dir(app)?.join("covers");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Neuer Name bei jedem Wechsel, damit die WebView kein altes Bild aus dem Cache zeigt.
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name = format!("{}-{stamp}.{ext}", id.trim_start_matches("custom:"));
    fs::copy(src, dir.join(&name)).map_err(|e| e.to_string())?;
    Ok(name)
}

/// Bild als data:-URL, damit die WebView es ohne Dateizugriff anzeigen kann.
fn data_url(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let mime = match path.extension()?.to_string_lossy().to_lowercase().as_str() {
        "png" => "image/png",
        "webp" => "image/webp",
        _ => "image/jpeg",
    };
    Some(format!("data:{mime};base64,{}", base64_encode(&bytes)))
}

fn base64_encode(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_readable_titles() {
        assert_eq!(suggest_title(Path::new(r"C:\x\MinecraftLauncher.exe")), "Minecraft Launcher");
        assert_eq!(suggest_title(Path::new(r"C:\x\my_cool-game.exe")), "my cool game");
        assert_eq!(suggest_title(Path::new(r"C:\x\osu!.exe")), "osu!");
    }

    #[test]
    fn same_exe_same_id() {
        assert_eq!(id_for(r"C:\Games\A.exe"), id_for(r"c:\games\a.exe"));
        assert_ne!(id_for(r"C:\Games\A.exe"), id_for(r"C:\Games\B.exe"));
    }

    #[test]
    fn encodes_base64() {
        assert_eq!(base64_encode(b"hi"), "aGk=");
        assert_eq!(base64_encode(b"abc"), "YWJj");
        assert_eq!(base64_encode(b"a"), "YQ==");
    }
}
