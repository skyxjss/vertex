use std::fs;
use std::path::Path;

use serde::Deserialize;

use super::{Game, Store};

const MANIFEST_DIR: &str = r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests";

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Item {
    display_name: String,
    install_location: String,
    app_name: String,
    #[serde(default)]
    main_game_app_name: Option<String>,
    #[serde(default)]
    app_categories: Vec<String>,
    #[serde(default, rename = "bIsIncompleteInstall")]
    is_incomplete_install: bool,
    #[serde(default)]
    install_size: Option<u64>,
}

pub fn scan() -> Vec<Game> {
    let Ok(entries) = fs::read_dir(MANIFEST_DIR) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("item")))
        .filter_map(|e| parse_item(&e.path()))
        .collect()
}

fn parse_item(path: &Path) -> Option<Game> {
    let item: Item = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
    if item.is_incomplete_install {
        return None;
    }
    // DLCs verweisen auf ein anderes Hauptspiel.
    if item.main_game_app_name.as_deref().is_some_and(|m| m != item.app_name) {
        return None;
    }
    // Unreal Engine & Co. sind keine Spiele.
    if !item.app_categories.is_empty() && !item.app_categories.iter().any(|c| c == "games") {
        return None;
    }
    Some(Game {
        id: format!("epic:{}", item.app_name),
        title: item.display_name,
        store: Store::Epic,
        install_dir: item.install_location,
        size_bytes: item.install_size.filter(|&s| s > 0),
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
