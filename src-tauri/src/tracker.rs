//! Lokales Spielzeit-Tracking. Ein Spiel gilt als laufend, solange ein Prozess aus seinem
//! Installationsordner läuft. Sitzungen landen als JSON Lines in
//! %APPDATA%\<identifier>\playtime\sessions.jsonl. Läuft nur, solange Vertex läuft.

use std::collections::{HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::{AppHandle, Emitter, Manager};

use crate::perf::{self, Acc, Hist, Perf};
use crate::scanner::Game;

const TICK: Duration = Duration::from_secs(10);
/// Kürzere Sitzungen (Launcher-Checks, Abstürze beim Start) werden nicht gespeichert.
const MIN_SESSION_SECS: i64 = 60;
/// Spieleliste alle 10 Minuten neu einlesen (neu installierte Spiele).
const RESCAN_TICKS: u32 = 60;
pub const CHANGED_EVENT: &str = "playtime-changed";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub game_id: String,
    pub title: String,
    /// Unix-Sekunden.
    pub start: i64,
    pub end: i64,
    /// Läuft gerade noch (nur in Antworten, nie gespeichert).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub live: bool,
    /// FPS, CPU und Arbeitsspeicher der Sitzung; fehlt bei älteren Sitzungen und bei ausgeschaltetem Tracking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<Perf>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Running {
    title: String,
    start: i64,
    last_seen: i64,
    /// Laufende Leistungssummen; älteren `running.json` fehlt das Feld.
    #[serde(default)]
    perf: Acc,
    /// Verteilung der Bildzeiten, nur im Speicher (für "1 % low"); nach einem Absturz weg.
    #[serde(skip)]
    hist: Hist,
}

impl Running {
    fn summary(&self) -> Option<Perf> {
        self.perf.summary(&self.hist)
    }
}

/// Ein laufender Prozess aus der Prozessliste.
struct Proc {
    pid: u32,
    exe: String,
    /// CPU-Last in Prozent eines Kerns (kann über 100 liegen).
    cpu: f32,
    mem_bytes: u64,
}

struct Watched {
    id: String,
    title: String,
    /// Kleingeschrieben, mit abschließendem "\" (kein Treffer auf "Portal" bei "Portal 2").
    dir: String,
}

#[derive(Default)]
struct State {
    enabled: bool,
    /// FPS, CPU und RAM pro Sitzung mitschreiben.
    perf: bool,
    games: Vec<Watched>,
    running: HashMap<String, Running>,
}

#[derive(Default)]
pub struct Tracker(Mutex<State>);

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn data_dir(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?.join("playtime");
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

pub fn data_dir_path(app: &AppHandle) -> Option<PathBuf> {
    data_dir(app)
}

fn append(app: &AppHandle, sessions: &[Session]) {
    let Some(dir) = data_dir(app) else { return };
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(dir.join("sessions.jsonl")) else {
        return;
    };
    for s in sessions.iter().filter(|s| s.end - s.start >= MIN_SESSION_SECS) {
        if let Ok(line) = serde_json::to_string(s) {
            let _ = writeln!(file, "{line}");
        }
    }
}

/// Laufende Sitzungen sichern, damit ein Absturz oder Beenden höchstens einen Tick kostet.
fn save_running(app: &AppHandle, running: &HashMap<String, Running>) {
    let Some(dir) = data_dir(app) else { return };
    let path = dir.join("running.json");
    if running.is_empty() {
        let _ = fs::remove_file(path);
    } else if let Ok(json) = serde_json::to_string(running) {
        let _ = fs::write(path, json);
    }
}

/// Offene Sitzungen vom letzten Lauf mit ihrem letzten Lebenszeichen abschließen.
fn recover(app: &AppHandle) {
    let Some(dir) = data_dir(app) else { return };
    let path = dir.join("running.json");
    let Ok(src) = fs::read_to_string(&path) else { return };
    if let Ok(map) = serde_json::from_str::<HashMap<String, Running>>(&src) {
        let sessions: Vec<Session> = map
            .into_iter()
            .map(|(id, r)| {
                let perf = r.summary();
                Session { game_id: id, title: r.title, start: r.start, end: r.last_seen, live: false, perf }
            })
            .collect();
        append(app, &sessions);
    }
    let _ = fs::remove_file(path);
}

fn watch_list(games: &[Game]) -> Vec<Watched> {
    games
        .iter()
        // Nur Spiele: Wallpaper Engine & Co. laufen dauerhaft und sind kein Spielen.
        .filter(|g| g.installed && g.install_dir.len() > 3)
        .filter(|g| g.kind.as_deref().is_none_or(|k| k == "game"))
        .map(|g| {
            let mut dir = g.install_dir.replace('/', "\\").to_lowercase();
            if !dir.ends_with('\\') {
                dir.push('\\');
            }
            Watched { id: g.id.clone(), title: g.title.clone(), dir }
        })
        .collect()
}

/// Liegt die .exe im (kleingeschriebenen, mit "\\" endenden) Ordner `dir`?
fn in_dir(exe: &str, dir: &str) -> bool {
    exe.replace('/', "\\").to_lowercase().starts_with(dir)
}

/// IDs der Spiele, aus deren Installationsordner gerade ein Prozess läuft.
fn running_games(games: &[Watched], exes: &[String]) -> HashSet<String> {
    let exes: Vec<String> = exes.iter().map(|e| e.replace('/', "\\").to_lowercase()).collect();
    games
        .iter()
        .filter(|g| exes.iter().any(|e| e.starts_with(&g.dir)))
        .map(|g| g.id.clone())
        .collect()
}

impl Tracker {
    pub fn set_games(&self, games: &[Game]) {
        let watched = watch_list(games);
        self.0.lock().unwrap_or_else(|e| e.into_inner()).games = watched;
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).enabled = enabled;
    }

    pub fn set_perf(&self, on: bool) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).perf = on;
    }

    /// Gespeicherte Sitzungen plus die gerade laufenden (live).
    pub fn sessions(&self, app: &AppHandle) -> Vec<Session> {
        let mut out: Vec<Session> = data_dir(app)
            .and_then(|d| fs::read_to_string(d.join("sessions.jsonl")).ok())
            .map(|src| src.lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
            .unwrap_or_default();
        let t = now();
        let state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        out.extend(state.running.iter().map(|(id, r)| Session {
            game_id: id.clone(),
            title: r.title.clone(),
            start: r.start,
            end: t,
            live: true,
            perf: r.summary(),
        }));
        out
    }

    /// Ein Durchlauf: laufende Spiele erkennen, Sitzungen starten oder abschließen.
    fn tick(&self, app: &AppHandle, sys: &mut System) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let t = now();
        let mut changed = false;

        let (active, procs): (HashSet<String>, Vec<Proc>) = if state.enabled && !state.games.is_empty() {
            sys.refresh_processes_specifics(
                ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet).with_cpu().with_memory(),
            );
            let procs: Vec<Proc> = sys
                .processes()
                .iter()
                .filter_map(|(pid, p)| {
                    let exe = p.exe()?.to_string_lossy().into_owned();
                    Some(Proc { pid: pid.as_u32(), exe, cpu: p.cpu_usage(), mem_bytes: p.memory() })
                })
                .collect();
            let exes: Vec<String> = procs.iter().map(|p| p.exe.clone()).collect();
            (running_games(&state.games, &exes), procs)
        } else {
            (HashSet::new(), Vec::new())
        };

        // FPS-Erfassung nur, solange ein Spiel läuft.
        perf::want_fps(state.enabled && state.perf && !active.is_empty());

        // Beendete Sitzungen speichern.
        let ended: Vec<String> = state.running.keys().filter(|id| !active.contains(*id)).cloned().collect();
        if !ended.is_empty() {
            let sessions: Vec<Session> = ended
                .iter()
                .filter_map(|id| state.running.remove(id).map(|r| (id, r)))
                .map(|(id, r)| {
                    let perf = r.summary();
                    Session { game_id: id.clone(), title: r.title, start: r.start, end: t, live: false, perf }
                })
                .collect();
            append(app, &sessions);
            changed = true;
        }

        // Neue und weiterlaufende Sitzungen.
        let State { games, running, perf: perf_on, .. } = &mut *state;
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f32;
        for id in &active {
            match running.get_mut(id) {
                Some(r) => {
                    r.last_seen = t;
                    // Beim ersten Durchlauf hat sysinfo noch keine CPU-Last: erst ab dem zweiten messen.
                    if *perf_on && let Some(g) = games.iter().find(|g| &g.id == id) {
                        let mine: Vec<&Proc> = procs.iter().filter(|p| in_dir(&p.exe, &g.dir)).collect();
                        let cpu = mine.iter().map(|p| p.cpu).sum::<f32>() / cores;
                        let ram_mb = mine.iter().map(|p| p.mem_bytes).sum::<u64>() as f64 / (1024.0 * 1024.0);
                        r.perf.add_sample(cpu, ram_mb);
                        let pids: Vec<u32> = mine.iter().map(|p| p.pid).collect();
                        if let Some(f) = perf::take_frames(&pids) {
                            r.perf.add_frames(&f, &mut r.hist);
                        }
                        changed = true;
                    }
                }
                None => {
                    let title = games.iter().find(|g| &g.id == id).map(|g| g.title.clone()).unwrap_or_default();
                    running.insert(
                        id.clone(),
                        Running { title, start: t, last_seen: t, perf: Acc::default(), hist: Hist::default() },
                    );
                    changed = true;
                }
            }
        }

        save_running(app, &state.running);
        drop(state);
        if changed {
            let _ = app.emit(CHANGED_EVENT, ());
        }
    }
}

/// Startet den Hintergrund-Thread. `enabled` kommt aus den Einstellungen.
pub fn start(app: AppHandle, enabled: bool, perf_on: bool) {
    recover(&app);
    perf::cleanup();
    app.state::<Tracker>().set_enabled(enabled);
    app.state::<Tracker>().set_perf(perf_on);
    thread::spawn(move || {
        let mut sys = System::new().ok();
        let mut ticks = 0u32;
        loop {
            let tracker = app.state::<Tracker>();
            if ticks % RESCAN_TICKS == 0 {
                tracker.set_games(&crate::custom::scan_all(&app));
            }
            if let Some(sys) = sys.as_mut() {
                tracker.tick(&app, sys);
            } else {
                sys = System::new().ok();
            }
            ticks = ticks.wrapping_add(1);
            thread::sleep(TICK);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::Store;

    fn game(id: &str, dir: &str, kind: Option<&str>) -> Game {
        Game {
            id: id.into(),
            title: id.into(),
            store: Store::Steam,
            install_dir: dir.into(),
            size_bytes: None,
            last_played: None,
            playtime_minutes: None,
            installed: true,
            cover: None,
            header: None,
            hero: None,
            logo: None,
            icon: None,
            kind: kind.map(Into::into),
        }
    }

    #[test]
    fn matches_exe_inside_install_dir_only() {
        let games = watch_list(&[
            game("portal", r"C:\Games\Portal", Some("game")),
            game("portal2", r"C:\Games\Portal 2", Some("game")),
        ]);
        let exes = vec![r"c:\games\portal 2\portal2.exe".to_string()];
        let running = running_games(&games, &exes);
        assert!(running.contains("portal2"));
        assert!(!running.contains("portal"), "prefix of another folder must not match");
    }

    #[test]
    fn ignores_applications_and_uninstalled() {
        let mut uninstalled = game("u", r"C:\Games\U", Some("game"));
        uninstalled.installed = false;
        let games = watch_list(&[
            game("wallpaper", r"C:\Steam\common\wallpaper_engine", Some("application")),
            game("epic", r"D:\Epic\Fortnite", None),
            uninstalled,
        ]);
        let ids: Vec<&str> = games.iter().map(|g| g.id.as_str()).collect();
        assert_eq!(ids, ["epic"]);
    }
}
