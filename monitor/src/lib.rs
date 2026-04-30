#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// AUTARCH Sovereign Monitor — Sovereign Telemetry Dashboard
//
// Zero hardware required. All process monitoring via /proc (Linux) or
// platform-native APIs (Windows/macOS), entirely in userspace.
//
// Article VII.3 — The monitor requires no elevated privileges or kernel features.
// Three Absolutes: Zero Cloud, Zero Trace, Zero Cost.
//
// BSM-C v7.0.0: Software-primary trust model. Userspace IS the sovereign path.
// SovereignEnclave<T> provides pure-software RAM isolation via Rust ownership + zeroize.

use zeroize::{Zeroize, Zeroizing};

pub mod dashboard;
pub mod ebpf;
pub mod error;
pub mod events;
pub mod fallback;
pub mod metrics;

// ── Re-exports ────────────────────────────────────────────────────────────────

pub use dashboard::Dashboard;
pub use error::MonitorError;
pub use events::{EventBus, MonitorEvent, MonitorEventKind};
pub use fallback::userspace::UserspaceMonitor;
pub use metrics::{DashboardSnapshot, HighwaySnapshot, KernelSnapshot, SdbpSnapshot};

// ── SovereignEnclave ─────────────────────────────────────────────────────────

/// BSM-C v7.0.0 — Software RAM enclave for sensitive in-memory values.
///
/// Replaces hardware eBPF kernel hooks as the isolation primitive.
/// Uses Rust's ownership model + `zeroize` to guarantee memory is
/// securely wiped when the enclave is dropped.
pub struct SovereignEnclave<T: Zeroize> {
    inner: Zeroizing<T>,
}

impl<T: Zeroize> SovereignEnclave<T> {
    /// Seal a value into the enclave — moved into zeroize-on-drop storage.
    pub fn seal(value: T) -> Self {
        Self { inner: Zeroizing::new(value) }
    }

    /// Borrow the enclosed value for read-only inspection.
    pub fn expose(&self) -> &T {
        &self.inner
    }

    /// Borrow the enclosed value mutably (use sparingly).
    pub fn expose_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}

// ── Monitor ──────────────────────────────────────────────────────────────────

/// Unified monitor — 100% userspace, cross-platform.
///
/// Wraps `Dashboard` and `UserspaceMonitor` into a single entry point.
/// Use `Monitor::dashboard_mut()` for full telemetry collection.
pub struct Monitor {
    inner: UserspaceMonitor,
    dashboard: Dashboard,
}

impl Monitor {
    /// Create the userspace-sovereign monitor with an empty dashboard.
    pub fn new() -> Self {
        tracing::info!(
            backend = "userspace-sovereign",
            bsm_c = "v7.0.0",
            "Monitor: pure-software sovereign backend active (Article VII.3)"
        );
        Self { inner: UserspaceMonitor::new(), dashboard: Dashboard::new() }
    }

    /// Always false — eBPF is not used in AUTARCH Sovereign.
    pub fn is_ebpf_active(&self) -> bool { false }

    /// Monitor status.
    pub fn status(&self) -> MonitorStatus {
        MonitorStatus {
            backend: "userspace-sovereign",
            zero_trace: true,
            ram_only: true,
            bsm_c_compliant: true,
        }
    }

    /// Immutable reference to the telemetry dashboard.
    pub fn dashboard(&self) -> &Dashboard {
        &self.dashboard
    }

    /// Mutable reference to the telemetry dashboard (for collect() calls).
    pub fn dashboard_mut(&mut self) -> &mut Dashboard {
        &mut self.dashboard
    }

    /// Delegate to the userspace monitor's file-check logic.
    pub fn check_process_files(&self, pid: u32) -> Vec<MonitorEvent> {
        self.inner.check_process_files(pid)
    }
}

impl Default for Monitor {
    fn default() -> Self { Self::new() }
}

#[derive(Debug, serde::Serialize)]
pub struct MonitorStatus {
    pub backend: &'static str,
    pub zero_trace: bool,
    pub ram_only: bool,
    /// BSM-C v7.0.0 software-primary trust model active.
    pub bsm_c_compliant: bool,
}


