// AUTARCH Sovereign — Monitor Events
// BSM-C v7.0.0 · Zero-Trace: all events RAM-resident, never written to disk.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;
use uuid::Uuid;

/// Maximum events retained in the ring buffer before oldest are dropped.
const EVENT_BUFFER_CAPACITY: usize = 1_000;

/// A monitoring event — RAM-resident only (Article II, Zero-Trace).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorEvent {
    /// Unique event ID.
    pub id: Uuid,
    pub kind: MonitorEventKind,
    pub pid: Option<u32>,
    /// Unix timestamp in nanoseconds.
    pub timestamp: u64,
    pub details: String,
}

/// All event kinds the sovereign monitor can observe.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MonitorEventKind {
    // ── Process events ──────────────────────────────────────────────────────
    /// A process was spawned into the sovereign scheduler.
    ProcessSpawned { name: String },
    /// A process exited or was halted.
    ProcessExited { name: String },
    /// A process was quarantined for policy violation.
    ProcessQuarantined { name: String, reason: String },

    // ── Kernel events ───────────────────────────────────────────────────────
    /// Sovereign kernel state transition.
    KernelStateChange { from: String, to: String },
    /// Article X axiom check failed.
    AxiomViolation { axiom: String, description: String },

    // ── Highway events ──────────────────────────────────────────────────────
    /// A packet was successfully elevated to a higher intelligence level.
    HighwayPacketElevated { packet_id: Uuid, target_level: String },
    /// A packet was rejected at the TollGate.
    HighwayPacketRejected { namespace: String, reason: String },
    /// Sovereignty score dropped below threshold.
    SovereigntyDrop { score: u8, threshold: u8 },

    // ── SDBP events ─────────────────────────────────────────────────────────
    /// A data trade was settled and a receipt issued.
    SdbpSettlement { receipt_id: Uuid, seal_sha3: String },
    /// A participant registered a sovereign session (FM-1 gate).
    SdbpSessionRegistered { participant_id: Uuid },

    // ── Zero-Trace enforcement ──────────────────────────────────────────────
    /// A Zero-Trace violation was detected (e.g. unexpected disk write).
    ZeroTraceViolation { description: String },
    /// A file was opened (monitoring for persistent log writes).
    FileOpen { path: String, write: bool },
    /// A process made a network connection.
    NetworkConnect { dest_addr: String, port: u16 },
    /// A suspicious syscall was detected.
    SyscallAlert { syscall: String },
}

impl MonitorEvent {
    pub fn new(kind: MonitorEventKind, pid: Option<u32>, details: impl Into<String>) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        Self { id: Uuid::new_v4(), kind, pid, timestamp, details: details.into() }
    }
}

// ── Event bus ─────────────────────────────────────────────────────────────────

/// Thread-safe ring buffer for sovereign monitor events.
///
/// Holds up to [`EVENT_BUFFER_CAPACITY`] events.  Oldest events are dropped
/// when the buffer is full — Zero-Trace (never written to disk).
#[derive(Debug, Clone)]
pub struct EventBus {
    inner: Arc<Mutex<VecDeque<MonitorEvent>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self { inner: Arc::new(Mutex::new(VecDeque::with_capacity(EVENT_BUFFER_CAPACITY))) }
    }

    /// Push an event into the ring buffer.
    /// If the buffer is full, the oldest event is silently dropped.
    pub fn push(&self, event: MonitorEvent) {
        if let Ok(mut buf) = self.inner.lock() {
            if buf.len() >= EVENT_BUFFER_CAPACITY {
                buf.pop_front(); // drop oldest to make room
            }
            buf.push_back(event);
        }
    }

    /// Drain all events from the buffer (clears the buffer).
    pub fn drain(&self) -> Vec<MonitorEvent> {
        if let Ok(mut buf) = self.inner.lock() {
            buf.drain(..).collect()
        } else {
            Vec::new()
        }
    }

    /// Peek at the most recent `n` events without draining.
    pub fn recent(&self, n: usize) -> Vec<MonitorEvent> {
        if let Ok(buf) = self.inner.lock() {
            buf.iter().rev().take(n).cloned().collect()
        } else {
            Vec::new()
        }
    }

    /// Current number of buffered events.
    pub fn len(&self) -> usize {
        self.inner.lock().map(|b| b.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_event(n: usize) -> MonitorEvent {
        MonitorEvent::new(
            MonitorEventKind::ProcessSpawned { name: format!("proc-{n}") },
            Some(n as u32),
            format!("test event {n}"),
        )
    }

    #[test]
    fn event_bus_push_and_drain() {
        let bus = EventBus::new();
        bus.push(make_event(1));
        bus.push(make_event(2));
        assert_eq!(bus.len(), 2);
        let events = bus.drain();
        assert_eq!(events.len(), 2);
        assert_eq!(bus.len(), 0);
    }

    #[test]
    fn event_bus_ring_buffer_drops_oldest() {
        let bus = EventBus::new();
        for i in 0..=EVENT_BUFFER_CAPACITY {
            bus.push(make_event(i));
        }
        // Buffer should stay at capacity, oldest dropped.
        assert_eq!(bus.len(), EVENT_BUFFER_CAPACITY);
    }

    #[test]
    fn event_bus_recent_does_not_drain() {
        let bus = EventBus::new();
        bus.push(make_event(1));
        bus.push(make_event(2));
        let recent = bus.recent(1);
        assert_eq!(recent.len(), 1);
        assert_eq!(bus.len(), 2); // still 2
    }

    #[test]
    fn monitor_event_has_unique_ids() {
        let e1 = make_event(1);
        let e2 = make_event(2);
        assert_ne!(e1.id, e2.id);
    }
}

