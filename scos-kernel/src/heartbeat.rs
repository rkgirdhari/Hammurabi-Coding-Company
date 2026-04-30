// AUTARCH HammurabiSCOS — Heartbeat Monitor
// BSM-C Marker: scos.heartbeat
//
// X.9: A heartbeat monitor must be linked before the kernel transitions to Ready.
//      check_all() quarantines processes that miss their pulse.
//
// Design:
//   - Each process registers a pulse interval (milliseconds).
//   - pulse() updates the last-seen timestamp for a process.
//   - check_all() iterates all registered processes, identifies missed pulses,
//     and returns a list of ProcessIds to quarantine.
//   - The scheduler owns quarantine — HeartbeatMonitor does not call it directly.
//     (Clean separation of concerns. Monitor detects. Scheduler enforces.)

use crate::scheduler::ProcessId;
use std::collections::HashMap;
use thiserror::Error;

// ── Constants ─────────────────────────────────────────────────────────────────

/// Default heartbeat interval: 5 000 ms (5 seconds).
pub const DEFAULT_PULSE_INTERVAL_MS: u64 = 5_000;

/// Grace multiplier: a process is quarantined after missing
/// `MISSED_PULSE_THRESHOLD` consecutive intervals.
pub const MISSED_PULSE_THRESHOLD: u64 = 3;

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum HeartbeatError {
    #[error("process {0} is not registered with the heartbeat monitor")]
    NotRegistered(String),
}

// ── HeartbeatEntry ────────────────────────────────────────────────────────────

/// Per-process heartbeat tracking record.
#[derive(Debug, Clone)]
pub struct HeartbeatEntry {
    /// ProcessId (UUID-based, X.3).
    pub process_id: ProcessId,
    /// Last epoch-ms timestamp when a pulse was received.
    pub last_pulse_ms: u64,
    /// Expected pulse interval in milliseconds.
    pub interval_ms: u64,
    /// Number of consecutive missed pulses.
    pub missed_count: u64,
}

impl HeartbeatEntry {
    fn new(process_id: ProcessId, interval_ms: u64, now_ms: u64) -> Self {
        Self {
            process_id,
            last_pulse_ms: now_ms,
            interval_ms,
            missed_count: 0,
        }
    }

    /// Returns `true` if this process has missed enough pulses to warrant quarantine.
    pub fn is_stale(&self, now_ms: u64) -> bool {
        let deadline = self.last_pulse_ms + self.interval_ms * MISSED_PULSE_THRESHOLD;
        now_ms > deadline
    }
}

// ── HeartbeatMonitor ──────────────────────────────────────────────────────────

/// X.9 Sovereign heartbeat monitor.
///
/// Tracks pulse timestamps for all registered sovereign processes.
/// `check_all()` returns the set of process IDs that have gone stale
/// so the scheduler can quarantine them.
///
/// ## Article X.9 enforcement flow
/// ```text
/// HeartbeatMonitor::check_all()
///   → returns Vec<ProcessId> (stale processes)
///   → SovereignScheduler::quarantine(pid, reason)   [caller does this]
/// ```
pub struct HeartbeatMonitor {
    entries: HashMap<String, HeartbeatEntry>,
}

impl HeartbeatMonitor {
    /// Create a new empty monitor.
    pub fn new() -> Self {
        Self { entries: HashMap::new() }
    }

    /// Register a process for heartbeat tracking.
    ///
    /// `interval_ms`: expected pulse interval (default: `DEFAULT_PULSE_INTERVAL_MS`).
    pub fn register(&mut self, process_id: ProcessId, interval_ms: u64) {
        let now = epoch_ms();
        self.entries.insert(
            process_id.as_str().to_string(),
            HeartbeatEntry::new(process_id, interval_ms, now),
        );
    }

    /// Register a process with the default pulse interval.
    pub fn register_default(&mut self, process_id: ProcessId) {
        self.register(process_id, DEFAULT_PULSE_INTERVAL_MS);
    }

    /// Record a heartbeat pulse for `process_id`.
    ///
    /// Resets `missed_count` to 0 and updates `last_pulse_ms`.
    pub fn pulse(&mut self, process_id: &ProcessId) -> Result<(), HeartbeatError> {
        let entry = self
            .entries
            .get_mut(process_id.as_str())
            .ok_or_else(|| HeartbeatError::NotRegistered(process_id.to_string()))?;

        entry.last_pulse_ms = epoch_ms();
        entry.missed_count  = 0;

        tracing::debug!(
            bsm_code   = "scos.heartbeat.pulse",
            process_id = process_id.as_str(),
            "X.9: heartbeat pulse received from {}", process_id
        );

        Ok(())
    }

    /// X.9 — Check all registered processes for stale pulses.
    ///
    /// Returns a `Vec<(ProcessId, String)>` of (id, reason) pairs for each
    /// process that has missed `MISSED_PULSE_THRESHOLD` pulse intervals.
    ///
    /// The caller (typically the kernel's background task) passes these to
    /// `SovereignScheduler::quarantine()`.
    pub fn check_all(&mut self) -> Vec<(ProcessId, String)> {
        let now = epoch_ms();
        let mut stale = vec![];

        for entry in self.entries.values_mut() {
            if entry.is_stale(now) {
                entry.missed_count += 1;

                let reason = format!(
                    "X.9: missed {} pulses (interval={}ms, last={}ms ago)",
                    entry.missed_count,
                    entry.interval_ms,
                    now.saturating_sub(entry.last_pulse_ms),
                );

                tracing::warn!(
                    bsm_code   = "scos.heartbeat.stale",
                    process_id = entry.process_id.as_str(),
                    reason     = &reason,
                    "X.9: stale heartbeat — {}", entry.process_id
                );

                stale.push((entry.process_id.clone(), reason));
            }
        }

        stale
    }

    /// Deregister a process (called when a process exits cleanly).
    pub fn deregister(&mut self, process_id: &ProcessId) {
        self.entries.remove(process_id.as_str());
    }

    /// Return the number of registered processes.
    pub fn registered_count(&self) -> usize {
        self.entries.len()
    }

    /// Return a snapshot of all entries (for diagnostics).
    pub fn snapshot(&self) -> Vec<HeartbeatEntry> {
        self.entries.values().cloned().collect()
    }
}

impl Default for HeartbeatMonitor {
    fn default() -> Self {
        Self::new()
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Return the current Unix epoch time in milliseconds.
pub fn epoch_ms() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_and_pulse_resets_stale() {
        let mut monitor = HeartbeatMonitor::new();
        let pid = ProcessId::generate();

        monitor.register(pid.clone(), DEFAULT_PULSE_INTERVAL_MS);
        assert_eq!(monitor.registered_count(), 1);

        // Fresh pulse — should not be stale
        monitor.pulse(&pid).unwrap();
        let stale = monitor.check_all();
        assert!(stale.is_empty(), "fresh pulse should not trigger stale");
    }

    #[test]
    fn stale_process_detected_by_check_all() {
        let mut monitor = HeartbeatMonitor::new();
        let pid = ProcessId::generate();

        // Register with a 1ms interval — immediately stale
        monitor.register(pid.clone(), 1);

        // Wait just a tiny bit to ensure time passes
        std::thread::sleep(std::time::Duration::from_millis(10));

        let stale = monitor.check_all();
        assert!(!stale.is_empty(), "process with 1ms interval must go stale");
        assert_eq!(stale[0].0, pid);
    }

    #[test]
    fn pulse_clears_stale() {
        let mut monitor = HeartbeatMonitor::new();
        let pid = ProcessId::generate();

        monitor.register(pid.clone(), 1);
        std::thread::sleep(std::time::Duration::from_millis(10));

        // Confirm stale
        let stale = monitor.check_all();
        assert!(!stale.is_empty());

        // Pulse to reset
        monitor.pulse(&pid).unwrap();
        let stale_after = monitor.check_all();
        assert!(stale_after.is_empty(), "pulse must clear stale state");
    }

    #[test]
    fn deregister_removes_from_monitor() {
        let mut monitor = HeartbeatMonitor::new();
        let pid = ProcessId::generate();
        monitor.register_default(pid.clone());
        assert_eq!(monitor.registered_count(), 1);

        monitor.deregister(&pid);
        assert_eq!(monitor.registered_count(), 0);
    }

    #[test]
    fn pulse_on_unknown_process_returns_error() {
        let mut monitor = HeartbeatMonitor::new();
        let unknown = ProcessId::generate();
        let result = monitor.pulse(&unknown);
        assert!(
            matches!(result, Err(HeartbeatError::NotRegistered(_))),
            "unknown process must return NotRegistered"
        );
    }

    #[test]
    fn epoch_ms_is_nonzero_and_increasing() {
        let t1 = epoch_ms();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let t2 = epoch_ms();
        assert!(t1 > 0);
        assert!(t2 >= t1);
    }
}
