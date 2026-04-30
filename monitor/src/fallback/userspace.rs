// AUTARCH Sovereign — Userspace Monitor
// The universal, hardware-free monitoring backend.
// Works on all platforms (Windows, macOS, Linux) with zero kernel privileges.
// Article VII.3 — The monitor requires no elevated privileges.
// Zero-Trace: all events RAM-resident (Article II).

use crate::events::{MonitorEvent, MonitorEventKind};
use std::sync::{Arc, Mutex};

/// Userspace monitor — polls /proc (Linux) or uses platform APIs for
/// process and network monitoring without BPF.
pub struct UserspaceMonitor {
    events: Arc<Mutex<Vec<MonitorEvent>>>,
    active: bool,
}

impl UserspaceMonitor {
    pub fn new() -> Self {
        Self {
            events: Arc::new(Mutex::new(Vec::new())),
            active: true,
        }
    }

    /// Record an event (RAM only — Zero-Trace compliant).
    pub fn record(&self, event: MonitorEvent) {
        if let Ok(mut events) = self.events.lock() {
            events.push(event);
        }
    }

    /// Check for known Zero-Trace violations in a process's open file handles.
    ///
    /// - Linux:   reads `/proc/<pid>/fd` symlinks — exact open-file inspection.
    /// - Windows: scans `%TEMP%` and `%APPDATA%` for autarch-named log/tmp files.
    ///            Full per-pid handle enumeration requires unsafe WinAPI (forbidden, Article VIII).
    /// - macOS:   scans `/tmp` and `~/Library/Logs` for autarch-named log/tmp files.
    ///            Full per-pid inspection via proc_info requires unsafe (forbidden, Article VIII).
    ///
    /// All three paths return the same `MonitorEvent` shape — callers are platform-agnostic.
    pub fn check_process_files(&self, pid: u32) -> Vec<MonitorEvent> {
        let mut violations = Vec::new();

        #[cfg(target_os = "linux")]
        {
            let proc_fd = format!("/proc/{pid}/fd");
            if let Ok(entries) = std::fs::read_dir(&proc_fd) {
                for entry in entries.filter_map(|e| e.ok()) {
                    if let Ok(target) = std::fs::read_link(entry.path()) {
                        let path_str = target.to_string_lossy();
                        if path_str.contains(".log") || path_str.contains("/tmp/autarch") {
                            violations.push(MonitorEvent::new(
                                MonitorEventKind::FileOpen {
                                    path: path_str.to_string(),
                                    write: true,
                                },
                                Some(pid),
                                "Potential persistent log write detected",
                            ));
                        }
                    }
                }
            }
        }

        #[cfg(target_os = "windows")]
        {
            // Scan TEMP and APPDATA for autarch-named persistent artefacts.
            // We cannot enumerate another process's handles without unsafe WinAPI,
            // so we check the well-known directories where rogue writes would land.
            let scan_dirs: Vec<std::path::PathBuf> = [
                std::env::var("TEMP").ok(),
                std::env::var("TMP").ok(),
                std::env::var("APPDATA").ok(),
            ]
            .into_iter()
            .flatten()
            .map(std::path::PathBuf::from)
            .collect();

            for dir in &scan_dirs {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.filter_map(|e| e.ok()) {
                        let path = entry.path();
                        let name = path.to_string_lossy().to_lowercase();
                        if name.contains("autarch")
                            && (name.ends_with(".log") || name.ends_with(".tmp"))
                        {
                            violations.push(MonitorEvent::new(
                                MonitorEventKind::FileOpen {
                                    path: path.to_string_lossy().to_string(),
                                    write: true,
                                },
                                Some(pid),
                                "Windows: autarch persistent file detected in TEMP/APPDATA (Zero-Trace violation)",
                            ));
                        }
                    }
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            // Scan /tmp and ~/Library/Logs for autarch-named persistent artefacts.
            // proc_info / dtrace-based per-pid fd inspection requires unsafe — not permitted.
            let home_logs = std::env::var("HOME")
                .map(|h| std::path::PathBuf::from(h).join("Library").join("Logs"))
                .ok();

            let mut scan_dirs: Vec<std::path::PathBuf> =
                vec![std::path::PathBuf::from("/tmp")];
            if let Some(dir) = home_logs {
                scan_dirs.push(dir);
            }

            for dir in &scan_dirs {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.filter_map(|e| e.ok()) {
                        let path = entry.path();
                        let name = path.to_string_lossy().to_lowercase();
                        if name.contains("autarch")
                            && (name.ends_with(".log") || name.ends_with(".tmp"))
                        {
                            violations.push(MonitorEvent::new(
                                MonitorEventKind::FileOpen {
                                    path: path.to_string_lossy().to_string(),
                                    write: true,
                                },
                                Some(pid),
                                "macOS: autarch persistent file detected in /tmp or ~/Library/Logs (Zero-Trace violation)",
                            ));
                        }
                    }
                }
            }
        }

        violations
    }

    /// Drain all collected events (RAM-resident, cleared after read).
    pub fn drain_events(&self) -> Vec<MonitorEvent> {
        if let Ok(mut events) = self.events.lock() {
            std::mem::take(&mut *events)
        } else {
            Vec::new()
        }
    }

    pub fn is_active(&self) -> bool { self.active }
}

impl Default for UserspaceMonitor {
    fn default() -> Self { Self::new() }
}
