mod custom;
mod display;
mod pad;
mod perf;
mod scanner;
mod settings;
mod steam_store;
mod steam_web;
mod stop;
mod system;
mod tracker;

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

/// Liefert alle installierten Spiele aus Steam und Epic.
/// Nur Dev: Frontend meldet, was beim Controller ankommt (landet in pad-debug.log).
#[tauri::command]
fn pad_log(app: AppHandle, msg: String) {
    pad::log(&app, &format!("ui: {msg}"));
}

#[tauri::command]
async fn scan_games(app: AppHandle) -> Result<Vec<scanner::Game>, String> {
    // Dateisystem und Registry blockieren: nicht auf dem Async-Runtime-Thread ausführen.
    tauri::async_runtime::spawn_blocking(move || custom::scan_all(&app))
        .await
        .map_err(|e| e.to_string())
}

/// Hardware-Übersicht: OS, CPU, GPU, RAM, Laufwerke.
#[tauri::command]
async fn system_info() -> Result<system::SystemInfo, String> {
    tauri::async_runtime::spawn_blocking(system::info)
        .await
        .map_err(|e| e.to_string())
}

/// Aktuelle CPU- und RAM-Auslastung; der Tab fragt sie regelmäßig ab.
#[tauri::command]
fn system_usage(monitor: tauri::State<'_, system::Monitor>) -> system::Usage {
    monitor.usage()
}

/// Steam-Konten, die auf diesem PC angemeldet waren.
#[tauri::command]
async fn steam_accounts() -> Result<Vec<scanner::steam::Account>, String> {
    tauri::async_runtime::spawn_blocking(scanner::steam::accounts)
        .await
        .map_err(|e| e.to_string())
}

/// Einstellungen fürs Frontend; der API-Key selbst verlässt Rust nicht.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsView {
    has_steam_key: bool,
    steam_id: String,
    track_playtime: bool,
    /// FPS, CPU und Arbeitsspeicher pro Sitzung mitschreiben.
    track_performance: bool,
    /// Gerätename des Bildschirms, auf dem Spiele erscheinen sollen; leer = nicht verschieben.
    game_monitor: String,
    /// Ordner mit den Spielzeit-Daten (für "About").
    data_dir: String,
}

#[tauri::command]
fn get_settings(app: AppHandle) -> SettingsView {
    let s = settings::load(&app);
    SettingsView {
        has_steam_key: !s.steam_api_key.is_empty(),
        steam_id: s.steam_id,
        track_playtime: s.track_playtime,
        track_performance: s.track_performance,
        game_monitor: s.game_monitor,
        data_dir: tracker::data_dir_path(&app).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
    }
}

/// `api_key`: None = unverändert, "" = entfernen.
#[tauri::command]
fn save_steam_settings(app: AppHandle, api_key: Option<String>, steam_id: String) -> Result<(), String> {
    let mut s = settings::load(&app);
    if let Some(key) = api_key {
        let key = key.trim().to_string();
        if !key.is_empty() && !steam_web::is_valid_key(&key) {
            return Err("A Steam API key has 32 characters (0-9, A-F).".into());
        }
        s.steam_api_key = key;
    }
    if !steam_id.chars().all(|c| c.is_ascii_digit()) {
        return Err("Invalid SteamID.".into());
    }
    s.steam_id = steam_id;
    settings::save(&app, &s)
}

/// Steam-Bibliothek und woher sie stammt.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SteamLibrary {
    games: Vec<scanner::Game>,
    /// "api": vollständig über die Web API; "local": Schätzung aus lokalen Steam-Dateien.
    source: &'static str,
}

/// Komplette Steam-Bibliothek über die Web API; ohne API-Key der lokale Rückfall.
#[tauri::command]
async fn steam_owned(app: AppHandle) -> Result<SteamLibrary, String> {
    let s = settings::load(&app);
    tauri::async_runtime::spawn_blocking(move || {
        if s.steam_api_key.is_empty() {
            let games = scanner::steam_local::library_guess(&s.steam_id);
            return Ok(SteamLibrary { games, source: "local" });
        }
        let steam_id = if s.steam_id.is_empty() {
            scanner::steam::accounts()
                .into_iter()
                .next()
                .map(|a| a.steam_id)
                .ok_or("No Steam account found on this PC.")?
        } else {
            s.steam_id
        };
        let mut games = steam_web::owned_games(&s.steam_api_key, &steam_id)?;
        scanner::add_steam_art(&mut games);
        Ok(SteamLibrary { games, source: "api" })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Alle aufgezeichneten Spielsitzungen, laufende mit `live: true`.
#[tauri::command]
fn playtime_sessions(app: AppHandle, tracker: tauri::State<'_, tracker::Tracker>) -> Vec<tracker::Session> {
    tracker.sessions(&app)
}

/// Spielzeit-Tracking an- oder ausschalten.
#[tauri::command]
fn set_tracking(app: AppHandle, tracker: tauri::State<'_, tracker::Tracker>, enabled: bool) -> Result<(), String> {
    let mut s = settings::load(&app);
    s.track_playtime = enabled;
    settings::save(&app, &s)?;
    tracker.set_enabled(enabled);
    Ok(())
}

/// FPS-, CPU- und RAM-Aufzeichnung pro Sitzung an- oder ausschalten.
#[tauri::command]
fn set_track_performance(app: AppHandle, tracker: tauri::State<'_, tracker::Tracker>, enabled: bool) -> Result<(), String> {
    let mut s = settings::load(&app);
    s.track_performance = enabled;
    settings::save(&app, &s)?;
    tracker.set_perf(enabled);
    Ok(())
}

/// Kann Vertex FPS erfassen (Administrator oder Gruppe "Performance Log Users")?
#[tauri::command]
async fn fps_available() -> bool {
    tauri::async_runtime::spawn_blocking(perf::fps_available).await.unwrap_or(false)
}

/// Angeschlossene Bildschirme.
#[tauri::command]
fn list_monitors() -> Vec<display::Monitor> {
    display::list()
}

/// Bildschirm für neu gestartete Spiele; leer = nicht eingreifen.
#[tauri::command]
fn set_game_monitor(app: AppHandle, monitor: String) -> Result<(), String> {
    if !monitor.is_empty() && !display::list().iter().any(|m| m.id == monitor) {
        return Err("That display is not connected.".into());
    }
    let mut s = settings::load(&app);
    s.game_monitor = monitor;
    settings::save(&app, &s)
}

/// Öffnet den Ordner mit den Spielzeit-Daten im Explorer.
#[tauri::command]
fn open_data_dir(app: AppHandle) -> Result<(), String> {
    let dir = tracker::data_dir_path(&app).ok_or("Data folder not found.")?;
    app.opener().open_path(dir.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

/// Startet ein Spiel über seinen Launcher (Steam oder Epic).
#[tauri::command]
fn launch_game(app: AppHandle, id: String) -> Result<(), String> {
    start_game(&app, &id)?;
    // Danach auf die Spielfenster warten und sie auf den gewählten Bildschirm setzen.
    display::place_on_launch(app, id);
    Ok(())
}

fn start_game(app: &AppHandle, id: &str) -> Result<(), String> {
    if id.starts_with("custom:") {
        return custom::launch(app, id);
    }
    let url = if let Some(appid) = id.strip_prefix("steam:") {
        if appid.is_empty() || !appid.chars().all(|c| c.is_ascii_digit()) {
            return Err("Invalid app ID.".into());
        }
        format!("steam://rungameid/{appid}")
    } else if let Some(name) = id.strip_prefix("epic:") {
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')) {
            return Err("Invalid Epic app.".into());
        }
        format!("com.epicgames.launcher://apps/{name}?action=launch&silent=true")
    } else {
        return Err("Unknown store.".into());
    };
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// Öffnet den Installationsdialog von Steam für ein Spiel.
#[tauri::command]
fn steam_install(app: AppHandle, app_id: String) -> Result<(), String> {
    if app_id.is_empty() || !app_id.chars().all(|c| c.is_ascii_digit()) {
        return Err("Invalid app ID.".into());
    }
    app.opener()
        .open_url(format!("steam://install/{app_id}"), None::<&str>)
        .map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
struct PickedExe {
    path: String,
    title: String,
}

/// Dateidialog für eine .exe; None, wenn abgebrochen.
#[tauri::command]
async fn pick_exe(app: AppHandle) -> Result<Option<PickedExe>, String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let file = app
            .dialog()
            .file()
            .set_title("Choose a game")
            .add_filter("Programme", &["exe"])
            .blocking_pick_file()?;
        let path = file.into_path().ok()?;
        Some(PickedExe { title: custom::suggest_title(&path), path: path.display().to_string() })
    })
    .await
    .map_err(|e| e.to_string())
}

/// Dateidialog für ein Cover-Bild; None, wenn abgebrochen.
#[tauri::command]
async fn pick_image(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let file = app
            .dialog()
            .file()
            .set_title("Choose a cover")
            .add_filter("Bilder", &["png", "jpg", "jpeg", "webp"])
            .blocking_pick_file()?;
        file.into_path().ok().map(|p| p.display().to_string())
    })
    .await
    .map_err(|e| e.to_string())
}

/// Eigene Spiele ändern sich: Tracking sofort mitziehen.
fn refresh_tracking(app: &AppHandle) {
    let games = custom::scan_all(app);
    app.state::<tracker::Tracker>().set_games(&games);
}

#[tauri::command]
async fn custom_add(app: AppHandle, exe: String, title: String, cover: Option<String>) -> Result<scanner::Game, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let game = custom::add(&app, &exe, &title, cover.as_deref())?;
        refresh_tracking(&app);
        Ok(game)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn custom_update(app: AppHandle, id: String, title: Option<String>, cover: Option<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || custom::update(&app, &id, title.as_deref(), cover.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn custom_remove(app: AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        custom::remove(&app, &id)?;
        refresh_tracking(&app);
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Läuft das Spiel gerade (unabhängig vom Tracking)?
#[tauri::command]
async fn game_running(app: AppHandle, id: String) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || stop::is_running(&app, &id))
        .await
        .map_err(|e| e.to_string())
}

/// Beendet ein laufendes Spiel: normal (Schließen-Nachricht) oder mit `force` hart.
#[tauri::command]
async fn stop_game(app: AppHandle, id: String, force: bool) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || stop::stop(&app, &id, force))
        .await
        .map_err(|e| e.to_string())?
}

/// Was der Epic-Scan gefunden und übersprungen hat (Settings > About).
#[tauri::command]
async fn epic_report() -> Result<scanner::epic::Report, String> {
    tauri::async_runtime::spawn_blocking(|| scanner::epic::scan_with_report().1)
        .await
        .map_err(|e| e.to_string())
}

/// Kurzinfos aus dem Steam-Store (Beschreibung, Genres, Entwickler, Release).
#[tauri::command]
async fn steam_app_details(app_id: String) -> Result<steam_store::AppDetails, String> {
    if app_id.is_empty() || !app_id.chars().all(|c| c.is_ascii_digit()) {
        return Err("Invalid app ID.".into());
    }
    tauri::async_runtime::spawn_blocking(move || steam_store::app_details(&app_id))
        .await
        .map_err(|e| e.to_string())?
}

/// Öffnet den Installationsordner eines installierten Spiels. Nur Ordner aus dem eigenen Scan, kein freier Pfad.
#[tauri::command]
async fn open_install_dir(app: AppHandle, id: String) -> Result<(), String> {
    let app2 = app.clone();
    let dir = tauri::async_runtime::spawn_blocking(move || {
        custom::scan_all(&app2)
            .into_iter()
            .find(|g| g.id == id && g.installed && !g.install_dir.is_empty())
            .map(|g| g.install_dir)
    })
    .await
    .map_err(|e| e.to_string())?
    .ok_or("Install folder not found.")?;
    app.opener().open_path(dir, None::<&str>).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(system::Monitor::default())
        .manage(tracker::Tracker::default())
        .setup(|app| {
            let handle = app.handle().clone();
            let s = settings::load(&handle);
            pad::start(handle.clone());
            tracker::start(handle, s.track_playtime, s.track_performance);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            pad_log,
            scan_games,
            system_info,
            system_usage,
            steam_accounts,
            get_settings,
            save_steam_settings,
            steam_owned,
            steam_install,
            launch_game,
            playtime_sessions,
            set_tracking,
            set_track_performance,
            fps_available,
            list_monitors,
            set_game_monitor,
            open_data_dir,
            steam_app_details,
            open_install_dir,
            epic_report,
            pick_exe,
            pick_image,
            custom_add,
            custom_update,
            custom_remove,
            game_running,
            stop_game
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

