//! Installierte Spiele aus dem Epic Games Launcher.
//!
//! Quellen, in dieser Reihenfolge:
//! 1. `<Data>\Manifests\*.item`: ein Manifest je installiertem Spiel (Titel, Ordner, Kategorien).
//! 2. `<ProgramData>\Epic\UnrealEngineLauncher\LauncherInstalled.dat`: Liste aller Installationen,
//!    fängt Spiele auf, deren Manifest fehlt oder kaputt ist.
//! 3. `<Data>\Catalog\catcache.bin`: Base64-JSON mit Titeln und Artwork (Cover, Breitbild, Logo).
//!
//! `<Data>` steht in der Registry (AppDataPath) und ist sonst `%ProgramData%\Epic\EpicGamesLauncher\Data`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use super::{Game, Store};

/// Was der Scan gesehen hat: hilft, wenn auf einem PC keine Epic-Spiele auftauchen.
#[derive(Serialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// Geprüfte Datenordner mit Anzahl der Manifeste (-1 = Ordner fehlt).
    pub data_dirs: Vec<(String, i64)>,
    /// LauncherInstalled.dat: Pfad und Anzahl der Einträge (-1 = fehlt/unlesbar).
    pub installed_list: Vec<(String, i64)>,
    pub catalog_items: usize,
    pub found: Vec<String>,
    /// Übersprungene Einträge mit Grund.
    pub skipped: Vec<String>,
}

pub fn scan() -> Vec<Game> {
    scan_with_report().0
}

pub fn scan_with_report() -> (Vec<Game>, Report) {
    let mut report = Report::default();
    let roots = data_roots();
    let catalog = roots.iter().find_map(|r| read_catalog(&r.join("Catalog").join("catcache.bin"))).unwrap_or_default();
    report.catalog_items = catalog.len();

    let mut games = Vec::new();
    let mut seen = HashSet::new();

    for root in &roots {
        let dir = root.join("Manifests");
        let Ok(entries) = fs::read_dir(&dir) else {
            report.data_dirs.push((dir.display().to_string(), -1));
            continue;
        };
        let items: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("item")))
            .collect();
        report.data_dirs.push((dir.display().to_string(), items.len() as i64));
        for path in items {
            let file = path.file_name().unwrap_or_default().to_string_lossy().to_string();
            let Some(v) = read_json(&path) else {
                report.skipped.push(format!("{file}: nicht lesbar"));
                continue;
            };
            match from_manifest(&v, &catalog) {
                Ok(g) if seen.insert(g.id.clone()) => {
                    report.found.push(g.title.clone());
                    games.push(g);
                }
                Ok(_) => {}
                Err(why) => report.skipped.push(format!("{}: {why}", str_of(&v, "DisplayName").unwrap_or(&file))),
            }
        }
    }

    // Auffangnetz: Installationsliste des Launchers.
    for path in installed_lists(&roots) {
        let Some(v) = read_json(&path) else {
            report.installed_list.push((path.display().to_string(), -1));
            continue;
        };
        let list = v.get("InstallationList").and_then(Value::as_array).cloned().unwrap_or_default();
        report.installed_list.push((path.display().to_string(), list.len() as i64));
        for e in &list {
            let Some(app) = str_of(e, "AppName") else { continue };
            if seen.contains(&format!("epic:{app}")) {
                continue;
            }
            match from_installed(e, &catalog) {
                Ok(g) if seen.insert(g.id.clone()) => {
                    report.found.push(format!("{} (aus Installationsliste)", g.title));
                    games.push(g);
                }
                Ok(_) => {}
                Err(why) => report.skipped.push(format!("{app}: {why}")),
            }
        }
    }

    (games, report)
}

// ---------- Quellen finden ----------

fn data_roots() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        for key in [r"SOFTWARE\WOW6432Node\Epic Games\EpicGamesLauncher", r"SOFTWARE\Epic Games\EpicGamesLauncher"] {
            if let Ok(k) = hklm.open_subkey(key) {
                if let Ok(p) = k.get_value::<String, _>("AppDataPath") {
                    out.push(PathBuf::from(p.trim_end_matches(['\\', '/'])));
                }
            }
        }
    }
    if let Some(pd) = std::env::var_os("PROGRAMDATA") {
        out.push(Path::new(&pd).join(r"Epic\EpicGamesLauncher\Data"));
    }
    out.push(PathBuf::from(r"C:\ProgramData\Epic\EpicGamesLauncher\Data"));
    dedup(out)
}

fn installed_lists(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = roots
        // ...\Epic\EpicGamesLauncher\Data → ...\Epic
        .iter()
        .filter_map(|r| r.parent()?.parent().map(|epic| epic.join(r"UnrealEngineLauncher\LauncherInstalled.dat")))
        .collect();
    if let Some(pd) = std::env::var_os("PROGRAMDATA") {
        out.push(Path::new(&pd).join(r"Epic\UnrealEngineLauncher\LauncherInstalled.dat"));
    }
    dedup(out).into_iter().filter(|p| p.exists()).collect()
}

fn dedup(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    paths.into_iter().filter(|p| seen.insert(p.to_string_lossy().to_lowercase())).collect()
}

// ---------- Einträge lesen ----------

fn read_json(path: &Path) -> Option<Value> {
    let bytes = fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
}

/// Unreal Engine, Plugins und Assets stehen auch im Launcher, sind aber keine Spiele.
fn is_tool(app_name: &str, categories: &[String]) -> bool {
    const TOOLS: [&str; 6] = ["engines", "software", "plugins", "assets", "digitalcontent", "projectversions"];
    app_name.starts_with("UE_")
        || (!categories.iter().any(|c| c == "games") && categories.iter().any(|c| TOOLS.contains(&c.as_str())))
}

fn from_manifest(v: &Value, catalog: &HashMap<String, CatalogItem>) -> Result<Game, &'static str> {
    let app = str_of(v, "AppName").ok_or("ohne AppName")?;
    if v.get("bIsIncompleteInstall").and_then(Value::as_bool).unwrap_or(false) {
        return Err("Installation unvollständig");
    }
    // DLCs verweisen auf ein anderes Hauptspiel.
    if str_of(v, "MainGameAppName").is_some_and(|m| m != app) {
        return Err("DLC");
    }
    let categories: Vec<String> = v
        .get("AppCategories")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    if is_tool(app, &categories) {
        return Err("kein Spiel (Engine/Tool)");
    }
    let dir = str_of(v, "InstallLocation").ok_or("ohne Installationsordner")?;
    if !Path::new(dir).is_dir() {
        return Err("Installationsordner fehlt (Laufwerk getrennt?)");
    }
    let item = str_of(v, "CatalogItemId").and_then(|id| catalog.get(id));
    let title = str_of(v, "DisplayName").or(item.map(|i| i.title.as_str())).unwrap_or(app);
    Ok(game(app, title, dir, v.get("InstallSize").and_then(Value::as_u64), item))
}

fn from_installed(e: &Value, catalog: &HashMap<String, CatalogItem>) -> Result<Game, &'static str> {
    let app = str_of(e, "AppName").ok_or("ohne AppName")?;
    let item = str_of(e, "ItemId").and_then(|id| catalog.get(id));
    let categories = item.map(|i| i.categories.clone()).unwrap_or_default();
    if is_tool(app, &categories) {
        return Err("kein Spiel (Engine/Tool)");
    }
    let dir = str_of(e, "InstallLocation").ok_or("ohne Installationsordner")?;
    if !Path::new(dir).is_dir() {
        return Err("Installationsordner fehlt (Laufwerk getrennt?)");
    }
    // Ohne Katalog bleibt nur der Ordnername als Titel.
    let folder = Path::new(dir).file_name().map(|f| f.to_string_lossy().to_string());
    let title = item.map(|i| i.title.clone()).or(folder).unwrap_or_else(|| app.to_string());
    Ok(game(app, &title, dir, None, item))
}

fn game(app: &str, title: &str, dir: &str, size: Option<u64>, item: Option<&CatalogItem>) -> Game {
    Game {
        id: format!("epic:{app}"),
        title: title.to_string(),
        store: Store::Epic,
        install_dir: dir.to_string(),
        size_bytes: size.filter(|&s| s > 0),
        last_played: None,
        playtime_minutes: None,
        installed: true,
        cover: item.and_then(|i| i.tall.clone()),
        header: item.and_then(|i| i.wide.clone()),
        hero: item.and_then(|i| i.wide.clone()),
        logo: item.and_then(|i| i.logo.clone()),
        icon: None,
        kind: None,
    }
}

// ---------- Katalog (Artwork) ----------

#[derive(Default, Debug, Clone)]
struct CatalogItem {
    title: String,
    categories: Vec<String>,
    tall: Option<String>,
    wide: Option<String>,
    logo: Option<String>,
}

fn read_catalog(path: &Path) -> Option<HashMap<String, CatalogItem>> {
    let raw = fs::read(path).ok()?;
    let json = base64_decode(&raw)?;
    let items: Vec<Value> = serde_json::from_slice(&json).ok()?;
    Some(
        items
            .iter()
            .filter_map(|it| {
                let id = str_of(it, "id")?.to_string();
                let image = |kinds: &[&str]| {
                    kinds.iter().find_map(|kind| {
                        it.get("keyImages")?
                            .as_array()?
                            .iter()
                            .find(|k| k.get("type").and_then(Value::as_str) == Some(kind))
                            .and_then(|k| str_of(k, "url"))
                            .filter(|u| u.starts_with("https://"))
                            .map(str::to_string)
                    })
                };
                Some((
                    id,
                    CatalogItem {
                        title: str_of(it, "title").unwrap_or_default().to_string(),
                        categories: it
                            .get("categories")
                            .and_then(Value::as_array)
                            .map(|a| a.iter().filter_map(|c| str_of(c, "path")).map(str::to_string).collect())
                            .unwrap_or_default(),
                        tall: image(&["DieselGameBoxTall", "OfferImageTall"]),
                        wide: image(&["DieselGameBox", "OfferImageWide", "Featured"]),
                        logo: image(&["DieselGameBoxLogo"]),
                    },
                ))
            })
            .collect(),
    )
}

/// Standard-Base64 (mit oder ohne Padding, Zeilenumbrüche erlaubt).
fn base64_decode(input: &[u8]) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32)
    };
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let (mut buf, mut bits) = (0u32, 0u32);
    for &c in input {
        if c == b'=' {
            break;
        }
        if c.is_ascii_whitespace() {
            continue;
        }
        buf = (buf << 6) | val(c)?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_base64() {
        assert_eq!(base64_decode(b"W3siaWQiOiJ4In1d").unwrap(), br#"[{"id":"x"}]"#);
        assert_eq!(base64_decode(b"aGk=").unwrap(), b"hi");
    }

    #[test]
    fn reads_manifest_with_catalog_art() {
        let dir = std::env::temp_dir();
        let dir = dir.to_string_lossy().replace('\\', "\\\\");
        let v: Value = serde_json::from_str(&format!(
            r#"{{"AppName":"Sugar","DisplayName":"Rocket League","InstallLocation":"{dir}","CatalogItemId":"abc",
               "MainGameAppName":"Sugar","AppCategories":["public","games","applications"],"InstallSize":123}}"#
        ))
        .unwrap();
        let mut catalog = HashMap::new();
        catalog.insert(
            "abc".to_string(),
            CatalogItem { tall: Some("https://cdn1.epicgames.com/tall.jpg".into()), ..Default::default() },
        );
        let g = from_manifest(&v, &catalog).unwrap();
        assert_eq!(g.id, "epic:Sugar");
        assert_eq!(g.title, "Rocket League");
        assert_eq!(g.cover.as_deref(), Some("https://cdn1.epicgames.com/tall.jpg"));
        assert_eq!(g.size_bytes, Some(123));
    }

    #[test]
    fn skips_tools_dlc_and_missing_folders() {
        let c = HashMap::new();
        let ue: Value = serde_json::json!({"AppName":"UE_5.4","InstallLocation":"C:\\","AppCategories":["engines"]});
        assert!(from_manifest(&ue, &c).is_err());
        let dlc: Value = serde_json::json!({"AppName":"dlc1","MainGameAppName":"Base","InstallLocation":"C:\\"});
        assert!(from_manifest(&dlc, &c).is_err());
        let gone: Value = serde_json::json!({"AppName":"X","InstallLocation":"Z:\\does\\not\\exist"});
        assert!(from_manifest(&gone, &c).is_err());
        // Ohne Kategorien gilt ein Eintrag als Spiel.
        let plain: Value = serde_json::json!({"AppName":"Fortnite","InstallLocation":"C:\\"});
        assert!(from_manifest(&plain, &c).is_ok());
    }

    #[test]
    fn reads_local_catalog_if_present() {
        // Nur ein Rauchtest gegen den echten Cache, falls der Launcher installiert ist.
        if let Some(root) = data_roots().into_iter().find(|r| r.join("Catalog").join("catcache.bin").exists()) {
            let cat = read_catalog(&root.join("Catalog").join("catcache.bin")).expect("catcache lesbar");
            assert!(!cat.is_empty());
        }
    }
}
