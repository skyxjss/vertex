//! Bildschirme auflisten und die Fenster eines gerade gestarteten Spiels auf den gewählten Bildschirm setzen.
//!
//! Das Spiel selbst entscheidet, wo es aufgeht. Vertex kann deshalb nur nachträglich eingreifen:
//! Nach dem Start wird kurz nach den Fenstern des Spiels gesucht und jedes, das auf einem anderen
//! Bildschirm liegt, verschoben. Das klappt bei Fenster-, Rahmenlos- und "Vollbild im Fenster"-Spielen.
//! Spiele im echten exklusiven Vollbild legen ihren Bildschirm über die Grafikkarte selbst fest.

use std::collections::HashSet;
use std::mem::size_of;
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::AppHandle;
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    DISPLAY_DEVICEW, EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
    MONITORINFO, MONITORINFOEXW, MonitorFromWindow,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, IsZoomed, SW_MAXIMIZE, SW_RESTORE, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos, ShowWindow,
    WS_EX_TOOLWINDOW,
};

use crate::{settings, stop};

/// Wie lange nach dem Start nach Spielfenstern gesucht wird (Steam und Launcher brauchen oft eine Weile).
const WATCH_FOR: Duration = Duration::from_secs(180);
/// Nach dem letzten verschobenen Fenster noch so lange weiter schauen (Splash-Screen, dann Hauptfenster).
const SETTLE: Duration = Duration::from_secs(25);
const POLL: Duration = Duration::from_millis(700);
/// Kleinere Fenster (Dialoge, Overlays) bleiben, wo sie sind.
const MIN_W: i32 = 320;
const MIN_H: i32 = 240;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Monitor {
    /// Gerätename, z. B. `\\.\DISPLAY2`; wird in den Einstellungen gespeichert.
    pub id: String,
    /// Nummer aus dem Gerätenamen (wie in den Windows-Anzeigeeinstellungen).
    pub number: u32,
    /// Modellname des Monitors, falls Windows ihn kennt.
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub primary: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}

impl Rect {
    fn from(r: RECT) -> Self {
        Self { l: r.left, t: r.top, r: r.right, b: r.bottom }
    }
    fn w(&self) -> i32 {
        self.r - self.l
    }
    fn h(&self) -> i32 {
        self.b - self.t
    }
}

/// Ein Bildschirm samt Arbeitsbereich (ohne Taskleiste).
#[derive(Clone, Copy, Debug)]
struct Area {
    full: Rect,
    work: Rect,
}

fn wide(buf: &[u16]) -> String {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

unsafe extern "system" fn collect(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> i32 {
    let out = unsafe { &mut *(data as *mut Vec<(HMONITOR, MONITORINFOEXW)>) };
    let mut info: MONITORINFOEXW = unsafe { std::mem::zeroed() };
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if unsafe { GetMonitorInfoW(h, &mut info as *mut MONITORINFOEXW as *mut MONITORINFO) } != 0 {
        out.push((h, info));
    }
    1
}

fn raw_monitors() -> Vec<(HMONITOR, MONITORINFOEXW)> {
    let mut out: Vec<(HMONITOR, MONITORINFOEXW)> = Vec::new();
    unsafe {
        EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(collect), &mut out as *mut _ as LPARAM);
    }
    out
}

/// Modellname eines Bildschirms ("DELL U2723QE"); bei Standardtreibern "Generic PnP Monitor".
fn model_name(device: &[u16]) -> String {
    let mut dd: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
    dd.cb = size_of::<DISPLAY_DEVICEW>() as u32;
    if unsafe { EnumDisplayDevicesW(device.as_ptr(), 0, &mut dd, 0) } != 0 { wide(&dd.DeviceString) } else { String::new() }
}

/// Alle angeschlossenen Bildschirme, Hauptbildschirm zuerst, dann von links nach rechts.
pub fn list() -> Vec<Monitor> {
    let mut out: Vec<Monitor> = raw_monitors()
        .into_iter()
        .map(|(_, info)| {
            let id = wide(&info.szDevice);
            let r = info.monitorInfo.rcMonitor;
            Monitor {
                number: id.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<String>().chars().rev().collect::<String>().parse().unwrap_or(0),
                name: model_name(&info.szDevice),
                x: r.left,
                y: r.top,
                width: r.right - r.left,
                height: r.bottom - r.top,
                primary: info.monitorInfo.dwFlags & 1 != 0,
                id,
            }
        })
        .collect();
    out.sort_by_key(|m| (!m.primary, m.x, m.y));
    out
}

fn area_of(info: &MONITORINFOEXW) -> Area {
    Area { full: Rect::from(info.monitorInfo.rcMonitor), work: Rect::from(info.monitorInfo.rcWork) }
}

fn find_area(device: &str) -> Option<(HMONITOR, Area)> {
    raw_monitors().into_iter().find(|(_, i)| wide(&i.szDevice) == device).map(|(h, i)| (h, area_of(&i)))
}

fn area_of_handle(h: HMONITOR) -> Option<Area> {
    let mut info: MONITORINFOEXW = unsafe { std::mem::zeroed() };
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    (unsafe { GetMonitorInfoW(h, &mut info as *mut MONITORINFOEXW as *mut MONITORINFO) } != 0).then(|| area_of(&info))
}

struct Search<'a> {
    pids: &'a HashSet<u32>,
    found: Vec<HWND>,
}

unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> i32 {
    let s = unsafe { &mut *(data as *mut Search) };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    if !s.pids.contains(&pid) || unsafe { IsWindowVisible(hwnd) } == 0 || unsafe { IsIconic(hwnd) } != 0 {
        return 1;
    }
    // Nur Hauptfenster: keine besessenen Fenster (Dialoge) und keine Werkzeugfenster (Overlays).
    if !unsafe { GetWindow(hwnd, GW_OWNER) }.is_null() || unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW != 0 {
        return 1;
    }
    s.found.push(hwnd);
    1
}

fn windows_of(pids: &HashSet<u32>) -> Vec<HWND> {
    let mut s = Search { pids, found: Vec::new() };
    unsafe {
        EnumWindows(Some(visit), &mut s as *mut _ as LPARAM);
    }
    s.found
}

/// Wohin ein Fenster mit Rechteck `win` soll, das vom Bildschirm `from` auf `to` wandert. Rein rechnerisch.
fn destination(win: Rect, from: Area, to: Area) -> Rect {
    let covers = |a: Rect| win.l <= a.l + 2 && win.t <= a.t + 2 && win.r >= a.r - 2 && win.b >= a.b - 2;
    if covers(from.full) {
        // Vollbild oder rahmenlos über den ganzen Bildschirm: auf den neuen in voller Größe.
        return to.full;
    }
    // Fenster: Größe behalten (höchstens so groß wie der Arbeitsbereich) und in dessen Mitte setzen.
    let w = win.w().min(to.work.w());
    let h = win.h().min(to.work.h());
    let l = to.work.l + (to.work.w() - w) / 2;
    let t = to.work.t + (to.work.h() - h) / 2;
    Rect { l, t, r: l + w, b: t + h }
}

/// Setzt alle passenden Fenster der Prozesse `pids` auf den Bildschirm `target`; schon behandelte (`done`)
/// werden übersprungen. Liefert, wie viele Fenster tatsächlich verschoben wurden.
fn place(pids: &HashSet<u32>, target: (HMONITOR, Area), done: &mut HashSet<isize>) -> usize {
    let mut moved = 0;
    for hwnd in windows_of(pids) {
        if done.contains(&(hwnd as isize)) {
            continue;
        }
        let mut r: RECT = unsafe { std::mem::zeroed() };
        if unsafe { GetWindowRect(hwnd, &mut r) } == 0 {
            continue;
        }
        let win = Rect::from(r);
        if win.w() < MIN_W || win.h() < MIN_H {
            continue;
        }
        done.insert(hwnd as isize);
        let current = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        if current == target.0 {
            continue;
        }
        let Some(from) = area_of_handle(current) else { continue };
        let maximized = unsafe { IsZoomed(hwnd) } != 0;
        let dest = destination(win, from, target.1);
        unsafe {
            if maximized {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetWindowPos(hwnd, std::ptr::null_mut(), dest.l, dest.t, dest.w(), dest.h(), SWP_NOZORDER | SWP_NOACTIVATE);
            if maximized {
                ShowWindow(hwnd, SW_MAXIMIZE);
            }
        }
        moved += 1;
    }
    moved
}

/// Nach dem Start eines Spiels: auf seine Fenster warten und sie auf den gewählten Bildschirm setzen.
/// Läuft im Hintergrund und endet von selbst. Ohne gewählten Bildschirm passiert nichts.
pub fn place_on_launch(app: AppHandle, id: String) {
    let device = settings::load(&app).game_monitor;
    if device.is_empty() {
        return;
    }
    let Ok(target) = stop::target_for(&app, &id) else { return };
    thread::spawn(move || {
        let started = Instant::now();
        let mut last_move: Option<Instant> = None;
        let mut done: HashSet<isize> = HashSet::new();
        let Ok(mut sys) = System::new() else { return };
        loop {
            thread::sleep(POLL);
            if started.elapsed() > WATCH_FOR || last_move.is_some_and(|t| t.elapsed() > SETTLE) {
                return;
            }
            // Bildschirm jedes Mal neu suchen: er kann zwischendurch an- oder abgesteckt werden.
            let Some(monitor) = find_area(&device) else { return };
            sys.refresh_processes_specifics(
                ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet),
            );
            let pids: HashSet<u32> = sys
                .processes()
                .iter()
                .filter(|(_, p)| p.exe().and_then(|e| e.to_str()).is_some_and(|e| stop::matches(&target, e)))
                .map(|(pid, _)| pid.as_u32())
                .collect();
            if pids.is_empty() {
                continue;
            }
            if place(&pids, monitor, &mut done) > 0 {
                last_move = Some(Instant::now());
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(l: i32, t: i32, r: i32, b: i32) -> Area {
        // Arbeitsbereich: unten 40 px Taskleiste.
        Area { full: Rect { l, t, r, b }, work: Rect { l, t, r, b: b - 40 } }
    }

    #[test]
    fn borderless_fullscreen_fills_the_target() {
        let a = area(0, 0, 1920, 1080);
        let b = area(-1920, 0, 0, 1080);
        let win = Rect { l: 0, t: 0, r: 1920, b: 1080 };
        assert_eq!(destination(win, a, b), b.full);
    }

    #[test]
    fn windowed_keeps_its_size_and_centers_in_the_work_area() {
        let a = area(0, 0, 1920, 1080);
        let b = area(1920, 0, 3840, 1080);
        let win = Rect { l: 100, t: 100, r: 1380, b: 820 };
        let d = destination(win, a, b);
        assert_eq!((d.w(), d.h()), (1280, 720));
        assert_eq!((d.l, d.t), (1920 + 320, 160));
    }

    #[test]
    fn oversized_windows_are_clamped_to_the_work_area() {
        let a = area(0, 0, 2560, 1440);
        let b = area(2560, 0, 4480, 1080);
        let win = Rect { l: 10, t: 10, r: 2500, b: 1400 };
        let d = destination(win, a, b);
        assert!(d.w() <= b.work.w() && d.h() <= b.work.h());
    }

    #[test]
    fn lists_at_least_one_monitor_with_a_primary_first() {
        let m = list();
        assert!(!m.is_empty());
        assert!(m[0].primary);
        assert!(m.iter().all(|m| m.width > 0 && m.id.starts_with(r"\\.\DISPLAY")));
    }

    /// Echter Ablauf: öffnet ein Fenster (charmap.exe), schiebt es auf jeden anderen Bildschirm und prüft die Position.
    /// `cargo test -- --ignored --nocapture display`
    #[test]
    #[ignore]
    fn moves_a_real_window_to_another_monitor() {
        use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
        // Wie die App selbst: pro Bildschirm DPI-bewusst, sonst rechnet Windows die Koordinaten um.
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

        let monitors = list();
        println!("monitors: {monitors:#?}");
        let mut child = std::process::Command::new(r"C:\Windows\System32\charmap.exe").spawn().unwrap();
        let pids: HashSet<u32> = [child.id()].into();
        let mut waited = 0;
        while windows_of(&pids).is_empty() && waited < 50 {
            thread::sleep(Duration::from_millis(200));
            waited += 1;
        }
        assert!(!windows_of(&pids).is_empty(), "no window appeared");

        for m in &monitors {
            let target = find_area(&m.id).unwrap();
            let mut done = HashSet::new();
            place(&pids, target, &mut done);
            let hwnd = windows_of(&pids)[0];
            let mut r: RECT = unsafe { std::mem::zeroed() };
            unsafe { GetWindowRect(hwnd, &mut r) };
            let c = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
            println!("{} -> window center {:?} (monitor {}x{} at {},{})", m.id, c, m.width, m.height, m.x, m.y);
            assert!(c.0 >= m.x && c.0 < m.x + m.width && c.1 >= m.y && c.1 < m.y + m.height, "window not on {}", m.id);
        }
        let _ = child.kill();
    }
}
