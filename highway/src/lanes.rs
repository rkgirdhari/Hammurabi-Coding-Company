// AUTARCH Sovereign — Highway Lanes
// Parallel processing channels, one per traffic kind.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::HighwayError;
use crate::levels::{IntelligenceLevel, Packet};

// ─── LaneKind ────────────────────────────────────────────────────────────────

/// Distinguishes the type of traffic a lane carries.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LaneKind {
    /// Carries L0 raw text / unstructured intent.
    RawIntent,
    /// Carries L1 parsed/structured intent objects.
    StructuredIntent,
    /// Carries L2 BSM-C token streams.
    BsmCTokens,
    /// Carries L3 semantic AST payloads.
    SemanticAst,
    /// Carries L4 compiled binary / artifact payloads.
    BinaryArtifact,
    /// Mixed / control-plane lane — used for signals and management traffic.
    Control,
}

impl LaneKind {
    /// Map an [`IntelligenceLevel`] to its natural lane kind.
    pub fn for_level(level: &IntelligenceLevel) -> Self {
        match level {
            IntelligenceLevel::L0RawIntent => Self::RawIntent,
            IntelligenceLevel::L1StructuredIntent => Self::StructuredIntent,
            IntelligenceLevel::L2BsmCTokens => Self::BsmCTokens,
            IntelligenceLevel::L3SemanticAst => Self::SemanticAst,
            IntelligenceLevel::L4BinaryArtifact => Self::BinaryArtifact,
        }
    }
}

impl std::fmt::Display for LaneKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::RawIntent => "RawIntent",
            Self::StructuredIntent => "StructuredIntent",
            Self::BsmCTokens => "BsmCTokens",
            Self::SemanticAst => "SemanticAst",
            Self::BinaryArtifact => "BinaryArtifact",
            Self::Control => "Control",
        };
        f.write_str(s)
    }
}

// ─── Lane ────────────────────────────────────────────────────────────────────

/// Maximum packets a single lane queue may hold before it reports "at capacity".
const DEFAULT_LANE_CAPACITY: usize = 512;

/// A single parallel processing channel.
///
/// Lanes are RAM-only FIFO queues wrapped in an `Arc<Mutex<…>>` so they can be
/// shared across the [`LanePool`] and the router without extra allocation.
#[derive(Debug)]
pub struct Lane {
    pub id: Uuid,
    pub kind: LaneKind,
    capacity: usize,
    queue: Arc<Mutex<VecDeque<Packet>>>,
    processed: Arc<AtomicUsize>,
    dropped: Arc<AtomicUsize>,
}

impl Lane {
    /// Create a new lane with default capacity.
    pub fn new(kind: LaneKind) -> Self {
        Self::with_capacity(kind, DEFAULT_LANE_CAPACITY)
    }

    /// Create a new lane with explicit capacity.
    pub fn with_capacity(kind: LaneKind, capacity: usize) -> Self {
        Self {
            id: Uuid::new_v4(),
            kind,
            capacity,
            queue: Arc::new(Mutex::new(VecDeque::new())),
            processed: Arc::new(AtomicUsize::new(0)),
            dropped: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Enqueue a packet.  Returns `Err(LaneAtCapacity)` if the lane is full.
    pub fn enqueue(&self, packet: Packet) -> Result<(), HighwayError> {
        let mut q = self
            .queue
            .lock()
            .map_err(|e| HighwayError::Internal(format!("lane mutex poisoned: {e}")))?;
        if q.len() >= self.capacity {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return Err(HighwayError::LaneAtCapacity {
                lane_id: self.id.to_string(),
                capacity: self.capacity,
            });
        }
        q.push_back(packet);
        Ok(())
    }

    /// Dequeue the next packet, if any.
    pub fn dequeue(&self) -> Result<Option<Packet>, HighwayError> {
        let mut q = self
            .queue
            .lock()
            .map_err(|e| HighwayError::Internal(format!("lane mutex poisoned: {e}")))?;
        let packet = q.pop_front();
        if packet.is_some() {
            self.processed.fetch_add(1, Ordering::Relaxed);
        }
        Ok(packet)
    }

    /// Current queue depth.
    pub fn depth(&self) -> usize {
        self.queue.lock().map(|q| q.len()).unwrap_or(0)
    }

    /// Total packets processed by this lane since creation.
    pub fn processed_count(&self) -> usize {
        self.processed.load(Ordering::Relaxed)
    }

    /// Total packets dropped (capacity exceeded) by this lane since creation.
    pub fn dropped_count(&self) -> usize {
        self.dropped.load(Ordering::Relaxed)
    }

    /// `true` when the queue has room for at least one more packet.
    pub fn has_capacity(&self) -> bool {
        self.depth() < self.capacity
    }

    /// `true` when the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.depth() == 0
    }
}

// ─── LanePool ────────────────────────────────────────────────────────────────

/// Manages a set of lanes, one per [`LaneKind`].
///
/// The pool maintains exactly one lane per intelligence level (plus a control
/// lane).  Extra lanes can be added for the same kind if parallel capacity is
/// needed; the pool will round-robin across same-kind lanes.
#[derive(Debug)]
pub struct LanePool {
    lanes: Vec<Arc<Lane>>,
    /// Round-robin counters per kind (index into `lanes` filtered by kind).
    rr_counters: std::collections::HashMap<String, AtomicUsize>,
}

impl LanePool {
    /// Create a pool with one lane for each intelligence level plus a control lane.
    pub fn default_pool() -> Self {
        let mut pool = Self {
            lanes: Vec::new(),
            rr_counters: std::collections::HashMap::new(),
        };
        pool.add_lane(Lane::new(LaneKind::RawIntent));
        pool.add_lane(Lane::new(LaneKind::StructuredIntent));
        pool.add_lane(Lane::new(LaneKind::BsmCTokens));
        pool.add_lane(Lane::new(LaneKind::SemanticAst));
        pool.add_lane(Lane::new(LaneKind::BinaryArtifact));
        pool.add_lane(Lane::new(LaneKind::Control));
        pool
    }

    /// Add a lane to the pool.
    pub fn add_lane(&mut self, lane: Lane) {
        let key = lane.kind.to_string();
        self.rr_counters
            .entry(key)
            .or_insert_with(|| AtomicUsize::new(0));
        self.lanes.push(Arc::new(lane));
    }

    /// Find an available lane for the given kind, using round-robin selection.
    pub fn acquire_lane(&self, kind: &LaneKind) -> Result<Arc<Lane>, HighwayError> {
        if self.lanes.is_empty() {
            return Err(HighwayError::EmptyLanePool);
        }

        let matching: Vec<&Arc<Lane>> = self.lanes.iter().filter(|l| &l.kind == kind).collect();

        if matching.is_empty() {
            // Try to infer the expected intelligence level for the error message.
            return Err(HighwayError::Internal(format!(
                "No lanes registered for kind {kind}"
            )));
        }

        let key = kind.to_string();
        let counter = self
            .rr_counters
            .get(&key)
            .ok_or_else(|| HighwayError::Internal(format!("Missing RR counter for {kind}")))?;

        // Find the next lane that has capacity, cycling round-robin.
        let start = counter.fetch_add(1, Ordering::Relaxed) % matching.len();
        for i in 0..matching.len() {
            let idx = (start + i) % matching.len();
            if matching[idx].has_capacity() {
                return Ok(Arc::clone(matching[idx]));
            }
        }

        Err(HighwayError::LaneAtCapacity {
            lane_id: format!("{kind}-pool"),
            capacity: matching.iter().map(|l| l.capacity).sum(),
        })
    }

    /// Acquire the lane for the level that corresponds to the given packet.
    pub fn acquire_for_level(&self, level: &IntelligenceLevel) -> Result<Arc<Lane>, HighwayError> {
        let kind = LaneKind::for_level(level);
        self.acquire_lane(&kind)
    }

    /// Total queue depth across all lanes.
    pub fn total_depth(&self) -> usize {
        self.lanes.iter().map(|l| l.depth()).sum()
    }

    /// Snapshot of per-lane statistics (id, kind, depth, processed, dropped).
    pub fn stats(&self) -> Vec<LaneStat> {
        self.lanes
            .iter()
            .map(|l| LaneStat {
                id: l.id,
                kind: l.kind.clone(),
                depth: l.depth(),
                processed: l.processed_count(),
                dropped: l.dropped_count(),
                capacity: l.capacity,
            })
            .collect()
    }
}

/// A point-in-time snapshot of a single lane's statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaneStat {
    pub id: Uuid,
    pub kind: LaneKind,
    pub depth: usize,
    pub processed: usize,
    pub dropped: usize,
    pub capacity: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::Packet;

    #[test]
    fn lane_enqueue_dequeue() {
        let lane = Lane::new(LaneKind::RawIntent);
        let p = Packet::new_l0("test.ns", "hello");
        lane.enqueue(p.clone()).unwrap();
        assert_eq!(lane.depth(), 1);
        let out = lane.dequeue().unwrap().unwrap();
        assert_eq!(out.id, p.id);
        assert_eq!(lane.depth(), 0);
        assert_eq!(lane.processed_count(), 1);
    }

    #[test]
    fn lane_capacity_enforced() {
        let lane = Lane::with_capacity(LaneKind::Control, 2);
        lane.enqueue(Packet::new_l0("ns", "a")).unwrap();
        lane.enqueue(Packet::new_l0("ns", "b")).unwrap();
        let result = lane.enqueue(Packet::new_l0("ns", "c"));
        assert!(matches!(result, Err(HighwayError::LaneAtCapacity { .. })));
        assert_eq!(lane.dropped_count(), 1);
    }

    #[test]
    fn pool_acquires_correct_lane() {
        let pool = LanePool::default_pool();
        let lane = pool.acquire_lane(&LaneKind::BsmCTokens).unwrap();
        assert_eq!(lane.kind, LaneKind::BsmCTokens);
    }
}
