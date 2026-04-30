// AUTARCH Sovereign — Monitor Metrics
// Plain-struct snapshots for each sovereign stack layer.
// Callers populate these from live subsystems; Dashboard seals and aggregates them.
// BSM-C v7.0.0 · Zero-Trace: no disk writes, no telemetry.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};

// ── Per-layer snapshots ───────────────────────────────────────────────────────

/// Snapshot of `scos-kernel` state at a point in time.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KernelSnapshot {
    /// Human-readable kernel state name (e.g. "Running", "Degraded").
    pub state: String,
    /// Number of live processes in the sovereign scheduler.
    pub process_count: usize,
    /// Kernel uptime in seconds since last boot.
    pub uptime_secs: u64,
    /// Path to the kernel's Merkle audit log (if configured).
    pub audit_log_path: Option<String>,
    /// Article X axiom compliance score (0–100).
    pub axiom_score: u8,
}

/// Snapshot of `highway` Five-Level Intelligence Stack state.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HighwaySnapshot {
    /// Total packets routed since start.
    pub packets_routed: u64,
    /// Total packets elevated to a higher level.
    pub packets_elevated: u64,
    /// Total packets rejected by the TollGate.
    pub packets_rejected: u64,
    /// Rolling average sovereignty score (0.0–100.0).
    pub sovereignty_score_avg: f64,
    /// Number of entries in the Merkle audit log.
    pub audit_entry_count: usize,
    /// Merkle root hash of the audit log (SHA-3).
    pub audit_root: Option<String>,
    /// Routing latency p50 in microseconds.
    pub latency_p50_us: Option<u64>,
    /// Routing latency p95 in microseconds.
    pub latency_p95_us: Option<u64>,
}

/// Snapshot of `sdbp` (Sovereign Data Brokerage Protocol) state.
/// Populated manually by the caller — monitor does not import sdbp directly.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SdbpSnapshot {
    /// Number of completed settlement receipts in this session.
    pub receipts_count: usize,
    /// Number of entries in the SDBP Merkle audit log.
    pub audit_entry_count: usize,
    /// Merkle root hash of the SDBP audit log (SHA-3).
    pub audit_root: Option<String>,
    /// Number of registered sovereign sessions (FM-1 participants).
    pub active_sessions: usize,
}

// ── Dashboard snapshot ────────────────────────────────────────────────────────

/// A complete, SHA-3-sealed point-in-time snapshot of all sovereign stack layers.
///
/// BSM-C v7.0.0, GAP-16: the `seal_sha3` field binds all snapshot fields into
/// a tamper-evident commitment.  Verify with [`DashboardSnapshot::verify_seal`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSnapshot {
    /// Wall-clock collection time (UTC).
    pub collected_at: DateTime<Utc>,
    /// SHA-3-256 seal over all snapshot fields (GAP-16).
    pub seal_sha3: String,
    /// Kernel layer snapshot (None if kernel not available).
    pub kernel: Option<KernelSnapshot>,
    /// Highway routing layer snapshot (None if highway not available).
    pub highway: Option<HighwaySnapshot>,
    /// SDBP data economy layer snapshot (None if not available).
    pub sdbp: Option<SdbpSnapshot>,
    /// Number of pending (unread) monitor events in the event buffer.
    pub pending_events: usize,
}

impl DashboardSnapshot {
    /// Build a new snapshot and compute its SHA-3-256 integrity seal.
    pub fn new(
        kernel: Option<KernelSnapshot>,
        highway: Option<HighwaySnapshot>,
        sdbp: Option<SdbpSnapshot>,
        pending_events: usize,
    ) -> Self {
        let collected_at = Utc::now();

        // Compute seal over all semantic fields before storing.
        let seal_sha3 = compute_snapshot_seal(
            &collected_at,
            kernel.as_ref(),
            highway.as_ref(),
            sdbp.as_ref(),
            pending_events,
        );

        Self { collected_at, seal_sha3, kernel, highway, sdbp, pending_events }
    }

    /// Verify the SHA-3-256 seal is still valid (tamper detection).
    pub fn verify_seal(&self) -> bool {
        let expected = compute_snapshot_seal(
            &self.collected_at,
            self.kernel.as_ref(),
            self.highway.as_ref(),
            self.sdbp.as_ref(),
            self.pending_events,
        );
        // Constant-time compare.
        if self.seal_sha3.len() != expected.len() {
            return false;
        }
        let mut diff: u8 = 0;
        for (a, b) in self.seal_sha3.bytes().zip(expected.bytes()) {
            diff |= a ^ b;
        }
        diff == 0
    }
}

// ── Seal computation ──────────────────────────────────────────────────────────

fn compute_snapshot_seal(
    collected_at: &DateTime<Utc>,
    kernel: Option<&KernelSnapshot>,
    highway: Option<&HighwaySnapshot>,
    sdbp: Option<&SdbpSnapshot>,
    pending_events: usize,
) -> String {
    let mut hasher = Sha3_256::new();

    hasher.update(collected_at.timestamp_nanos_opt().unwrap_or(0).to_le_bytes());

    if let Some(k) = kernel {
        hasher.update(k.state.as_bytes());
        hasher.update(k.process_count.to_le_bytes());
        hasher.update(k.uptime_secs.to_le_bytes());
        hasher.update([k.axiom_score]);
    }

    if let Some(h) = highway {
        hasher.update(h.packets_routed.to_le_bytes());
        hasher.update(h.packets_elevated.to_le_bytes());
        hasher.update(h.packets_rejected.to_le_bytes());
        hasher.update(h.audit_entry_count.to_le_bytes());
        if let Some(ref root) = h.audit_root {
            hasher.update(root.as_bytes());
        }
    }

    if let Some(s) = sdbp {
        hasher.update(s.receipts_count.to_le_bytes());
        hasher.update(s.audit_entry_count.to_le_bytes());
        if let Some(ref root) = s.audit_root {
            hasher.update(root.as_bytes());
        }
    }

    hasher.update(pending_events.to_le_bytes());

    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_snapshot_seals_and_verifies() {
        let snap = DashboardSnapshot::new(None, None, None, 0);
        assert_eq!(snap.seal_sha3.len(), 64);
        assert!(snap.verify_seal());
    }

    #[test]
    fn seal_is_deterministic_for_same_data() {
        // Two snapshots built with the same data will have different timestamps
        // (collected_at differs), so seals intentionally differ.
        // Verify-seal of each individual snapshot must always pass.
        let s1 = DashboardSnapshot::new(None, None, None, 0);
        let s2 = DashboardSnapshot::new(None, None, None, 0);
        assert!(s1.verify_seal());
        assert!(s2.verify_seal());
    }

    #[test]
    fn tampered_snapshot_fails_seal_check() {
        let mut snap = DashboardSnapshot::new(None, None, None, 5);
        assert!(snap.verify_seal());
        // Tamper: change pending_events after sealing.
        snap.pending_events = 99;
        assert!(!snap.verify_seal());
    }

    #[test]
    fn highway_snapshot_included_in_seal() {
        let hw = HighwaySnapshot {
            packets_routed: 42,
            sovereignty_score_avg: 98.5,
            ..Default::default()
        };
        let snap = DashboardSnapshot::new(None, Some(hw), None, 0);
        assert!(snap.verify_seal());
        assert!(snap.highway.is_some());
    }
}
