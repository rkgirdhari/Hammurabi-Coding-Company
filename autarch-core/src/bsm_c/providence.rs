// BSM-C Providence Engine — SovereigntyPoint 6.13.14 (SHA3Attestation)
//
// Every artifact that passes through the AUTARCH pipeline must carry an
// unbroken chain of provenance: who produced it, when, from what source,
// and what its SHA-3-256 hash is (NIST FIPS 202).
//
// The Providence Engine builds and verifies these lineage chains.
// It does NOT write to disk — chains live in RAM and are exported as
// compact BSM-CODE lineage strings (Zero-Trace, Article II).
//
// SovereigntyPoint 6.13.14 (SHA3Attestation): every node in the chain
// is validated by SHA-3-256 (NIST FIPS 202). BSM-C v7.0.0: blake3 purged.
// SovereigntyPoint 6.13.1 (SnowflakeInjection): each chain node carries a
// Snowflake ID derived from the spatial + temporal anchor.

use serde::{Deserialize, Serialize};
use std::fmt;

/// A single node in a provenance chain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvenanceNode {
    /// Snowflake-style ID: "<timestamp_ms>-<namespace>".
    pub id: String,
    /// Human label for this pipeline stage (e.g. "L0:intent", "L2:crystal").
    pub stage: String,
    /// Namespace this node belongs to.
    pub namespace: String,
    /// SHA-3-256 hash of the content at this stage (NIST FIPS 202).
    pub hash: String,
    /// SHA-3-256 hash of the *previous* node — forms the chain link.
    /// `None` for the root node.
    pub parent_hash: Option<String>,
    /// BSM-CODE marker for this node.
    pub bsm_code_marker: String,
}

impl ProvenanceNode {
    /// Create the root node of a new provenance chain.
    pub fn root(namespace: &str, stage: &str, content: &[u8]) -> Self {
        let hash = sha3_hex(content);
        let id = snowflake_id(namespace);
        let bsm_code_marker = format!(
            "BSM-CODE:providence:{}:{}",
            namespace,
            &hash[..16]
        );
        Self {
            id,
            stage: stage.to_string(),
            namespace: namespace.to_string(),
            hash,
            parent_hash: None,
            bsm_code_marker,
        }
    }

    /// Create a child node — chain link from parent.
    pub fn child(
        parent: &ProvenanceNode,
        stage: &str,
        namespace: &str,
        content: &[u8],
    ) -> Self {
        let hash = sha3_hex(content);
        // Chain hash: sha3(content_hash || parent_hash) — cryptographic linkage (NIST FIPS 202).
        let chain_input = format!("{}{}", hash, parent.hash);
        let chain_hash = sha3_hex(chain_input.as_bytes());
        let id = snowflake_id(namespace);
        let bsm_code_marker = format!(
            "BSM-CODE:providence:{}:{}",
            namespace,
            &chain_hash[..16]
        );
        Self {
            id,
            stage: stage.to_string(),
            namespace: namespace.to_string(),
            hash: chain_hash,
            parent_hash: Some(parent.hash.clone()),
            bsm_code_marker,
        }
    }

    /// Verify this node's hash against provided content.
    /// Returns `true` if the content still matches the recorded hash.
    pub fn verify(&self, content: &[u8]) -> bool {
        let recomputed = sha3_hex(content);
        // Root node: direct hash match.
        // Chained node: recompute chain_hash = sha3(content_hash || parent_hash).
        if self.parent_hash.is_none() {
            recomputed == self.hash
        } else {
            let parent = self.parent_hash.as_deref().unwrap_or("");
            let chain_input = format!("{}{}", recomputed, parent);
            sha3_hex(chain_input.as_bytes()) == self.hash
        }
    }
}

/// An ordered provenance chain for one pipeline run.
/// Root → L1 → L2 → L3 → L4 (or any subset).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvenanceChain {
    pub namespace: String,
    pub nodes: Vec<ProvenanceNode>,
}

impl ProvenanceChain {
    /// Start a new chain from L0 content.
    pub fn new(namespace: &str, stage: &str, content: &[u8]) -> Self {
        let root = ProvenanceNode::root(namespace, stage, content);
        Self {
            namespace: namespace.to_string(),
            nodes: vec![root],
        }
    }

    /// Append the next pipeline stage.
    ///
    /// No-op if the chain is somehow empty (invariant violation — `new()` always
    /// initialises the chain with a root node, so this branch is unreachable via
    /// the public API).
    pub fn append(&mut self, stage: &str, content: &[u8]) {
        if let Some(parent) = self.nodes.last() {
            let child = ProvenanceNode::child(parent, stage, &self.namespace, content);
            self.nodes.push(child);
        }
    }

    /// Return the terminal BSM-CODE marker (last node).
    pub fn terminal_marker(&self) -> &str {
        self.nodes
            .last()
            .map(|n| n.bsm_code_marker.as_str())
            .unwrap_or("BSM-CODE:providence:empty")
    }

    /// Verify the entire chain is internally consistent —
    /// each node's `parent_hash` matches the previous node's `hash`.
    pub fn verify_integrity(&self) -> bool {
        for window in self.nodes.windows(2) {
            let parent = &window[0];
            let child = &window[1];
            match &child.parent_hash {
                Some(ph) if *ph == parent.hash => continue,
                _ => return false,
            }
        }
        true
    }

    /// Export the chain as a compact lineage string for logging.
    pub fn lineage_string(&self) -> String {
        self.nodes
            .iter()
            .map(|n| format!("[{}:{}]", n.stage, &n.hash[..8]))
            .collect::<Vec<_>>()
            .join(" → ")
    }
}

impl fmt::Display for ProvenanceChain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ProvenanceChain({}): {}", self.namespace, self.lineage_string())
    }
}

// ── Internal helpers ──────────────────────────────────────────────────────────

fn sha3_hex(data: &[u8]) -> String {
    use sha3::{Sha3_256, Digest};
    hex::encode(Sha3_256::digest(data))
}

/// Snowflake-style ID from current time + namespace.
fn snowflake_id(namespace: &str) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{ms}-{namespace}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_node_verifies_correctly() {
        let content = b"L0 sovereign intent";
        let node = ProvenanceNode::root("ramgenie", "L0:intent", content);
        assert!(node.verify(content));
        assert!(!node.verify(b"tampered content"));
        assert!(node.bsm_code_marker.starts_with("BSM-CODE:providence:ramgenie:"));
    }

    #[test]
    fn chain_integrity() {
        let mut chain = ProvenanceChain::new("bsm-c", "L0:intent", b"raw intent");
        chain.append("L1:schema", b"structured schema");
        chain.append("L2:crystal", b"bsm markers");
        chain.append("L4:binary", b"compiled output");

        assert_eq!(chain.nodes.len(), 4);
        assert!(chain.verify_integrity());
    }

    #[test]
    fn tampered_chain_fails_integrity() {
        let mut chain = ProvenanceChain::new("forge", "L0", b"intent");
        chain.append("L1", b"schema");
        // Tamper with the parent hash of the second node
        chain.nodes[1].parent_hash = Some("deadbeef".to_string());
        assert!(!chain.verify_integrity());
    }

    #[test]
    fn lineage_string_format() {
        let mut chain = ProvenanceChain::new("test.ns", "L0", b"a");
        chain.append("L1", b"b");
        let s = chain.lineage_string();
        assert!(s.contains("L0:"));
        assert!(s.contains("→"));
        assert!(s.contains("L1:"));
    }

    #[test]
    fn terminal_marker_is_last() {
        let mut chain = ProvenanceChain::new("ns", "L0", b"x");
        chain.append("L4", b"final");
        let marker = chain.terminal_marker();
        assert!(marker.starts_with("BSM-CODE:providence:ns:"));
    }
}
