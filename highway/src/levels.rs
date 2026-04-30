// AUTARCH Sovereign — Intelligence Levels
// Five-Level Stack: L0 Raw Intent → L4 Binary Artifact
// BSM-C v7.0.0: SHA-3-256 packet sealing at every interchange (GAP-16).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use uuid::Uuid;

/// The five intelligence processing levels of the A.I. Highway.
///
/// Packets always travel upward (L0 → L4); downward movement is forbidden.
/// Adjacent-level jumps are enforced — a packet at L0 cannot skip to L3+.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum IntelligenceLevel {
    /// Raw human or AI text input — completely unstructured.
    L0RawIntent = 0,
    /// Parsed intent: namespace, action, and parameter map extracted.
    L1StructuredIntent = 1,
    /// BSM-C token stream — the proprietary token representation.
    L2BsmCTokens = 2,
    /// Abstract Syntax Tree with full semantic annotations.
    L3SemanticAst = 3,
    /// Compiled Rust code or executable binary artifact.
    L4BinaryArtifact = 4,
}

impl IntelligenceLevel {
    /// Numeric ordinal (0‥4).
    #[inline]
    pub fn ordinal(&self) -> u8 {
        self.clone() as u8
    }

    /// Human-readable short name used in logs and metrics.
    pub fn label(&self) -> &'static str {
        match self {
            Self::L0RawIntent => "L0:RawIntent",
            Self::L1StructuredIntent => "L1:StructuredIntent",
            Self::L2BsmCTokens => "L2:BsmCTokens",
            Self::L3SemanticAst => "L3:SemanticAst",
            Self::L4BinaryArtifact => "L4:BinaryArtifact",
        }
    }

    /// Returns the next level up, or `None` if already at L4.
    pub fn next(&self) -> Option<Self> {
        match self {
            Self::L0RawIntent => Some(Self::L1StructuredIntent),
            Self::L1StructuredIntent => Some(Self::L2BsmCTokens),
            Self::L2BsmCTokens => Some(Self::L3SemanticAst),
            Self::L3SemanticAst => Some(Self::L4BinaryArtifact),
            Self::L4BinaryArtifact => None,
        }
    }

    /// Returns `true` when `target` is reachable from `self` in a single
    /// interchange step (adjacent levels only).
    pub fn can_transition_to(&self, target: &Self) -> bool {
        self.next().as_ref() == Some(target)
    }

    /// Build the ordered chain of levels needed to go from `self` to `target`.
    /// Returns an error string if the transition is illegal (backwards or same).
    pub fn transition_path(&self, target: &Self) -> Result<Vec<Self>, String> {
        if self >= target {
            return Err(format!(
                "Cannot lower or stay at same level: {} → {}",
                self.label(),
                target.label()
            ));
        }
        let mut path = Vec::new();
        let mut current = self.clone();
        while &current != target {
            match current.next() {
                Some(next) => {
                    path.push(next.clone());
                    current = next;
                }
                None => {
                    return Err(format!(
                        "Reached L4 before arriving at target {}",
                        target.label()
                    ));
                }
            }
        }
        Ok(path)
    }
}

impl std::fmt::Display for IntelligenceLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

// ─── Packet ──────────────────────────────────────────────────────────────────

/// Minimum sovereignty score for a packet to pass the TollGate.
pub const MIN_SOVEREIGNTY_SCORE: u8 = 80;

/// A unit of work travelling through the A.I. Highway.
///
/// Packets are **RAM-only** — they are never serialised to disk by the highway
/// itself (Zero-Trace Protocol).  Callers may persist them, but only if they
/// hold explicit permission outside this crate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    /// Unique packet identifier.
    pub id: Uuid,

    /// Current intelligence level of the payload.
    pub level: IntelligenceLevel,

    /// The actual content at the current level (JSON-value for flexibility).
    pub payload: serde_json::Value,

    /// AUTARCH namespace — must be non-empty and free of banned providers.
    pub namespace: String,

    /// Sovereignty score 0–100.  Packets below [`MIN_SOVEREIGNTY_SCORE`] are
    /// rejected at every TollGate.
    pub sovereignty_score: u8,

    /// SHA-3-256 integrity seal applied after each interchange transform.
    /// `None` before first seal; `Some(hex)` once sealed (BSM-C v7.0.0, GAP-16).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seal_sha3: Option<String>,

    /// Wall-clock creation time (UTC, not persisted by the highway).
    pub timestamp: DateTime<Utc>,

    /// Shared correlation token for end-to-end tracing within a request.
    pub trace_id: Uuid,
}

impl Packet {
    /// Create a new L0 packet ready for highway entry.
    pub fn new_l0(namespace: impl Into<String>, raw_text: impl Into<String>) -> Self {
        let text = raw_text.into();
        Self {
            id: Uuid::new_v4(),
            level: IntelligenceLevel::L0RawIntent,
            payload: serde_json::Value::String(text),
            namespace: namespace.into(),
            sovereignty_score: 100,
            seal_sha3: None,
            timestamp: Utc::now(),
            trace_id: Uuid::new_v4(),
        }
    }

    /// Clone this packet, replacing the level and payload while keeping all
    /// other identity fields intact (id, namespace, sovereignty_score, trace_id).
    /// The new packet starts unsealed — call [`Packet::seal`] after transform.
    pub fn with_level(&self, new_level: IntelligenceLevel, new_payload: serde_json::Value) -> Self {
        Self {
            id: self.id,
            level: new_level,
            payload: new_payload,
            namespace: self.namespace.clone(),
            sovereignty_score: self.sovereignty_score,
            seal_sha3: None, // seal is invalidated on level change; caller must re-seal
            timestamp: Utc::now(),
            trace_id: self.trace_id,
        }
    }

    /// Compute and store the SHA-3-256 integrity seal for this packet.
    ///
    /// The seal covers `id | namespace | level_ordinal | payload_json`.
    /// BSM-C v7.0.0, GAP-16: all interchange outputs MUST be sealed.
    pub fn seal(&mut self) {
        let payload_str = self.payload.to_string();
        let input = format!(
            "{}|{}|{}|{}",
            self.id,
            self.namespace,
            self.level.ordinal(),
            payload_str,
        );
        let mut hasher = Sha3_256::new();
        hasher.update(input.as_bytes());
        let hash = hasher.finalize();
        self.seal_sha3 = Some(hash.iter().map(|b| format!("{b:02x}")).collect());
    }

    /// Verify the SHA-3-256 seal is still valid for the current packet state.
    ///
    /// Returns `true` if the seal matches, `false` if absent or tampered.
    pub fn verify_seal(&self) -> bool {
        let Some(ref stored) = self.seal_sha3 else {
            return false;
        };
        let payload_str = self.payload.to_string();
        let input = format!(
            "{}|{}|{}|{}",
            self.id,
            self.namespace,
            self.level.ordinal(),
            payload_str,
        );
        let mut hasher = Sha3_256::new();
        hasher.update(input.as_bytes());
        let expected: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        // Constant-time comparison to prevent timing side-channels.
        if stored.len() != expected.len() {
            return false;
        }
        let mut diff: u8 = 0;
        for (a, b) in stored.bytes().zip(expected.bytes()) {
            diff |= a ^ b;
        }
        diff == 0
    }

    /// Returns `true` if the payload is non-null and non-empty string.
    pub fn has_payload(&self) -> bool {
        match &self.payload {
            serde_json::Value::Null => false,
            serde_json::Value::String(s) => !s.is_empty(),
            _ => true,
        }
    }
}

// ─── LevelTransition ─────────────────────────────────────────────────────────

/// Records a completed level transition for audit / metrics purposes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelTransition {
    pub packet_id: Uuid,
    pub trace_id: Uuid,
    pub from: IntelligenceLevel,
    pub to: IntelligenceLevel,
    pub at: DateTime<Utc>,
    pub duration_us: u64,
}

impl LevelTransition {
    pub fn new(
        packet_id: Uuid,
        trace_id: Uuid,
        from: IntelligenceLevel,
        to: IntelligenceLevel,
        duration_us: u64,
    ) -> Self {
        Self {
            packet_id,
            trace_id,
            from,
            to,
            at: Utc::now(),
            duration_us,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_ordering() {
        assert!(IntelligenceLevel::L0RawIntent < IntelligenceLevel::L4BinaryArtifact);
        assert!(IntelligenceLevel::L2BsmCTokens > IntelligenceLevel::L1StructuredIntent);
    }

    #[test]
    fn transition_path_l0_to_l4() {
        let path = IntelligenceLevel::L0RawIntent
            .transition_path(&IntelligenceLevel::L4BinaryArtifact)
            .unwrap();
        assert_eq!(path.len(), 4);
        assert_eq!(path[0], IntelligenceLevel::L1StructuredIntent);
        assert_eq!(path[3], IntelligenceLevel::L4BinaryArtifact);
    }

    #[test]
    fn illegal_downward_transition() {
        let result = IntelligenceLevel::L3SemanticAst
            .transition_path(&IntelligenceLevel::L1StructuredIntent);
        assert!(result.is_err());
    }

    #[test]
    fn packet_has_payload() {
        let p = Packet::new_l0("autarch.test", "hello highway");
        assert!(p.has_payload());
    }
}
