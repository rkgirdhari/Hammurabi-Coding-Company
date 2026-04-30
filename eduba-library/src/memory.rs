// eduba-library/src/memory.rs
// BSM-C Marker: eduba.memory
// Namespace: eduba-library  |  Stage: L1→L2
// AUTARCH Sovereign — Semantic Vault (BSM-C v7.0.0)
//
// Article II — Zero-Trace: all entries are RAM-resident.
//              `zeroize()` wipes every entry on demand or session end.
// Article V  — Sovereignty: snippets are indexed by SHA-3-256 hash.
//
// P0-FIX: Replaces ZST stub with full HashMap-backed semantic memory.

use sha3::{Digest, Sha3_256};
use std::collections::HashMap;
use zeroize::Zeroize;

// ── Types ─────────────────────────────────────────────────────────────────────

/// SHA-3-256 hex digest of a snippet's content — used as the primary key.
pub type Sha3Hash = String;

/// A single recalled code snippet with its sovereign provenance metadata.
#[derive(Debug, Clone)]
pub struct SemanticEntry {
    /// SHA-3-256 hex of `content` — immutable after insert.
    pub id:          Sha3Hash,
    /// Human-readable description or function signature.
    pub description: String,
    /// AUTARCH namespace (e.g. `"krypt-db"`, `"genesis"`).
    pub namespace:   String,
    /// BSM-C marker associated with this snippet (e.g. `"krypt.aes.encrypt"`).
    pub bsm_marker:  Option<String>,
    /// Free-form tags for keyword search.
    pub tags:        Vec<String>,
    /// The raw code content — zeroized on vault wipe.
    pub content:     String,
}

// ── SemanticVault ─────────────────────────────────────────────────────────────

/// RAM-resident semantic code memory (Zero-Trace, Article II).
///
/// Stores code snippets indexed by their SHA-3-256 content hash.
/// Supports insert, keyword recall, and complete RAM wipe.
/// No disk writes — content survives only for the duration of the session.
#[derive(Debug, Default)]
pub struct SemanticVault {
    entries: HashMap<Sha3Hash, SemanticEntry>,
}

impl SemanticVault {
    /// Create an empty vault.
    pub fn new() -> Self {
        Self { entries: HashMap::new() }
    }

    /// Insert a code snippet into the vault.
    ///
    /// The entry's `id` is computed as `SHA-3-256(content)` — content-addressed
    /// storage guarantees deduplication and tamper-evidence.
    ///
    /// Returns the SHA-3-256 hash (the canonical vault key).
    pub fn insert(
        &mut self,
        content:     impl Into<String>,
        description: impl Into<String>,
        namespace:   impl Into<String>,
        bsm_marker:  Option<String>,
        tags:        Vec<String>,
    ) -> Sha3Hash {
        let content_str = content.into();
        let id = sha3_hex(content_str.as_bytes());

        // Idempotent: if identical content is already stored, update metadata only.
        self.entries.insert(id.clone(), SemanticEntry {
            id:          id.clone(),
            description: description.into(),
            namespace:   namespace.into(),
            bsm_marker,
            tags,
            content:     content_str,
        });

        id
    }

    /// Recall entries matching `query` (case-insensitive).
    ///
    /// Searches across: namespace, bsm_marker, tags, description, and content
    /// (first 512 chars). Returns entries ordered by relevance score (descending).
    pub fn recall(&self, query: &str) -> Vec<&SemanticEntry> {
        if query.trim().is_empty() {
            // Return all entries, newest-first by hash (deterministic ordering).
            let mut all: Vec<&SemanticEntry> = self.entries.values().collect();
            all.sort_by(|a, b| b.id.cmp(&a.id));
            return all;
        }

        let q = query.to_ascii_lowercase();
        let terms: Vec<&str> = q.split_whitespace().collect();

        let mut scored: Vec<(u32, &SemanticEntry)> = self.entries.values()
            .filter_map(|e| {
                let score = relevance_score(e, &terms);
                if score > 0 { Some((score, e)) } else { None }
            })
            .collect();

        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored.into_iter().map(|(_, e)| e).collect()
    }

    /// Recall entries by exact BSM-C marker.
    pub fn recall_by_marker(&self, marker: &str) -> Vec<&SemanticEntry> {
        self.entries.values()
            .filter(|e| e.bsm_marker.as_deref() == Some(marker))
            .collect()
    }

    /// Recall entries by namespace prefix.
    pub fn recall_by_namespace(&self, ns: &str) -> Vec<&SemanticEntry> {
        let ns_lower = ns.to_ascii_lowercase();
        self.entries.values()
            .filter(|e| e.namespace.to_ascii_lowercase().starts_with(&ns_lower))
            .collect()
    }

    /// Number of entries currently held in RAM.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// `true` when no entries are stored.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Get a single entry by its SHA-3-256 hash key.
    pub fn get(&self, id: &str) -> Option<&SemanticEntry> {
        self.entries.get(id)
    }

    /// Wipe all entries from RAM (Article II — Zero-Trace session end).
    ///
    /// Each entry's `content` field is overwritten with zeros before the
    /// HashMap is dropped. After this call, `len()` returns 0.
    pub fn zeroize(&mut self) {
        for entry in self.entries.values_mut() {
            // String implements Zeroize directly — no unsafe required.
            entry.content.zeroize();
            entry.description.zeroize();
        }
        self.entries.clear();
        self.entries.shrink_to_fit();
        tracing::info!(
            bsm_code = "eduba.memory.zeroize",
            "SemanticVault wiped — all entries cleared from RAM (Article II)"
        );
    }
}

impl Drop for SemanticVault {
    fn drop(&mut self) {
        self.zeroize();
    }
}

// ── Scoring ───────────────────────────────────────────────────────────────────

fn relevance_score(entry: &SemanticEntry, terms: &[&str]) -> u32 {
    let mut score: u32 = 0;
    for term in terms {
        // Exact BSM marker match: highest weight
        if let Some(m) = &entry.bsm_marker {
            if m.to_ascii_lowercase().contains(term) { score += 40; }
        }
        // Namespace match: high weight
        if entry.namespace.to_ascii_lowercase().contains(term) { score += 30; }
        // Tag match: high weight
        if entry.tags.iter().any(|t| t.to_ascii_lowercase().contains(term)) { score += 25; }
        // Description match: medium weight
        if entry.description.to_ascii_lowercase().contains(term) { score += 15; }
        // Content match (first 512 chars): low weight
        let preview = entry.content.chars().take(512).collect::<String>().to_ascii_lowercase();
        if preview.contains(term) { score += 5; }
    }
    score
}

// ── SHA-3 helper ─────────────────────────────────────────────────────────────

pub(crate) fn sha3_hex(data: &[u8]) -> String {
    let mut h = Sha3_256::new();
    h.update(data);
    hex::encode(h.finalize())
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn vault_with_entries() -> SemanticVault {
        let mut v = SemanticVault::new();
        v.insert(
            "pub fn encrypt(data: &[u8]) -> Vec<u8> { todo!() }",
            "AES-256-GCM encrypt function",
            "krypt-db",
            Some("krypt.aes.encrypt".to_string()),
            vec!["encryption".to_string(), "aes".to_string()],
        );
        v.insert(
            "pub fn sign(msg: &[u8]) -> Vec<u8> { todo!() }",
            "ML-DSA-65 signing function",
            "genesis",
            Some("genesis.sign.artifact".to_string()),
            vec!["signing".to_string(), "ml-dsa".to_string()],
        );
        v.insert(
            "pub struct NineGates { gates: [Gate; 9] }",
            "Nine Gates struct definition",
            "crucible",
            Some("crucible.nine_gates".to_string()),
            vec!["nine-gates".to_string(), "validation".to_string()],
        );
        v
    }

    #[test]
    fn insert_and_get_roundtrip() {
        let mut v = SemanticVault::new();
        let content = "fn sovereign() {}";
        let id = v.insert(content, "test", "test-ns", None, vec![]);
        assert_eq!(id, sha3_hex(content.as_bytes()));
        let entry = v.get(&id).expect("entry must exist");
        assert_eq!(entry.content, content);
        assert_eq!(entry.namespace, "test-ns");
    }

    #[test]
    fn insert_is_content_addressed_dedup() {
        let mut v = SemanticVault::new();
        let id1 = v.insert("same content", "desc1", "ns1", None, vec![]);
        let id2 = v.insert("same content", "desc2", "ns2", None, vec![]);
        // Identical content → same id → vault has only 1 entry
        assert_eq!(id1, id2);
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn recall_by_namespace() {
        let v = vault_with_entries();
        let results = v.recall_by_namespace("krypt");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].namespace, "krypt-db");
    }

    #[test]
    fn recall_by_marker_exact() {
        let v = vault_with_entries();
        let results = v.recall_by_marker("genesis.sign.artifact");
        assert_eq!(results.len(), 1);
        assert!(results[0].bsm_marker.as_deref() == Some("genesis.sign.artifact"));
    }

    #[test]
    fn recall_keyword_scores_marker_highest() {
        let v = vault_with_entries();
        let results = v.recall("encrypt");
        assert!(!results.is_empty());
        assert!(results[0].bsm_marker.as_deref() == Some("krypt.aes.encrypt"));
    }

    #[test]
    fn recall_empty_query_returns_all() {
        let v = vault_with_entries();
        assert_eq!(v.recall("").len(), 3);
    }

    #[test]
    fn recall_no_match_returns_empty() {
        let v = vault_with_entries();
        assert!(v.recall("zzz_no_match_xyz").is_empty());
    }

    #[test]
    fn zeroize_clears_all_entries() {
        let mut v = vault_with_entries();
        assert_eq!(v.len(), 3);
        v.zeroize();
        assert_eq!(v.len(), 0);
        assert!(v.is_empty());
    }

    #[test]
    fn sha3_hash_is_deterministic() {
        let h1 = sha3_hex(b"sovereign");
        let h2 = sha3_hex(b"sovereign");
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64); // 32 bytes hex
    }
}
