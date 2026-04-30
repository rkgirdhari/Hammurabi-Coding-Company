// AUTARCH HammurabiSCOS — Sovereign Scheduler
// BSM-C Marker: scos.scheduler
//
// X.1: No process may be spawned before scos.kernel.init() succeeds.
//      spawn() requires &KernelReady as proof that FM-2 passed.
// X.2: Every spawned process is bound to a SovereignSession.
// X.9: quarantine() removes processes that miss heartbeat pulses.
//
// Design: Sovereignty-fair FIFO queue.
//   - Processes are served in arrival order.
//   - MAX_CONSECUTIVE_TICKS prevents any single process from monopolizing the queue.
//   - quarantine() is the X.9 enforcement path — missed heartbeat → eviction.

use crate::kernel::KernelReady;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use thiserror::Error;
use uuid::Uuid;

// ── Constants ─────────────────────────────────────────────────────────────────

/// Maximum number of consecutive ticks a process may hold the queue slot
/// before being rotated to the back. Prevents monopolization.
pub const MAX_CONSECUTIVE_TICKS: u32 = 10;

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum SchedulerError {
    #[error("X.1 VIOLATION: process spawn attempted without KernelReady (FM-2 not passed)")]
    KernelNotReady,

    #[error("process {0} not found in scheduler queue")]
    ProcessNotFound(String),

    #[error("process {0} was quarantined (X.9 heartbeat violation)")]
    Quarantined(String),

    #[error("scheduler queue is full (max {0} processes)")]
    QueueFull(usize),
}

// ── ProcessId ─────────────────────────────────────────────────────────────────

/// UUID-based process identifier. Newtype prevents mixing with session IDs (X.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProcessId(pub String);

impl ProcessId {
    /// Generate a new unique process ID.
    pub fn generate() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    /// Return the raw UUID string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ProcessId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ── ProcessPriority ───────────────────────────────────────────────────────────

/// Process priority class. Sovereignty-fair FIFO — all priorities share the
/// same queue, but higher priorities are inserted at the front.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProcessPriority {
    /// System-level sovereign processes (e.g., heartbeat monitor, audit logger).
    System,
    /// Standard user-space processes.
    Normal,
    /// Background tasks (e.g., garbage collection, cold archive writes).
    Background,
}

// ── ProcessStatus ─────────────────────────────────────────────────────────────

/// Lifecycle status of a process in the scheduler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProcessStatus {
    /// In queue, waiting for a tick.
    Queued,
    /// Currently executing.
    Running,
    /// Suspended — paused by the kernel or a sovereign gate.
    Suspended,
    /// Quarantined by X.9 heartbeat violation. No tick until cleared.
    Quarantined { reason: String },
    /// Exited cleanly.
    Exited,
}

// ── ProcessEntry ─────────────────────────────────────────────────────────────

/// A single entry in the sovereign scheduler queue.
///
/// Carries the process ID, session binding, priority, tick counter,
/// and current lifecycle status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessEntry {
    /// Unique UUID-based process identifier (X.3).
    pub process_id: ProcessId,
    /// The KernelReady session_id this process is bound to (X.2).
    pub bound_session_id: String,
    /// Human-readable name for diagnostics.
    pub name: String,
    /// Priority class.
    pub priority: ProcessPriority,
    /// Number of consecutive ticks this process has held the slot.
    pub consecutive_ticks: u32,
    /// Current lifecycle status.
    pub status: ProcessStatus,
    /// RFC-3339 UTC timestamp when this process was spawned.
    pub spawned_at: String,
}

impl ProcessEntry {
    fn new(
        name:             impl Into<String>,
        bound_session_id: impl Into<String>,
        priority:         ProcessPriority,
    ) -> Self {
        Self {
            process_id:         ProcessId::generate(),
            bound_session_id:   bound_session_id.into(),
            name:               name.into(),
            priority,
            consecutive_ticks:  0,
            status:             ProcessStatus::Queued,
            spawned_at:         chrono::Utc::now().to_rfc3339(),
        }
    }
}

// ── SovereignScheduler ───────────────────────────────────────────────────────

/// Sovereignty-fair FIFO process scheduler.
///
/// ## Guarantees
/// - X.1: `spawn()` requires `&KernelReady` — FM-2 enforced structurally.
/// - X.2: every spawned process is bound to the kernel's `session_id`.
/// - X.9: `quarantine()` evicts processes that miss heartbeat pulses.
/// - `MAX_CONSECUTIVE_TICKS` prevents any process from monopolizing the queue.
///
/// The maximum queue depth is configurable. Default: 256.
pub struct SovereignScheduler {
    queue:     VecDeque<ProcessEntry>,
    max_depth: usize,
}

impl SovereignScheduler {
    /// Create a new scheduler with the given maximum queue depth.
    pub fn new(max_depth: usize) -> Self {
        Self {
            queue:     VecDeque::with_capacity(max_depth.min(256)),
            max_depth,
        }
    }

    /// Create a scheduler with the default max depth (256).
    pub fn default_capacity() -> Self {
        Self::new(256)
    }

    /// X.1 — Spawn a new process.
    ///
    /// Requires `&KernelReady` as proof that `scos.kernel.init()` succeeded (FM-2).
    /// The process is bound to `ready.session_id` (X.2).
    ///
    /// Inserts at the **front** for `System` priority, **back** otherwise.
    pub fn spawn(
        &mut self,
        name:     impl Into<String>,
        priority: ProcessPriority,
        ready:    &KernelReady,
    ) -> Result<ProcessId, SchedulerError> {
        if self.queue.len() >= self.max_depth {
            return Err(SchedulerError::QueueFull(self.max_depth));
        }

        let entry = ProcessEntry::new(name, &ready.session_id, priority);
        let pid   = entry.process_id.clone();

        tracing::info!(
            bsm_code   = "scos.scheduler.spawn",
            process_id = pid.as_str(),
            priority   = ?priority,
            "scos.scheduler.spawn(): process '{}' spawned", pid
        );

        match priority {
            ProcessPriority::System => self.queue.push_front(entry),
            _                       => self.queue.push_back(entry),
        }

        Ok(pid)
    }

    /// Advance the scheduler by one tick.
    ///
    /// Returns a reference to the next `ProcessEntry` that should run,
    /// or `None` if the queue is empty (or every process is quarantined/exited).
    ///
    /// Rotation policy:
    /// - Increments `consecutive_ticks` for the running process.
    /// - If `consecutive_ticks >= MAX_CONSECUTIVE_TICKS`, rotates it to the back.
    pub fn tick(&mut self) -> Option<&ProcessEntry> {
        // Skip any quarantined or exited entries at the front
        while let Some(front) = self.queue.front() {
            match &front.status {
                ProcessStatus::Quarantined { .. } | ProcessStatus::Exited => {
                    self.queue.pop_front();
                }
                _ => break,
            }
        }

        let front = self.queue.front_mut()?;
        front.consecutive_ticks += 1;
        front.status = ProcessStatus::Running;

        if front.consecutive_ticks >= MAX_CONSECUTIVE_TICKS {
            // Rotate to back — sovereignty fairness
            // SAFETY: front_mut() succeeded above — queue is provably non-empty.
            let mut entry = self.queue.pop_front()
                .expect("invariant: queue non-empty because front_mut() succeeded");
            entry.status = ProcessStatus::Queued;
            entry.consecutive_ticks = 0;
            self.queue.push_back(entry);
            self.queue.back()
        } else {
            self.queue.front()
        }
    }

    /// X.9 — Quarantine a process for a heartbeat violation.
    ///
    /// The process is marked `Quarantined` and will be skipped by `tick()`.
    /// A quarantined process may only be cleared by an explicit kernel call
    /// (or removed on next rotation through the queue).
    pub fn quarantine(
        &mut self,
        process_id: &ProcessId,
        reason:     impl Into<String>,
    ) -> Result<(), SchedulerError> {
        let reason = reason.into();
        let entry  = self
            .queue
            .iter_mut()
            .find(|e| &e.process_id == process_id)
            .ok_or_else(|| SchedulerError::ProcessNotFound(process_id.to_string()))?;

        tracing::warn!(
            bsm_code   = "scos.scheduler.quarantine",
            process_id = process_id.as_str(),
            reason     = &reason,
            "X.9: process {} quarantined — {}", process_id, reason
        );

        entry.status = ProcessStatus::Quarantined { reason };
        Ok(())
    }

    /// Mark a process as exited. It will be cleaned up on the next tick.
    pub fn exit(&mut self, process_id: &ProcessId) -> Result<(), SchedulerError> {
        let entry = self
            .queue
            .iter_mut()
            .find(|e| &e.process_id == process_id)
            .ok_or_else(|| SchedulerError::ProcessNotFound(process_id.to_string()))?;

        entry.status = ProcessStatus::Exited;
        Ok(())
    }

    /// Return the number of non-exited, non-quarantined processes in the queue.
    pub fn active_count(&self) -> usize {
        self.queue
            .iter()
            .filter(|e| !matches!(e.status, ProcessStatus::Exited | ProcessStatus::Quarantined { .. }))
            .count()
    }

    /// Return the total queue depth (including exited and quarantined).
    pub fn queue_depth(&self) -> usize {
        self.queue.len()
    }

    /// Snapshot of the current queue (for diagnostics / audit log).
    pub fn snapshot(&self) -> Vec<ProcessEntry> {
        self.queue.iter().cloned().collect()
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::{SovereignKernel, KernelReady};
    use std::path::PathBuf;

    fn boot_kernel() -> (SovereignKernel, KernelReady) {
        let log = std::env::temp_dir().join(format!("scos_scheduler_{}.json", uuid::Uuid::new_v4()));
        let mut kernel = SovereignKernel::new(log, "7.0.0");
        let ready = kernel.init("sched-pass").unwrap().clone();
        (kernel, ready)
    }

    #[test]
    fn spawn_requires_kernel_ready() {
        let (_kernel, ready) = boot_kernel();
        let mut sched = SovereignScheduler::default_capacity();

        let pid = sched.spawn("test-proc", ProcessPriority::Normal, &ready);
        assert!(pid.is_ok(), "spawn must succeed with KernelReady");
        assert_eq!(sched.queue_depth(), 1);
    }

    #[test]
    fn system_priority_inserts_at_front() {
        let (_kernel, ready) = boot_kernel();
        let mut sched = SovereignScheduler::default_capacity();

        sched.spawn("normal-1", ProcessPriority::Normal, &ready).unwrap();
        sched.spawn("system-1", ProcessPriority::System, &ready).unwrap();

        let snap = sched.snapshot();
        assert_eq!(snap[0].name, "system-1", "System process must be at front");
    }

    #[test]
    fn tick_advances_queue() {
        let (_kernel, ready) = boot_kernel();
        let mut sched = SovereignScheduler::default_capacity();

        sched.spawn("proc-a", ProcessPriority::Normal, &ready).unwrap();
        sched.spawn("proc-b", ProcessPriority::Normal, &ready).unwrap();

        let entry = sched.tick().expect("tick must return an entry");
        assert_eq!(entry.consecutive_ticks, 1);
    }

    #[test]
    fn max_consecutive_ticks_rotates_to_back() {
        let (_kernel, ready) = boot_kernel();
        let mut sched = SovereignScheduler::default_capacity();

        let _pid_a = sched.spawn("proc-a", ProcessPriority::Normal, &ready).unwrap();
        let _pid_b = sched.spawn("proc-b", ProcessPriority::Normal, &ready).unwrap();

        // Tick MAX_CONSECUTIVE_TICKS times — proc-a should rotate to back
        for _ in 0..MAX_CONSECUTIVE_TICKS {
            sched.tick();
        }

        let snap = sched.snapshot();
        assert_eq!(snap.last().unwrap().name, "proc-a", "proc-a must be at back after rotation");
        assert_eq!(snap[0].name, "proc-b", "proc-b must be at front after rotation");
    }

    #[test]
    fn quarantine_skipped_by_tick() {
        let (_kernel, ready) = boot_kernel();
        let mut sched = SovereignScheduler::default_capacity();

        let pid = sched.spawn("bad-proc", ProcessPriority::Normal, &ready).unwrap();
        sched.quarantine(&pid, "missed heartbeat").unwrap();

        // Only quarantined process — tick should return None
        let result = sched.tick();
        assert!(result.is_none(), "quarantined process must not be ticked");
    }

    #[test]
    fn active_count_excludes_quarantined_and_exited() {
        let (_kernel, ready) = boot_kernel();
        let mut sched = SovereignScheduler::default_capacity();

        let pid1 = sched.spawn("p1", ProcessPriority::Normal, &ready).unwrap();
        let pid2 = sched.spawn("p2", ProcessPriority::Normal, &ready).unwrap();
        let _pid3 = sched.spawn("p3", ProcessPriority::Normal, &ready).unwrap();

        sched.quarantine(&pid1, "test").unwrap();
        sched.exit(&pid2).unwrap();

        assert_eq!(sched.active_count(), 1, "only p3 should be active");
    }
}
