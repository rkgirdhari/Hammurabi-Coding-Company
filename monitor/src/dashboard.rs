// AUTARCH Sovereign — Sovereign Telemetry Dashboard
// BSM-C v7.0.0 · Zero-Trace: all collection is RAM-only.
// Aggregates snapshots from every sovereign stack layer into a single sealed view.

use crate::events::{EventBus, MonitorEvent};
use crate::metrics::{DashboardSnapshot, HighwaySnapshot, KernelSnapshot, SdbpSnapshot};

// ── Dashboard ─────────────────────────────────────────────────────────────────

/// Sovereign telemetry dashboard — the unified observability layer for AUTARCH OS.
///
/// Accepts snapshots from each sovereign crate (kernel, highway, sdbp) and seals
/// the combined view with SHA-3-256 (BSM-C v7.0.0, GAP-16).
///
/// # Design
///
/// The dashboard is **pull-based**: callers call `collect()` at any time,
/// passing the current state of each subsystem as plain snapshot structs.
/// The dashboard does not hold live references to subsystems — this avoids
/// borrow-checker friction and keeps the architecture loosely coupled.
///
/// # Zero-Trace
///
/// All data is RAM-only.  `Dashboard` never writes to disk.
pub struct Dashboard {
    /// Event ring buffer — shared with the rest of the monitor.
    event_bus: EventBus,
    /// Last sealed snapshot collected.
    last_snapshot: Option<DashboardSnapshot>,
}

impl Dashboard {
    /// Create a new empty dashboard.
    pub fn new() -> Self {
        tracing::info!(
            bsm_c = "v7.0.0",
            "Dashboard: sovereign telemetry layer initialised (Article X.5)"
        );
        Self { event_bus: EventBus::new(), last_snapshot: None }
    }

    // ── Collection ────────────────────────────────────────────────────────────

    /// Collect a new snapshot from all available sovereign stack layers.
    ///
    /// Each parameter is optional — pass `None` for any layer that is not
    /// running in the current context.  The combined snapshot is sealed with
    /// SHA-3-256 before being stored and returned.
    pub fn collect(
        &mut self,
        kernel: Option<KernelSnapshot>,
        highway: Option<HighwaySnapshot>,
        sdbp: Option<SdbpSnapshot>,
    ) -> DashboardSnapshot {
        let pending = self.event_bus.len();
        let snap = DashboardSnapshot::new(kernel, highway, sdbp, pending);
        tracing::debug!(
            seal = %snap.seal_sha3[..16],
            pending_events = snap.pending_events,
            "Dashboard: snapshot collected and sealed"
        );
        self.last_snapshot = Some(snap.clone());
        snap
    }

    /// Return the most recently collected snapshot (if any).
    pub fn last_snapshot(&self) -> Option<&DashboardSnapshot> {
        self.last_snapshot.as_ref()
    }

    // ── Event bus ─────────────────────────────────────────────────────────────

    /// Record an event into the dashboard event bus.
    pub fn record_event(&self, event: MonitorEvent) {
        self.event_bus.push(event);
    }

    /// Drain all pending events from the event bus (clears the buffer).
    pub fn drain_events(&self) -> Vec<MonitorEvent> {
        self.event_bus.drain()
    }

    /// Peek at the most recent `n` events without clearing the buffer.
    pub fn recent_events(&self, n: usize) -> Vec<MonitorEvent> {
        self.event_bus.recent(n)
    }

    /// Number of pending (unread) events in the buffer.
    pub fn pending_event_count(&self) -> usize {
        self.event_bus.len()
    }

    // ── Display ───────────────────────────────────────────────────────────────

    /// Print the last collected snapshot to stdout in a human-readable format.
    pub fn print_to_stdout(&self) {
        let Some(snap) = &self.last_snapshot else {
            println!("[MONITOR] No snapshot collected yet — call collect() first.");
            return;
        };

        println!("╔══════════════════════════════════════════════════════╗");
        println!("║  AUTARCH OS — Sovereign Telemetry Dashboard           ║");
        println!("║  BSM-C v7.0.0 · Zero-Trace · Zero-Cloud              ║");
        println!("╚══════════════════════════════════════════════════════╝");
        println!("  Collected at : {}", snap.collected_at.format("%Y-%m-%dT%H:%M:%S%.3fZ"));
        println!("  Seal SHA-3   : {}…", &snap.seal_sha3[..16]);
        println!("  Seal valid   : {}", snap.verify_seal());
        println!("  Pending events: {}", snap.pending_events);

        println!();
        println!("┌─ SCOS-KERNEL ─────────────────────────────────────────");
        if let Some(k) = &snap.kernel {
            println!("│  State          : {}", k.state);
            println!("│  Processes      : {}", k.process_count);
            println!("│  Uptime (s)     : {}", k.uptime_secs);
            println!("│  Axiom score    : {}/100", k.axiom_score);
            if let Some(p) = &k.audit_log_path {
                println!("│  Audit log      : {p}");
            }
        } else {
            println!("│  (kernel not wired — pass KernelSnapshot to collect())");
        }

        println!("├─ HIGHWAY ─────────────────────────────────────────────");
        if let Some(h) = &snap.highway {
            println!("│  Packets routed   : {}", h.packets_routed);
            println!("│  Packets elevated : {}", h.packets_elevated);
            println!("│  Packets rejected : {}", h.packets_rejected);
            println!("│  Sovereignty avg  : {:.1}%", h.sovereignty_score_avg);
            println!("│  Audit entries    : {}", h.audit_entry_count);
            if let Some(p50) = h.latency_p50_us {
                println!("│  Latency p50      : {p50} µs");
            }
            if let Some(ref root) = h.audit_root {
                println!("│  Audit root       : {}…", &root[..16.min(root.len())]);
            }
        } else {
            println!("│  (highway not wired — pass HighwaySnapshot to collect())");
        }

        println!("├─ SDBP ────────────────────────────────────────────────");
        if let Some(s) = &snap.sdbp {
            println!("│  Receipts         : {}", s.receipts_count);
            println!("│  Active sessions  : {}", s.active_sessions);
            println!("│  Audit entries    : {}", s.audit_entry_count);
            if let Some(ref root) = s.audit_root {
                println!("│  Audit root       : {}…", &root[..16.min(root.len())]);
            }
        } else {
            println!("│  (sdbp not wired — pass SdbpSnapshot to collect())");
        }

        println!("└───────────────────────────────────────────────────────");
    }
}

impl Default for Dashboard {
    fn default() -> Self {
        Self::new()
    }
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{MonitorEvent, MonitorEventKind};

    #[test]
    fn dashboard_collect_returns_sealed_snapshot() {
        let mut dash = Dashboard::new();
        let snap = dash.collect(None, None, None);
        assert_eq!(snap.seal_sha3.len(), 64);
        assert!(snap.verify_seal());
    }

    #[test]
    fn dashboard_last_snapshot_updated_after_collect() {
        let mut dash = Dashboard::new();
        assert!(dash.last_snapshot().is_none());
        dash.collect(None, None, None);
        assert!(dash.last_snapshot().is_some());
    }

    #[test]
    fn dashboard_event_bus_record_and_drain() {
        let dash = Dashboard::new();
        let event = MonitorEvent::new(
            MonitorEventKind::ProcessSpawned { name: "test-proc".into() },
            Some(42),
            "dashboard test",
        );
        dash.record_event(event);
        assert_eq!(dash.pending_event_count(), 1);
        let drained = dash.drain_events();
        assert_eq!(drained.len(), 1);
        assert_eq!(dash.pending_event_count(), 0);
    }

    #[test]
    fn dashboard_collect_includes_pending_event_count() {
        let mut dash = Dashboard::new();
        dash.record_event(MonitorEvent::new(
            MonitorEventKind::SovereigntyDrop { score: 70, threshold: 80 },
            None,
            "test",
        ));
        let snap = dash.collect(None, None, None);
        assert_eq!(snap.pending_events, 1);
        // Verify the pending count is baked into the seal.
        assert!(snap.verify_seal());
    }

    #[test]
    fn dashboard_highway_snapshot_wired() {
        let mut dash = Dashboard::new();
        let hw = HighwaySnapshot {
            packets_routed: 100,
            packets_elevated: 50,
            sovereignty_score_avg: 99.0,
            ..Default::default()
        };
        let snap = dash.collect(None, Some(hw), None);
        assert!(snap.highway.is_some());
        assert_eq!(snap.highway.as_ref().unwrap().packets_routed, 100);
        assert!(snap.verify_seal());
    }
}
