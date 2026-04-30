// BSM-CODE: accordion.crdt.init()
// CRDT sync layer — Automerge-RS operational transform.
// Activated when entity.offline_capable: true in .autarch.yaml.
// Phase β: interface defined, Phase γ: full Automerge-RS integration.
// Zero-Trace: all CRDT state is RAM-resident during sync session.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// CRDT operation recorded for an entity record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrdtOp {
    /// The entity record ID this op applies to
    pub entity_id: String,
    /// Entity table name
    pub entity: String,
    /// Op type: set, delete
    pub op: CrdtOpKind,
    /// Field path (e.g. "title", "meta.tags")
    pub field: String,
    /// New value (None for delete ops)
    pub value: Option<Value>,
    /// Logical clock timestamp for ordering
    pub lamport: u64,
    /// Originating peer ID
    pub peer_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CrdtOpKind {
    Set,
    Delete,
}

/// In-RAM CRDT state for a single entity.
/// Applies ops in Lamport order; last-write-wins per field.
pub struct EntityCrdt {
    pub entity: String,
    pub peer_id: String,
    pub lamport: u64,
    /// field → (lamport, value)
    state: HashMap<String, (u64, Value)>,
    /// Pending ops not yet confirmed by a peer
    pending: Vec<CrdtOp>,
}

impl EntityCrdt {
    /// BSM-CODE: accordion.crdt.init()
    pub fn new(entity: &str, peer_id: &str) -> Self {
        Self {
            entity: entity.to_string(),
            peer_id: peer_id.to_string(),
            lamport: 0,
            state: HashMap::new(),
            pending: Vec::new(),
        }
    }

    /// Apply a local field mutation and record as a pending op.
    pub fn set(&mut self, entity_id: &str, field: &str, value: Value) -> CrdtOp {
        self.lamport += 1;
        let op = CrdtOp {
            entity_id: entity_id.to_string(),
            entity: self.entity.clone(),
            op: CrdtOpKind::Set,
            field: field.to_string(),
            value: Some(value.clone()),
            lamport: self.lamport,
            peer_id: self.peer_id.clone(),
        };
        self.state.insert(field.to_string(), (self.lamport, value));
        self.pending.push(op.clone());
        op
    }

    /// Apply a remote op received from a peer.
    /// BSM-CODE: accordion.crdt.merge()
    /// Conflict resolution: last-write-wins by Lamport timestamp.
    pub fn apply_remote(&mut self, op: &CrdtOp) {
        // Advance Lamport clock
        if op.lamport >= self.lamport {
            self.lamport = op.lamport + 1;
        }

        match op.op {
            CrdtOpKind::Set => {
                if let Some(val) = &op.value {
                    let current = self.state.get(&op.field);
                    // Only apply if the incoming op is newer
                    if current.map_or(true, |(ts, _)| op.lamport > *ts) {
                        self.state.insert(op.field.clone(), (op.lamport, val.clone()));
                    }
                }
            }
            CrdtOpKind::Delete => {
                let current = self.state.get(&op.field);
                if current.map_or(true, |(ts, _)| op.lamport > *ts) {
                    self.state.remove(&op.field);
                }
            }
        }
    }

    /// Get the current materialized state as a JSON object.
    pub fn materialize(&self) -> Value {
        let map: serde_json::Map<String, Value> = self
            .state
            .iter()
            .map(|(k, (_, v))| (k.clone(), v.clone()))
            .collect();
        Value::Object(map)
    }

    /// Drain and return pending ops for transmission to peers.
    pub fn drain_pending(&mut self) -> Vec<CrdtOp> {
        std::mem::take(&mut self.pending)
    }
}

/// CrdtManager: manages CRDT state for all offline-capable entities.
/// BSM-CODE: accordion.crdt.init()
#[derive(Default)]
pub struct CrdtManager {
    entities: HashMap<String, EntityCrdt>,
    pub peer_id: String,
}

impl CrdtManager {
    pub fn new(peer_id: &str) -> Self {
        Self {
            entities: HashMap::new(),
            peer_id: peer_id.to_string(),
        }
    }

    /// Register an entity for CRDT tracking.
    pub fn register(&mut self, entity: &str) {
        self.entities
            .entry(entity.to_string())
            .or_insert_with(|| EntityCrdt::new(entity, &self.peer_id));
        tracing::debug!("accordion.crdt.init(): registered entity '{entity}'");
    }

    /// Apply a remote op batch received from a peer.
    pub fn apply_ops(&mut self, ops: &[CrdtOp]) {
        for op in ops {
            if let Some(crdt) = self.entities.get_mut(&op.entity) {
                crdt.apply_remote(op);
            }
        }
    }

    pub fn entity(&self, name: &str) -> Option<&EntityCrdt> {
        self.entities.get(name)
    }

    pub fn entity_mut(&mut self, name: &str) -> Option<&mut EntityCrdt> {
        self.entities.get_mut(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_set_and_materialize() {
        let mut crdt = EntityCrdt::new("task", "peer-1");
        crdt.set("rec-1", "title", json!("Buy milk"));
        crdt.set("rec-1", "done", json!(false));
        let state = crdt.materialize();
        assert_eq!(state["title"], "Buy milk");
        assert_eq!(state["done"], false);
    }

    #[test]
    fn test_lww_conflict_resolution() {
        let mut crdt = EntityCrdt::new("task", "peer-1");
        crdt.set("rec-1", "title", json!("Local version"));

        // Remote op with higher Lamport wins
        let remote_op = CrdtOp {
            entity_id: "rec-1".into(),
            entity: "task".into(),
            op: CrdtOpKind::Set,
            field: "title".into(),
            value: Some(json!("Remote version")),
            lamport: 999,
            peer_id: "peer-2".into(),
        };
        crdt.apply_remote(&remote_op);
        assert_eq!(crdt.materialize()["title"], "Remote version");
    }

    #[test]
    fn test_drain_pending() {
        let mut crdt = EntityCrdt::new("task", "peer-1");
        crdt.set("rec-1", "title", json!("Test"));
        let pending = crdt.drain_pending();
        assert_eq!(pending.len(), 1);
        assert!(crdt.drain_pending().is_empty());
    }
}
