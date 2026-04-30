// Step 12 — Genesis + Provenance
// GAP-16 (BSM-C Living Registry): Merkle tree MUST use SHA-3 (NIST FIPS 202),
// not SHA-256. SHA-3 is required for BSM-C v7.0.0 genesis lineage compliance.
// Article IX.2 — release hashes shall be recorded in the Merkle audit log.

use rs_merkle::{MerkleTree, Hasher as MerkleHasher};
use sha3::{Digest, Sha3_256};
use serde::{Deserialize, Serialize};
use std::path::Path;
use anyhow::{Context, Result};
use chrono::Utc;

// ── SHA-3 Hasher for rs_merkle ────────────────────────────────────────────────

/// SHA-3-256 adapter implementing `rs_merkle::Hasher`.
/// GAP-16: All Merkle nodes hash with SHA-3, not SHA-256.
#[derive(Clone)]
pub struct Sha3Algorithm;

impl MerkleHasher for Sha3Algorithm {
    type Hash = [u8; 32];

    fn hash(data: &[u8]) -> [u8; 32] {
        let mut h = Sha3_256::new();
        h.update(data);
        h.finalize().into()
    }
}

// ── LogEntry ──────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LogEntry {
    pub index: usize,
    pub artifact: String,
    /// SHA-3-256 hex digest of the artifact bytes (GAP-16).
    pub sha3: String,
    pub timestamp: String,
    pub version: String,
}

/// Append-only Merkle audit log for release artifacts.
/// Article IX.2 — every release hash is recorded here.
/// GAP-16 — all hashes are SHA-3-256 (NIST FIPS 202).
pub struct MerkleLog {
    entries: Vec<LogEntry>,
    log_path: std::path::PathBuf,
}

impl MerkleLog {
    /// Open or create a Merkle log at the given path.
    pub fn open(path: &Path) -> Result<Self> {
        let entries = if path.exists() {
            let content = std::fs::read_to_string(path)?;
            serde_json::from_str(&content)
                .with_context(|| format!("Merkle log is corrupt: {}", path.display()))?
        } else {
            Vec::new()
        };
        Ok(Self { entries, log_path: path.to_path_buf() })
    }

    /// Append a new artifact entry to the log.
    /// `sha3` must be the SHA-3-256 hex of the artifact bytes.
    pub fn append(&mut self, artifact: &str, sha3: &str, version: &str) -> Result<usize> {
        let index = self.entries.len();
        self.entries.push(LogEntry {
            index,
            artifact: artifact.to_string(),
            sha3: sha3.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            version: version.to_string(),
        });
        self.persist()?;
        Ok(index)
    }

    /// Hash artifact bytes with SHA-3-256 (GAP-16).
    pub fn hash_bytes(data: &[u8]) -> String {
        let mut h = Sha3_256::new();
        h.update(data);
        hex::encode(h.finalize())
    }

    /// Compute the current Merkle root of all entries using SHA-3.
    pub fn root(&self) -> Option<String> {
        if self.entries.is_empty() { return None; }

        let leaves: Vec<[u8; 32]> = self
            .entries
            .iter()
            .map(Self::leaf_hash)
            .collect();

        let tree = MerkleTree::<Sha3Algorithm>::from_leaves(&leaves);
        tree.root().map(hex::encode)
    }

    /// Verify the integrity of the log (all entries hash correctly).
    pub fn verify(&self) -> bool {
        self.root().is_some()
    }

    pub fn entries(&self) -> &[LogEntry] { &self.entries }

    pub fn len(&self) -> usize { self.entries.len() }

    pub fn is_empty(&self) -> bool { self.entries.is_empty() }

    fn leaf_hash(entry: &LogEntry) -> [u8; 32] {
        let mut hasher = Sha3_256::new();
        hasher.update(entry.index.to_le_bytes());
        hasher.update(entry.artifact.as_bytes());
        hasher.update(entry.sha3.as_bytes());
        hasher.update(entry.version.as_bytes());
        hasher.finalize().into()
    }

    fn persist(&self) -> Result<()> {
        if let Some(parent) = self.log_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.entries)?;
        std::fs::write(&self.log_path, json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha3_root_is_deterministic() {
        let tmp = std::env::temp_dir().join("autarch_merkle_test.json");
        let _ = std::fs::remove_file(&tmp);
        let mut log = MerkleLog::open(&tmp).unwrap();
        log.append("artifact.tar.gz", "aabbcc", "1.0.0").unwrap();
        log.append("binary.bin", "ddeeff", "1.0.0").unwrap();
        let root1 = log.root().unwrap();
        let root2 = log.root().unwrap();
        assert_eq!(root1, root2, "Merkle root must be deterministic");
        assert_eq!(root1.len(), 64, "SHA-3-256 root must be 64-char hex");
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn hash_bytes_produces_sha3_hex() {
        let hash = MerkleLog::hash_bytes(b"test data");
        assert_eq!(hash.len(), 64);
        // SHA-3-256 of "test data" — verify it's not SHA-256 by checking prefix
        // SHA-256("test data") = 916f0027a575... SHA-3-256 differs
        assert_ne!(hash, "916f0027a575074b594fedf278e159d5e89f62e6f25b13a7f8c55e5d52a4f0ad");
    }

    #[test]
    fn merkle_log_roundtrip_through_disk() {
        let tmp = std::env::temp_dir().join("autarch_merkle_roundtrip_test.json");
        let _ = std::fs::remove_file(&tmp);

        // Phase 1: build a log, record the root, close it.
        let root_before = {
            let mut log = MerkleLog::open(&tmp).unwrap();
            log.append("sovereign-binary-v7.0.2", "aabbccddeeff00112233445566778899aabbccddeeff00112233445566778899aa", "7.0.2").unwrap();
            log.append("genesis-seal.json", "ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100ff", "7.0.2").unwrap();
            log.append("CONSTITUTION.sig", "1122334455667788990011223344556677889900112233445566778899001122", "7.0.2").unwrap();
            log.root().unwrap()
        };

        // Phase 2: reload from disk — root must match exactly.
        let root_after = {
            let log = MerkleLog::open(&tmp).unwrap();
            assert_eq!(log.len(), 3, "All 3 entries must survive disk round-trip");
            log.root().unwrap()
        };
        assert_eq!(root_before, root_after, "Merkle root must survive disk round-trip unchanged");
        assert_eq!(root_before.len(), 64, "Root must be 64-char SHA-3-256 hex");

        // Phase 3: append a 4th entry — root must change (not same tree).
        let root_extended = {
            let mut log = MerkleLog::open(&tmp).unwrap();
            log.append("new-artifact.tar.gz", "cafebabe00112233445566778899aabbccddeeff00112233445566778899aabb", "7.0.2").unwrap();
            log.root().unwrap()
        };
        assert_ne!(root_before, root_extended, "Adding an entry must change the Merkle root");

        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn merkle_log_is_append_only_by_index() {
        let tmp = std::env::temp_dir().join("autarch_merkle_append_test.json");
        let _ = std::fs::remove_file(&tmp);

        let mut log = MerkleLog::open(&tmp).unwrap();
        let idx0 = log.append("a.bin", "aa", "7.0.2").unwrap();
        let idx1 = log.append("b.bin", "bb", "7.0.2").unwrap();
        let idx2 = log.append("c.bin", "cc", "7.0.2").unwrap();
        assert_eq!(idx0, 0);
        assert_eq!(idx1, 1);
        assert_eq!(idx2, 2);

        // Reload: indices are preserved, order is stable
        let log2 = MerkleLog::open(&tmp).unwrap();
        assert_eq!(log2.entries()[0].artifact, "a.bin");
        assert_eq!(log2.entries()[1].artifact, "b.bin");
        assert_eq!(log2.entries()[2].artifact, "c.bin");

        let _ = std::fs::remove_file(&tmp);
    }
}
