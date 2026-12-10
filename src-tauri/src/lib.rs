mod scanner;
mod system;

/// Liefert alle installierten Spiele aus Steam und Epic.
#[tauri::command]
async fn scan_games() -> Result<Vec<scanner::Game>, String> {
    // Dateisystem und Registry blockieren: nicht auf dem Async-Runtime-Thread ausführen.
    tauri::async_runtime::spawn_blocking(scanner::scan_all)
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(system::Monitor::default())
        .invoke_handler(tauri::generate_handler![scan_games, system_info, system_usage])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

