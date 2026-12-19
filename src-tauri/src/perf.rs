//! Leistungsdaten pro Spielsitzung: FPS, CPU und Arbeitsspeicher.
//!
//! CPU und Arbeitsspeicher kommen aus der Prozessliste und gehen immer.
//!
//! FPS gibt es nirgends fertig: Windows meldet jeden `Present`-Aufruf eines Spiels (= ein fertiges Bild)
//! als ETW-Ereignis (Microsoft-Windows-DXGI für DirectX 10/11/12, Microsoft-Windows-D3D9 für DirectX 9).
//! Genau so arbeitet auch PresentMon. Eine ETW-Sitzung darf Windows nur Administratoren und Mitgliedern
//! der Gruppe "Performance Log Users" geben; sonst bleibt FPS leer, der Rest funktioniert weiter.
//! Vulkan- und OpenGL-Spiele, die nicht über DXGI präsentieren, liefern keine Bilder.

use std::collections::HashMap;
use std::mem::size_of;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_SUCCESS};
use windows_sys::Win32::System::Diagnostics::Etw::{
    CONTROLTRACE_HANDLE, ControlTraceW, EVENT_CONTROL_CODE_ENABLE_PROVIDER, EVENT_RECORD, EVENT_TRACE_CONTROL_STOP,
    EVENT_TRACE_LOGFILEW, EVENT_TRACE_PROPERTIES, EVENT_TRACE_REAL_TIME_MODE, EnableTraceEx2, OpenTraceW,
    PROCESS_TRACE_MODE_EVENT_RECORD, PROCESS_TRACE_MODE_RAW_TIMESTAMP, PROCESS_TRACE_MODE_REAL_TIME, ProcessTrace,
    StartTraceW, TRACE_LEVEL_VERBOSE, WNODE_FLAG_TRACED_GUID, CloseTrace,
};
use windows_sys::Win32::System::Performance::QueryPerformanceFrequency;
use windows_sys::core::GUID;

// ---------------------------------------------------------------------------------------------
// Statistik (rein rechnerisch, ohne Windows)
// ---------------------------------------------------------------------------------------------

/// Breite eines Histogramm-Eimers für Bildzeiten.
const BUCKET_MS: f64 = 0.5;
/// Bildzeiten bis 1 s; länger gilt als Pause (Ladebildschirm, Menü) und zählt nicht.
const BUCKETS: usize = 2000;
const MAX_FRAME_SECS: f64 = BUCKETS as f64 * BUCKET_MS / 1000.0;
/// Erst ab so vielen Bildern und Sekunden sind FPS-Werte aussagekräftig.
const MIN_FRAMES: u64 = 120;
const MIN_FRAME_SECS: f64 = 10.0;

/// Bildzeiten-Verteilung: wie viele Bilder wie lange gedauert haben.
#[derive(Clone, Default)]
pub struct Hist(Vec<u32>);

impl Hist {
    fn add(&mut self, dt: f64) {
        if self.0.is_empty() {
            self.0 = vec![0; BUCKETS];
        }
        let i = ((dt * 1000.0 / BUCKET_MS) as usize).min(BUCKETS - 1);
        self.0[i] += 1;
    }

    pub fn merge(&mut self, other: &Hist) {
        if other.0.is_empty() {
            return;
        }
        if self.0.is_empty() {
            self.0 = vec![0; BUCKETS];
        }
        for (a, b) in self.0.iter_mut().zip(&other.0) {
            *a += b;
        }
    }

    fn total(&self) -> u64 {
        self.0.iter().map(|&n| n as u64).sum()
    }

    /// FPS, die 99 % aller Bilder erreichen ("1 % low"): Kehrwert der 99.-Perzentil-Bildzeit.
    fn low1_fps(&self) -> Option<f32> {
        let total = self.total();
        if total < MIN_FRAMES {
            return None;
        }
        let slowest = (total as f64 * 0.01).ceil().max(1.0) as u64;
        let mut seen = 0u64;
        for (i, &n) in self.0.iter().enumerate().rev() {
            seen += n as u64;
            if seen >= slowest {
                let secs = (i as f64 + 0.5) * BUCKET_MS / 1000.0;
                return Some((1.0 / secs) as f32);
            }
        }
        None
    }
}

/// Zusammengefasste Leistung einer Sitzung, so wie sie gespeichert und angezeigt wird.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Perf {
    /// Durchschnittliche Bilder pro Sekunde; fehlt, wenn Windows keine FPS-Daten lieferte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_fps: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low1_fps: Option<f32>,
    /// Anteil an der gesamten CPU in Prozent.
    pub avg_cpu: f32,
    pub avg_ram_mb: u32,
    pub peak_ram_mb: u32,
}

/// Laufende Summen einer Sitzung. Bleiben in `running.json`, damit ein Absturz nichts verliert.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Acc {
    samples: u32,
    cpu_sum: f64,
    ram_sum_mb: f64,
    ram_peak_mb: f64,
    frames: u64,
    frame_secs: f64,
}

impl Acc {
    pub fn add_sample(&mut self, cpu_percent: f32, ram_mb: f64) {
        self.samples += 1;
        self.cpu_sum += cpu_percent as f64;
        self.ram_sum_mb += ram_mb;
        self.ram_peak_mb = self.ram_peak_mb.max(ram_mb);
    }

    pub fn add_frames(&mut self, f: &Frames, hist: &mut Hist) {
        self.frames += f.count;
        self.frame_secs += f.secs;
        hist.merge(&f.hist);
    }

    /// `None`, solange noch kein Messwert da ist. `hist` darf leer sein (nach einem Absturz verloren).
    pub fn summary(&self, hist: &Hist) -> Option<Perf> {
        if self.samples == 0 {
            return None;
        }
        let have_fps = self.frames >= MIN_FRAMES && self.frame_secs >= MIN_FRAME_SECS;
        Some(Perf {
            avg_fps: have_fps.then(|| (self.frames as f64 / self.frame_secs) as f32),
            low1_fps: if have_fps { hist.low1_fps() } else { None },
            avg_cpu: (self.cpu_sum / self.samples as f64) as f32,
            avg_ram_mb: (self.ram_sum_mb / self.samples as f64).round() as u32,
            peak_ram_mb: self.ram_peak_mb.round() as u32,
        })
    }
}

/// Bilder, die seit der letzten Abfrage für einen Prozess gezählt wurden.
#[derive(Default)]
pub struct Frames {
    pub count: u64,
    pub secs: f64,
    hist: Hist,
}

#[derive(Default)]
struct Pid {
    /// Zeitstempel (QPC-Ticks) des letzten Bildes.
    last: i64,
    frames: Frames,
}

static FRAMES: Mutex<Option<HashMap<u32, Pid>>> = Mutex::new(None);
static QPC_FREQ: AtomicI64 = AtomicI64::new(0);

fn record(pid: u32, ts: i64) {
    let freq = QPC_FREQ.load(Ordering::Relaxed);
    if freq <= 0 {
        return;
    }
    let mut guard = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
    let p = guard.get_or_insert_with(HashMap::new).entry(pid).or_default();
    if p.last != 0 {
        let dt = (ts - p.last) as f64 / freq as f64;
        if dt > 0.0 && dt < MAX_FRAME_SECS {
            p.frames.count += 1;
            p.frames.secs += dt;
            p.frames.hist.add(dt);
        }
    }
    p.last = ts;
}

/// Holt die seit dem letzten Aufruf gezählten Bilder des Spielprozesses unter `pids`, der am meisten
/// Bilder erzeugt hat (das Spielfenster; Launcher und Overlays zeigen deutlich weniger oder gar nichts).
pub fn take_frames(pids: &[u32]) -> Option<Frames> {
    let mut guard = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.as_mut()?;
    let best = pids.iter().copied().filter_map(|p| map.get(&p).map(|e| (p, e.frames.count))).max_by_key(|&(_, n)| n)?;
    // Alle Zähler zurücksetzen, `last` bleibt, damit das erste Bild des nächsten Abschnitts zählt.
    let taken = map.get_mut(&best.0).map(|e| std::mem::take(&mut e.frames));
    for e in map.values_mut() {
        e.frames = Frames::default();
    }
    // Prozesse, die schon lange keine Bilder mehr zeigen, nicht ewig mitschleppen.
    if map.len() > 256 {
        map.clear();
    }
    taken.filter(|f| f.count > 0)
}

// ---------------------------------------------------------------------------------------------
// ETW-Sitzung
// ---------------------------------------------------------------------------------------------

const SESSION_NAME: &str = "VertexFrameTrace";
/// Microsoft-Windows-DXGI, Ereignis 42 = Present_Start.
const DXGI: GUID = GUID { data1: 0xCA11C036, data2: 0x0102, data3: 0x4A2D, data4: [0xA6, 0xAD, 0xF0, 0x3C, 0xFE, 0xD5, 0xD3, 0xC9] };
const DXGI_PRESENT_START: u16 = 42;
/// Microsoft-Windows-D3D9, Ereignis 1 = Present_Start.
const D3D9: GUID = GUID { data1: 0x783ACA0A, data2: 0x790E, data3: 0x4D7F, data4: [0x84, 0x51, 0xAA, 0x85, 0x05, 0x11, 0xC6, 0xB9] };
const D3D9_PRESENT_START: u16 = 1;

fn same(a: &GUID, b: &GUID) -> bool {
    a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4
}

unsafe extern "system" fn on_event(rec: *mut EVENT_RECORD) {
    let h = unsafe { &(*rec).EventHeader };
    let id = h.EventDescriptor.Id;
    if (same(&h.ProviderId, &DXGI) && id == DXGI_PRESENT_START) || (same(&h.ProviderId, &D3D9) && id == D3D9_PRESENT_START) {
        record(h.ProcessId, h.TimeStamp);
    }
}

/// Warum keine ETW-Sitzung zustande kam.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StartError {
    /// Kein Administrator und nicht in "Performance Log Users".
    Denied,
    Other(u32),
}

struct Running {
    handle: CONTROLTRACE_HANDLE,
    consumer: JoinHandle<()>,
}

static SESSION: Mutex<Option<Running>> = Mutex::new(None);
/// Zeitpunkt des letzten fehlgeschlagenen Starts; nicht jede 10 s neu versuchen.
static LAST_FAIL: Mutex<Option<(Instant, StartError)>> = Mutex::new(None);
static RETRY_AFTER: Duration = Duration::from_secs(120);
static WANTED: AtomicBool = AtomicBool::new(false);

fn name_wide() -> Vec<u16> {
    SESSION_NAME.encode_utf16().chain(Some(0)).collect()
}

/// Speicher für EVENT_TRACE_PROPERTIES samt angehängtem Sitzungsnamen (muss 8-Byte-ausgerichtet sein).
fn properties() -> Vec<u64> {
    let name_bytes = (SESSION_NAME.len() + 1) * 2;
    let total = size_of::<EVENT_TRACE_PROPERTIES>() + name_bytes + 1024;
    let mut buf = vec![0u64; total.div_ceil(8)];
    let p = buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES;
    unsafe {
        (*p).Wnode.BufferSize = (buf.len() * 8) as u32;
        (*p).Wnode.Flags = WNODE_FLAG_TRACED_GUID;
        // 1 = Zeitstempel als QPC-Ticks (genau genug für Bildzeiten, anders als die 15-ms-Systemuhr).
        (*p).Wnode.ClientContext = 1;
        (*p).LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
        (*p).FlushTimer = 1;
        (*p).LoggerNameOffset = size_of::<EVENT_TRACE_PROPERTIES>() as u32;
    }
    buf
}

/// Eine übrig gebliebene Sitzung (z. B. nach einem Absturz) beenden.
fn stop_by_name() {
    let mut props = properties();
    let name = name_wide();
    unsafe {
        ControlTraceW(
            CONTROLTRACE_HANDLE::default(),
            name.as_ptr(),
            props.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES,
            EVENT_TRACE_CONTROL_STOP,
        );
    }
}

fn start_session() -> Result<(), StartError> {
    let mut slot = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_some() {
        return Ok(());
    }
    let mut freq = 0i64;
    unsafe { QueryPerformanceFrequency(&mut freq) };
    QPC_FREQ.store(freq, Ordering::Relaxed);

    let name = name_wide();
    let mut handle = CONTROLTRACE_HANDLE::default();
    let mut props = properties();
    let mut err = unsafe { StartTraceW(&mut handle, name.as_ptr(), props.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES) };
    if err == ERROR_ALREADY_EXISTS {
        stop_by_name();
        props = properties();
        err = unsafe { StartTraceW(&mut handle, name.as_ptr(), props.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES) };
    }
    match err {
        ERROR_SUCCESS => {}
        ERROR_ACCESS_DENIED => return Err(StartError::Denied),
        e => return Err(StartError::Other(e)),
    }

    for guid in [&DXGI, &D3D9] {
        let e = unsafe {
            EnableTraceEx2(handle, guid, EVENT_CONTROL_CODE_ENABLE_PROVIDER, TRACE_LEVEL_VERBOSE as u8, 0, 0, 0, std::ptr::null())
        };
        if e != ERROR_SUCCESS {
            end_session(handle);
            return Err(StartError::Other(e));
        }
    }

    let consumer = thread::spawn(|| {
        let mut name = name_wide();
        let mut log: EVENT_TRACE_LOGFILEW = unsafe { std::mem::zeroed() };
        log.LoggerName = name.as_mut_ptr();
        log.Anonymous1.ProcessTraceMode =
            PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD | PROCESS_TRACE_MODE_RAW_TIMESTAMP;
        log.Anonymous2.EventRecordCallback = Some(on_event);
        let trace = unsafe { OpenTraceW(&mut log) };
        if trace.Value == u64::MAX {
            return;
        }
        // Blockiert, bis die Sitzung beendet wird.
        unsafe {
            ProcessTrace(&trace, 1, std::ptr::null(), std::ptr::null());
            CloseTrace(trace);
        }
    });
    *slot = Some(Running { handle, consumer });
    Ok(())
}

fn end_session(handle: CONTROLTRACE_HANDLE) {
    let mut props = properties();
    unsafe {
        ControlTraceW(handle, std::ptr::null(), props.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES, EVENT_TRACE_CONTROL_STOP);
    }
}

fn stop_session() {
    let running = SESSION.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(r) = running {
        end_session(r.handle);
        let _ = r.consumer.join();
    }
    *FRAMES.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// Hält die FPS-Erfassung passend zum Bedarf: nur während ein Spiel läuft und Leistungsdaten an sind.
/// Wird vom Tracker alle paar Sekunden aufgerufen und ist dann billig.
pub fn want_fps(want: bool) {
    WANTED.store(want, Ordering::Relaxed);
    if !want {
        stop_session();
        return;
    }
    if SESSION.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
        return;
    }
    {
        let fail = LAST_FAIL.lock().unwrap_or_else(|e| e.into_inner());
        if fail.is_some_and(|(t, _)| t.elapsed() < RETRY_AFTER) {
            return;
        }
    }
    let result = start_session();
    *LAST_FAIL.lock().unwrap_or_else(|e| e.into_inner()) = result.err().map(|e| (Instant::now(), e));
}

/// Kann Vertex FPS erfassen? Probiert eine ETW-Sitzung kurz aus (für die Einstellungen).
pub fn fps_available() -> bool {
    if SESSION.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
        return true;
    }
    match start_session() {
        Ok(()) => {
            // Nur zur Probe gestartet: wieder schließen, außer ein Spiel braucht sie gerade.
            if !WANTED.load(Ordering::Relaxed) {
                stop_session();
            }
            true
        }
        Err(_) => false,
    }
}

/// Beim Programmstart: Reste einer abgestürzten Sitzung wegräumen (schlägt ohne Rechte still fehl).
pub fn cleanup() {
    stop_by_name();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(h: &mut Hist, n: usize, ms: f64) {
        for _ in 0..n {
            h.add(ms / 1000.0);
        }
    }

    #[test]
    fn low1_is_the_99th_percentile_frame_time() {
        let mut h = Hist::default();
        feed(&mut h, 990, 10.0); // 100 FPS
        feed(&mut h, 10, 40.0); // 1 % Ruckler mit 25 FPS
        let low = h.low1_fps().unwrap();
        assert!((24.0..26.0).contains(&low), "got {low}");
    }

    #[test]
    fn steady_frames_have_equal_avg_and_low() {
        let mut h = Hist::default();
        feed(&mut h, 600, 16.5);
        let low = h.low1_fps().unwrap();
        assert!((59.0..61.5).contains(&low), "got {low}");
    }

    #[test]
    fn too_few_frames_give_no_fps() {
        let mut acc = Acc::default();
        let mut hist = Hist::default();
        acc.add_sample(10.0, 500.0);
        let mut f = Frames::default();
        f.count = 50;
        f.secs = 1.0;
        acc.add_frames(&f, &mut hist);
        let p = acc.summary(&hist).unwrap();
        assert_eq!(p.avg_fps, None);
        assert_eq!(p.low1_fps, None);
    }

    #[test]
    fn summary_averages_samples_and_keeps_the_peak() {
        let mut acc = Acc::default();
        let mut hist = Hist::default();
        acc.add_sample(10.0, 1000.0);
        acc.add_sample(30.0, 3000.0);
        let mut f = Frames::default();
        for _ in 0..1200 {
            hist.add(1.0 / 120.0);
        }
        f.count = 1200;
        f.secs = 10.0;
        acc.add_frames(&f, &mut Hist::default());
        let p = acc.summary(&hist).unwrap();
        assert_eq!(p.avg_fps.map(|v| v.round()), Some(120.0));
        assert_eq!(p.avg_cpu.round(), 20.0);
        assert_eq!((p.avg_ram_mb, p.peak_ram_mb), (2000, 3000));
    }

    #[test]
    fn no_samples_no_summary() {
        assert!(Acc::default().summary(&Hist::default()).is_none());
    }

    #[test]
    fn counts_frames_per_pid_and_ignores_pauses() {
        QPC_FREQ.store(1000, Ordering::Relaxed); // 1 Tick = 1 ms
        *FRAMES.lock().unwrap() = None;
        for i in 0..11 {
            record(4242, 1 + i * 10); // 10-ms-Abstände
        }
        record(4242, 1 + 100 + 5000); // 5 s Pause: zählt nicht
        record(777, 1);
        record(777, 21);
        let f = take_frames(&[4242, 777]).unwrap();
        assert_eq!(f.count, 10);
        assert!((f.secs - 0.1).abs() < 1e-9);
        assert!(take_frames(&[4242]).is_none(), "counters are reset after taking");
    }

    /// Echte ETW-Sitzung: braucht Administratorrechte. `cargo test -- --ignored --nocapture etw`
    #[test]
    #[ignore]
    fn etw_session_starts_and_stops() {
        match start_session() {
            Ok(()) => {
                println!("ETW session started; collecting for 5 s, run something that renders (a video, a browser tab)…");
                thread::sleep(Duration::from_secs(5));
                let pids: Vec<u32> = FRAMES.lock().unwrap().as_ref().map(|m| m.keys().copied().collect()).unwrap_or_default();
                println!("processes presenting frames: {pids:?}");
                stop_session();
            }
            Err(e) => println!("could not start ETW session: {e:?}"),
        }
    }
}
