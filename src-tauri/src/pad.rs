//! Controller-Eingaben aus Rust (gilrs), weil die Gamepad-API der WebView2 in Desktop-Apps unzuverlässig ist.
//!
//! Ein Thread liest den Controller, an dem zuletzt eine Taste gedrückt wurde (es können mehrere
//! Eingabegeräte angeschlossen sein, z. B. ein Lenkrad neben dem Gamepad), und schickt bei jeder Änderung den Zustand
//! als Event "gamepad" ans Frontend: 17 Knöpfe im Standard-Layout (wie die Web-Gamepad-API) und den
//! linken Stick. Nur solange das Vertex-Fenster im Vordergrund ist: ein laufendes Spiel steuert Vertex nie.

use std::thread;
use std::time::Duration;

use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

pub const EVENT: &str = "gamepad";

#[derive(Serialize, Clone, PartialEq, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PadState {
    pub connected: bool,
    /// Name mit Hersteller-ID, z. B. "DualSense (054c)", damit das Frontend PlayStation-Symbole zeigen kann.
    pub name: String,
    /// Standard-Reihenfolge: A B X Y LB RB LT RT View Menu LS RS Hoch Runter Links Rechts Guide.
    pub buttons: [bool; 17],
    /// Linker Stick, x nach rechts und y nach unten positiv (wie im Browser).
    pub axes: [f32; 2],
}

const MAP: [(usize, Button); 17] = [
    (0, Button::South),
    (1, Button::East),
    (2, Button::West),
    (3, Button::North),
    (4, Button::LeftTrigger),
    (5, Button::RightTrigger),
    (6, Button::LeftTrigger2),
    (7, Button::RightTrigger2),
    (8, Button::Select),
    (9, Button::Start),
    (10, Button::LeftThumb),
    (11, Button::RightThumb),
    (12, Button::DPadUp),
    (13, Button::DPadDown),
    (14, Button::DPadLeft),
    (15, Button::DPadRight),
    (16, Button::Mode),
];

/// `active`: zuletzt benutzter Controller; ohne ihn der erste verbundene.
fn read(gilrs: &Gilrs, active: Option<GamepadId>) -> PadState {
    let pad = active
        .and_then(|id| gilrs.connected_gamepad(id))
        .or_else(|| gilrs.gamepads().map(|(_, g)| g).find(|g| g.is_connected()));
    let Some(pad) = pad else {
        return PadState::default();
    };
    let mut buttons = [false; 17];
    for (i, b) in MAP {
        buttons[i] = pad.is_pressed(b);
    }
    let name = match pad.vendor_id() {
        Some(v) => format!("{} ({v:04x})", pad.name()),
        None => pad.name().to_string(),
    };
    PadState {
        connected: true,
        name,
        buttons,
        // gilrs: y nach oben positiv; der Browser zählt nach unten.
        axes: [quantize(pad.value(Axis::LeftStickX)), quantize(-pad.value(Axis::LeftStickY))],
    }
}

/// Rauschen des Sticks schlucken: kleine Werte auf 0, Rest auf 0,1-Schritte, sonst käme ständig ein Event.
fn quantize(v: f32) -> f32 {
    if v.abs() < 0.2 {
        0.0
    } else {
        (v * 10.0).round() / 10.0
    }
}

/// Ist Vertex das Vordergrundfenster? Vergleicht mit Windows' Vordergrundfenster statt `is_focused()`:
/// der Tastaturfokus liegt im WebView-Unterfenster, `is_focused()` meldet dann teils `false`.
fn pressed(s: &PadState) -> Vec<usize> {
    (0..17).filter(|&i| s.buttons[i]).collect()
}

fn focused(app: &AppHandle) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, GetForegroundWindow, GA_ROOT};
    let Some(ours) = app.get_webview_window("main").and_then(|w| w.hwnd().ok()) else {
        return false;
    };
    let fg = unsafe { GetForegroundWindow() };
    if fg.is_null() {
        return false;
    }
    let root = unsafe { GetAncestor(fg, GA_ROOT) };
    let ours = ours.0 as isize;
    fg as isize == ours || root as isize == ours
}

/// Nur in Dev-Builds: Protokoll nach <App-Daten>/pad-debug.log, um Controller-Probleme zu finden.
pub fn log(app: &AppHandle, msg: &str) {
    if !cfg!(debug_assertions) {
        return;
    }
    use std::io::Write;
    let Ok(dir) = app.path().app_data_dir() else { return };
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("pad-debug.log")) {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let _ = writeln!(f, "{t} {msg}");
    }
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut gilrs = match Gilrs::new() {
            Ok(g) => g,
            Err(e) => {
                log(&app, &format!("gilrs init failed: {e}"));
                return;
            }
        };
        for (id, g) in gilrs.gamepads() {
            log(&app, &format!("pad #{id}: {} vendor={:?} product={:?}", g.name(), g.vendor_id(), g.product_id()));
        }
        let mut last = PadState::default();
        let mut active: Option<GamepadId> = None;
        let mut was_focused = None;
        loop {
            // Events abholen (aktualisiert gilrs' Zustand); ein Tastendruck macht den Controller zum aktiven.
            while let Some(ev) = gilrs.next_event() {
                if let EventType::ButtonPressed(b, _) = ev.event {
                    log(&app, &format!("press {b:?} on #{}", ev.id));
                    active = Some(ev.id);
                }
            }
            let mut now = read(&gilrs, active);
            let is_focused = focused(&app);
            if was_focused != Some(is_focused) {
                log(&app, &format!("focused={is_focused}"));
                was_focused = Some(is_focused);
            }
            if !is_focused {
                // Im Hintergrund alles "losgelassen" melden, damit nichts hängen bleibt.
                now.buttons = [false; 17];
                now.axes = [0.0, 0.0];
            }
            if now != last {
                let r = app.emit(EVENT, &now);
                log(&app, &format!("emit {:?} buttons={:?} axes={:?} -> {r:?}", now.name, pressed(&now), now.axes));
                last = now;
            }
            // Ohne Controller seltener nachsehen.
            thread::sleep(Duration::from_millis(if last.connected { 16 } else { 250 }));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stick_noise_is_ignored() {
        assert_eq!(quantize(0.12), 0.0);
        assert_eq!(quantize(-0.19), 0.0);
        assert_eq!(quantize(0.87), 0.9);
        assert_eq!(quantize(-1.0), -1.0);
    }

    #[test]
    fn gilrs_starts_on_this_machine() {
        let gilrs = Gilrs::new().expect("gilrs init");
        // Ohne angeschlossenen Controller einfach "nicht verbunden".
        let s = read(&gilrs, None);
        assert_eq!(s.connected, gilrs.gamepads().any(|(_, g)| g.is_connected()));
    }
}
