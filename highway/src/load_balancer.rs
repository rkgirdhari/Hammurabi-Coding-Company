// AUTARCH Sovereign — Load Balancer
// Round-robin + sovereignty-aware routing across processing nodes.
// Zero-Trace: all node state is RAM-only.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tracing::{debug, warn};
use uuid::Uuid;

use crate::error::HighwayError;
use crate::levels::{IntelligenceLevel, Packet, MIN_SOVEREIGNTY_SCORE};

// ─── ProcessingNode ───────────────────────────────────────────────────────────

/// Minimum sovereignty score a node must have to receive a packet.
const NODE_SOVEREIGNTY_THRESHOLD: u8 = MIN_SOVEREIGNTY_SCORE;

/// Maximum active-load a node may carry before it is considered saturated.
const NODE_SATURATION_LIMIT: u64 = 64;

/// A single processing node in the load balancer's pool.
///
/// Nodes represent logical processing endpoints within the AUTARCH boundary
/// (e.g., a BSM-C compiler instance, a semantic analyser thread, etc.).
#[derive(Debug)]
pub struct ProcessingNode {
    pub id: Uuid,
    /// Human-readable label (e.g. "bsm-compiler-0").
    pub label: String,
    /// The intelligence level this node handles.
    pub level: IntelligenceLevel,
    /// Sovereignty score of this node itself (0–100).
    pub sovereignty_score: u8,
    /// Count of packets currently being processed (active load).
    active_load: Arc<AtomicU64>,
    /// Total packets dispatched to this node since creation.
    total_dispatched: Arc<AtomicU64>,
    /// Whether this node is enabled.
    enabled: Arc<Mutex<bool>>,
}

impl ProcessingNode {
    /// Create a new node with a given level and perfect sovereignty.
    pub fn new(label: impl Into<String>, level: IntelligenceLevel) -> Self {
        Self {
            id: Uuid::new_v4(),
            label: label.into(),
            level,
            sovereignty_score: 100,
            active_load: Arc::new(AtomicU64::new(0)),
            total_dispatched: Arc::new(AtomicU64::new(0)),
            enabled: Arc::new(Mutex::new(true)),
        }
    }

    /// Create a node with explicit sovereignty score.
    pub fn with_sovereignty(
        label: impl Into<String>,
        level: IntelligenceLevel,
        sovereignty_score: u8,
    ) -> Self {
        let mut node = Self::new(label, level);
        node.sovereignty_score = sovereignty_score;
        node
    }

    /// `true` if the node is enabled and has capacity.
    pub fn is_available(&self) -> bool {
        let enabled = self.enabled.lock().map(|e| *e).unwrap_or(false);
        enabled
            && self.sovereignty_score >= NODE_SOVEREIGNTY_THRESHOLD
            && self.active_load.load(Ordering::Relaxed) < NODE_SATURATION_LIMIT
    }

    /// Increment active load counter (called when a packet is dispatched).
    pub fn acquire(&self) {
        self.active_load.fetch_add(1, Ordering::Relaxed);
        self.total_dispatched.fetch_add(1, Ordering::Relaxed);
    }

    /// Decrement active load counter (called when processing completes).
    pub fn release(&self) {
        self.active_load
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
                Some(v.saturating_sub(1))
            })
            .ok();
    }

    /// Current active load.
    pub fn load(&self) -> u64 {
        self.active_load.load(Ordering::Relaxed)
    }

    /// Total packets dispatched to this node.
    pub fn total_dispatched(&self) -> u64 {
        self.total_dispatched.load(Ordering::Relaxed)
    }

    /// Disable this node so it receives no further packets.
    pub fn disable(&self) {
        if let Ok(mut e) = self.enabled.lock() {
            *e = false;
        }
    }

    /// Re-enable a previously disabled node.
    pub fn enable(&self) {
        if let Ok(mut e) = self.enabled.lock() {
            *e = true;
        }
    }
}

/// Snapshot of a node's current statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeStat {
    pub id: Uuid,
    pub label: String,
    pub level: IntelligenceLevel,
    pub sovereignty_score: u8,
    pub active_load: u64,
    pub total_dispatched: u64,
    pub available: bool,
}

// ─── DispatchDecision ─────────────────────────────────────────────────────────

/// The result of a load-balancer routing decision.
#[derive(Debug)]
pub struct DispatchDecision {
    /// The chosen node's id.
    pub node_id: Uuid,
    /// The chosen node's label (for logging).
    pub node_label: String,
    /// Active load at the time of dispatch.
    pub load_at_dispatch: u64,
}

// ─── LoadBalancer ─────────────────────────────────────────────────────────────

/// Distributes packets across registered [`ProcessingNode`]s using a
/// round-robin strategy that is sovereignty-aware:
///
/// 1. Only nodes whose `sovereignty_score` meets the threshold are eligible.
/// 2. Only nodes whose `active_load` is below `NODE_SATURATION_LIMIT` are eligible.
/// 3. Among eligible nodes at the correct intelligence level, round-robin is used.
/// 4. If a packet's own sovereignty score falls below the threshold, it is rejected
///    regardless of node availability.
#[derive(Debug)]
pub struct LoadBalancer {
    nodes: Arc<Mutex<Vec<Arc<ProcessingNode>>>>,
    /// Global round-robin counter (wraps freely).
    rr: Arc<AtomicUsize>,
    /// Total dispatch decisions made.
    total_dispatched: Arc<AtomicU64>,
    /// Total rejections (no eligible node).
    total_rejected: Arc<AtomicU64>,
}

impl LoadBalancer {
    /// Create a load balancer with one default node per intelligence level.
    pub fn new() -> Self {
        let lb = Self {
            nodes: Arc::new(Mutex::new(Vec::new())),
            rr: Arc::new(AtomicUsize::new(0)),
            total_dispatched: Arc::new(AtomicU64::new(0)),
            total_rejected: Arc::new(AtomicU64::new(0)),
        };
        // Register one sovereign node per level.
        lb.register_node(ProcessingNode::new(
            "raw-intent-0",
            IntelligenceLevel::L0RawIntent,
        ));
        lb.register_node(ProcessingNode::new(
            "structured-intent-0",
            IntelligenceLevel::L1StructuredIntent,
        ));
        lb.register_node(ProcessingNode::new(
            "bsm-tokens-0",
            IntelligenceLevel::L2BsmCTokens,
        ));
        lb.register_node(ProcessingNode::new(
            "semantic-ast-0",
            IntelligenceLevel::L3SemanticAst,
        ));
        lb.register_node(ProcessingNode::new(
            "binary-artifact-0",
            IntelligenceLevel::L4BinaryArtifact,
        ));
        lb
    }

    /// Register a new processing node.
    pub fn register_node(&self, node: ProcessingNode) {
        if let Ok(mut nodes) = self.nodes.lock() {
            nodes.push(Arc::new(node));
        }
    }

    /// Route `packet` to the best available node for its current level.
    ///
    /// Returns a [`DispatchDecision`] describing the chosen node.  The caller
    /// must call [`LoadBalancer::complete`] with the same `node_id` once
    /// processing finishes to decrement the active-load counter.
    pub fn dispatch(&self, packet: &Packet) -> Result<DispatchDecision, HighwayError> {
        // Packet itself must be sovereign.
        if packet.sovereignty_score < MIN_SOVEREIGNTY_SCORE {
            self.total_rejected.fetch_add(1, Ordering::Relaxed);
            return Err(HighwayError::SovereigntyViolation {
                packet_id: packet.id,
                score: packet.sovereignty_score,
                threshold: MIN_SOVEREIGNTY_SCORE,
            });
        }

        let nodes = self
            .nodes
            .lock()
            .map_err(|e| HighwayError::Internal(format!("nodes mutex poisoned: {e}")))?;

        let eligible: Vec<&Arc<ProcessingNode>> = nodes
            .iter()
            .filter(|n| n.level == packet.level && n.is_available())
            .collect();

        if eligible.is_empty() {
            self.total_rejected.fetch_add(1, Ordering::Relaxed);
            warn!(
                packet_id = %packet.id,
                level = %packet.level,
                "load balancer: no eligible nodes"
            );
            return Err(HighwayError::NoEligibleNodes {
                packet_id: packet.id,
            });
        }

        // Round-robin selection.
        let idx = self.rr.fetch_add(1, Ordering::Relaxed) % eligible.len();
        let chosen = &eligible[idx];

        let load_at_dispatch = chosen.load();
        chosen.acquire();
        self.total_dispatched.fetch_add(1, Ordering::Relaxed);

        debug!(
            packet_id = %packet.id,
            node_id = %chosen.id,
            node_label = %chosen.label,
            load_at_dispatch,
            "load balancer: dispatched"
        );

        Ok(DispatchDecision {
            node_id: chosen.id,
            node_label: chosen.label.clone(),
            load_at_dispatch,
        })
    }

    /// Mark a node's work as complete, decrementing its active load.
    pub fn complete(&self, node_id: Uuid) {
        if let Ok(nodes) = self.nodes.lock() {
            if let Some(node) = nodes.iter().find(|n| n.id == node_id) {
                node.release();
            }
        }
    }

    /// Snapshot of all node statistics.
    pub fn node_stats(&self) -> Vec<NodeStat> {
        self.nodes
            .lock()
            .map(|nodes| {
                nodes
                    .iter()
                    .map(|n| NodeStat {
                        id: n.id,
                        label: n.label.clone(),
                        level: n.level.clone(),
                        sovereignty_score: n.sovereignty_score,
                        active_load: n.load(),
                        total_dispatched: n.total_dispatched(),
                        available: n.is_available(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Total dispatch decisions made.
    pub fn total_dispatched(&self) -> u64 {
        self.total_dispatched.load(Ordering::Relaxed)
    }

    /// Total rejected dispatch requests.
    pub fn total_rejected(&self) -> u64 {
        self.total_rejected.load(Ordering::Relaxed)
    }
}

impl Default for LoadBalancer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::Packet;

    #[test]
    fn dispatch_and_complete() {
        let lb = LoadBalancer::new();
        let p = Packet::new_l0("autarch.lb", "hello");
        let decision = lb.dispatch(&p).unwrap();
        assert!(decision.node_label.contains("raw-intent"));
        lb.complete(decision.node_id);
        assert_eq!(lb.total_dispatched(), 1);
    }

    #[test]
    fn low_sovereignty_packet_rejected() {
        let lb = LoadBalancer::new();
        let mut p = Packet::new_l0("autarch.lb", "hello");
        p.sovereignty_score = 50;
        let err = lb.dispatch(&p).unwrap_err();
        assert!(matches!(err, HighwayError::SovereigntyViolation { .. }));
        assert_eq!(lb.total_rejected(), 1);
    }

    #[test]
    fn no_eligible_node_for_wrong_level() {
        // All nodes are at their default levels; try dispatching an L1 packet
        // against a balancer that only has L0 nodes.
        let lb = LoadBalancer {
            nodes: Arc::new(Mutex::new(vec![Arc::new(ProcessingNode::new(
                "raw-intent-only",
                IntelligenceLevel::L0RawIntent,
            ))])),
            rr: Arc::new(AtomicUsize::new(0)),
            total_dispatched: Arc::new(AtomicU64::new(0)),
            total_rejected: Arc::new(AtomicU64::new(0)),
        };

        let l0_packet = Packet::new_l0("autarch.test", "data");
        // Elevate to L1 manually for test.
        let l1_packet = l0_packet.with_level(
            IntelligenceLevel::L1StructuredIntent,
            serde_json::json!({ "namespace": "autarch.test", "action": "test" }),
        );

        let err = lb.dispatch(&l1_packet).unwrap_err();
        assert!(matches!(err, HighwayError::NoEligibleNodes { .. }));
    }

    #[test]
    fn round_robin_distributes_across_nodes() {
        let lb = LoadBalancer {
            nodes: Arc::new(Mutex::new(vec![
                Arc::new(ProcessingNode::new(
                    "node-a",
                    IntelligenceLevel::L0RawIntent,
                )),
                Arc::new(ProcessingNode::new(
                    "node-b",
                    IntelligenceLevel::L0RawIntent,
                )),
            ])),
            rr: Arc::new(AtomicUsize::new(0)),
            total_dispatched: Arc::new(AtomicU64::new(0)),
            total_rejected: Arc::new(AtomicU64::new(0)),
        };

        let d1 = lb.dispatch(&Packet::new_l0("ns", "a")).unwrap();
        let d2 = lb.dispatch(&Packet::new_l0("ns", "b")).unwrap();
        lb.complete(d1.node_id);
        lb.complete(d2.node_id);

        // The two decisions should refer to different nodes.
        assert_ne!(d1.node_id, d2.node_id);
    }
}
