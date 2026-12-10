mod scanner;

/// Liefert alle installierten Spiele aus Steam und Epic.
#[tauri::command]
async fn scan_games() -> Result<Vec<scanner::Game>, String> {
    // Dateisystem und Registry blockieren: nicht auf dem Async-Runtime-Thread ausführen.
    tauri::async_runtime::spawn_blocking(scanner::scan_all)
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![scan_games])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
