//! Laufende Spiele erkennen und beenden.
//!
//! Welche Prozesse gehören zu einem Spiel?
//! - Store-Spiele: alles, dessen .exe im Installationsordner liegt (wie beim Tracking).
//! - Eigene Spiele: genau die eingetragene .exe. Ihr Ordner kann der Desktop oder "Downloads" sein,
//!   dort laufen auch andere Programme. Kindprozesse (z. B. Java bei Minecraft) beendet `/T` mit.
//!
//! Beendet wird über `taskkill`: ohne /F bekommt das Spiel eine normale Schließen-Nachricht
//! (wie ein Klick auf X), mit /F wird es hart beendet.

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::AppHandle;

use crate::custom;
use crate::scanner::Store;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Wonach Prozesse des Spiels erkannt werden.
#[derive(Debug, PartialEq)]
pub(crate) enum Target {
    /// Ordner mit abschließendem "\", kleingeschrieben.
    Dir(String),
    /// Vollständiger .exe-Pfad, kleingeschrieben.
    Exe(String),
}

fn norm(p: &str) -> String {
    p.replace('/', "\\").to_lowercase()
}

pub(crate) fn target_for(app: &AppHandle, id: &str) -> Result<Target, String> {
    if id.starts_with("custom:") {
        let c = custom::list(app).into_iter().find(|c| c.id == id).ok_or("Game not found.")?;
        return Ok(Target::Exe(norm(&c.exe)));
    }
    let game = custom::scan_all(app)
        .into_iter()
        .find(|g| g.id == id && g.installed && g.store != Store::Custom)
        .ok_or("Game is not installed.")?;
    dir_target(&game.install_dir).ok_or_else(|| "Install folder is too general, stop cancelled.".into())
}

/// Nur Ordner, die eindeutig zu einem Spiel gehören: mindestens zwei Ebenen unter dem Laufwerk,
/// nie Windows, Programme oder ein Benutzerordner selbst.
fn dir_target(dir: &str) -> Option<Target> {
    let mut d = norm(dir.trim());
    if !d.ends_with('\\') {
        d.push('\\');
    }
    let parts: Vec<&str> = d.trim_end_matches('\\').split('\\').filter(|s| !s.is_empty()).collect();
    if parts.len() < 3 {
        return None; // z. B. "c:\games\" oder "c:\"
    }
    let second = parts[1];
    let blocked = ["windows", "programdata"];
    if blocked.contains(&second) || (second == "users" && parts.len() < 5) {
        return None;
    }
    Some(Target::Dir(d))
}

pub(crate) fn matches(target: &Target, exe: &str) -> bool {
    let exe = norm(exe);
    match target {
        Target::Dir(d) => exe.starts_with(d.as_str()),
        Target::Exe(e) => exe == *e,
    }
}

fn pids(target: &Target) -> Vec<u32> {
    let Ok(mut sys) = System::new() else { return Vec::new() };
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_exe(UpdateKind::Always));
    let me = std::process::id();
    sys.processes()
        .iter()
        .filter(|(pid, _)| pid.as_u32() != me)
        .filter(|(_, p)| p.exe().and_then(Path::to_str).is_some_and(|e| matches(target, e)))
        .map(|(pid, _)| pid.as_u32())
        .collect()
}

/// Läuft gerade ein Prozess des Spiels?
pub fn is_running(app: &AppHandle, id: &str) -> bool {
    target_for(app, id).map(|t| !pids(&t).is_empty()).unwrap_or(false)
}

/// Beendet das Spiel; `force` = hart. Liefert die Zahl der angesprochenen Prozesse.
pub fn stop(app: &AppHandle, id: &str, force: bool) -> Result<usize, String> {
    let target = target_for(app, id)?;
    let pids = pids(&target);
    if pids.is_empty() {
        return Ok(0);
    }
    let mut args: Vec<String> = Vec::new();
    for pid in &pids {
        args.push("/PID".into());
        args.push(pid.to_string());
    }
    args.push("/T".into());
    if force {
        args.push("/F".into());
    }
    // Exit-Code ignorieren: Kindprozesse können schon weg sein, das ist kein Fehler.
    Command::new("taskkill")
        .args(&args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("taskkill not available: {e}"))?;
    Ok(pids.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_broad_folders() {
        assert!(dir_target(r"C:\").is_none());
        assert!(dir_target(r"C:\Games").is_none());
        assert!(dir_target(r"C:\Windows\System32").is_none());
        assert!(dir_target(r"C:\Users\x\Desktop").is_none());
        assert!(dir_target(r"C:\Program Files (x86)\Steam\steamapps\common\Hades").is_some());
        assert!(dir_target(r"D:\Games\Epic\Fortnite").is_some());
        assert!(dir_target(r"C:\Users\x\Games\Foo\Bar").is_some());
    }

    #[test]
    fn matches_dir_prefix_or_exact_exe() {
        let d = dir_target(r"C:\Games\Epic\Fortnite").unwrap();
        assert!(matches(&d, r"c:\games\epic\fortnite\bin\fortniteclient.exe"));
        assert!(!matches(&d, r"C:\Games\Epic\FortniteOther\x.exe"));
        let e = Target::Exe(norm(r"C:\Users\x\Desktop\Game.exe"));
        assert!(matches(&e, r"c:\users\x\desktop\game.exe"));
        assert!(!matches(&e, r"C:\Users\x\Desktop\Other.exe"));
    }

    /// Echter Ablauf mit einer Kopie von ping.exe in einem eigenen Temp-Ordner: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn finds_and_stops_a_real_process() {
        let dir = std::env::temp_dir().join("vertex-stop-test").join("game");
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("fakegame.exe");
        std::fs::copy(r"C:\Windows\System32\PING.EXE", &exe).unwrap();
        let mut child = Command::new(&exe).args(["-t", "127.0.0.1"]).creation_flags(CREATE_NO_WINDOW).spawn().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));

        let target = dir_target(&dir.display().to_string()).unwrap();
        let found = pids(&target);
        assert_eq!(found, vec![child.id()]);

        let status = Command::new("taskkill")
            .args(["/PID", &child.id().to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .unwrap();
        assert!(status.status.success());
        child.wait().unwrap();
        assert!(pids(&target).is_empty());
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }
}
