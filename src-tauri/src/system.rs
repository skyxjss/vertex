//! Hardware-Infos (einmalig) und Live-Auslastung (CPU, RAM) für den System-Tab.

use std::sync::Mutex;

use serde::Serialize;
use sysinfo::{DiskKind, Disks, System};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub os: String,
    pub hostname: String,
    pub uptime_secs: u64,
    pub cpu: String,
    pub cores: usize,
    pub threads: usize,
    pub memory_bytes: u64,
    pub gpus: Vec<Gpu>,
    pub disks: Vec<Disk>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: String,
    pub vram_bytes: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    pub name: String,
    pub mount: String,
    pub kind: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub cpu_percent: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
}

pub fn info() -> SystemInfo {
    let mut sys = System::new().ok();
    if let Some(s) = sys.as_mut() {
        s.refresh_cpu_all();
        s.refresh_memory();
    }
    let cpus = sys.as_ref().map(|s| s.cpus()).unwrap_or_default();

    let disks = Disks::new_with_refreshed_list()
        .map(|list| {
            list.iter()
                .filter(|d| d.total_space() > 0)
                .map(|d| Disk {
                    name: d.name().to_string_lossy().into_owned(),
                    mount: d.mount_point().to_string_lossy().into_owned(),
                    kind: match d.kind() {
                        DiskKind::SSD => "SSD".into(),
                        DiskKind::HDD => "HDD".into(),
                        DiskKind::Unknown(_) => String::new(),
                    },
                    total_bytes: d.total_space(),
                    free_bytes: d.available_space(),
                })
                .collect()
        })
        .unwrap_or_default();

    SystemInfo {
        os: System::long_os_version()
            .or_else(|_| System::name())
            .unwrap_or_default(),
        hostname: System::host_name().unwrap_or_default(),
        uptime_secs: System::uptime().unwrap_or(0),
        cpu: cpus.first().map(|c| c.brand().trim().to_string()).unwrap_or_default(),
        cores: System::physical_core_count().unwrap_or(0),
        threads: cpus.len(),
        memory_bytes: sys.as_ref().map(|s| s.total_memory()).unwrap_or(0),
        gpus: gpus(),
        disks,
    }
}

/// Hält ein `System` zwischen den Abfragen: CPU-Last ergibt sich aus der Differenz zweier Messungen.
#[derive(Default)]
pub struct Monitor(Mutex<Option<System>>);

impl Monitor {
    pub fn usage(&self) -> Usage {
        let mut guard = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_none() {
            *guard = System::new().ok();
        }
        let Some(sys) = guard.as_mut() else {
            return Usage { cpu_percent: 0.0, memory_used_bytes: 0, memory_total_bytes: 0 };
        };
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        Usage {
            cpu_percent: sys.global_cpu_usage(),
            memory_used_bytes: sys.used_memory(),
            memory_total_bytes: sys.total_memory(),
        }
    }
}

/// Grafikkarten aus der Registry (Geräteklasse "Display").
#[cfg(windows)]
fn gpus() -> Vec<Gpu> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    const DISPLAY_CLASS: &str =
        r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let Ok(class) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(DISPLAY_CLASS) else {
        return Vec::new();
    };

    let mut out: Vec<Gpu> = Vec::new();
    for sub in class.enum_keys().flatten() {
        if !sub.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(key) = class.open_subkey(&sub) else { continue };
        let Ok(name) = key.get_value::<String, _>("DriverDesc") else { continue };
        // Virtuelle Adapter sind keine echte Hardware.
        let lower = name.to_lowercase();
        if ["basic display", "basic render", "remote", "virtual", "parsec"]
            .iter()
            .any(|v| lower.contains(v))
        {
            continue;
        }
        let vram = key
            .get_value::<u64, _>("HardwareInformation.qwMemorySize")
            .ok()
            .or_else(|| {
                // Ältere Treiber: 4-Byte-Wert (REG_BINARY oder REG_DWORD), max. 4 GB.
                let raw = key.get_raw_value("HardwareInformation.MemorySize").ok()?;
                let bytes: [u8; 4] = raw.bytes.get(..4)?.try_into().ok()?;
                Some(u32::from_le_bytes(bytes) as u64)
            })
            .filter(|&b| b > 0);
        if !out.iter().any(|g| g.name == name) {
            out.push(Gpu { name, vram_bytes: vram });
        }
    }
    out
}

#[cfg(not(windows))]
fn gpus() -> Vec<Gpu> {
    Vec::new()
}
