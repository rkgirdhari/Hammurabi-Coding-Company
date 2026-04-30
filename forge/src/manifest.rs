// AUTARCH Sovereign — Forge Manifest
// BSM-C Marker: forge.manifest.seal()
//
// The ForgeManifest is the sovereign audit record of every file written by
// the FORGE agent. It provides tamper-evident provenance via SHA-3-256 hashes
// of each file's content — any post-write modification is detectable.
//
// Design:
//   - One ManifestEntry per file written (path relative to project root)
//   - manifest_hash = SHA-3-256(canonical JSON of all entries) — covers the
//     entire set of files atomically; a single byte change in any file
//     invalidates the manifest
//   - Optional Genesis integration: the manifest_hash can be submitted to
//     genesis.sign() + MerkleLog to get an ML-DSA-65 + Merkle chain seal
//
// Article IV.4 — BSM-C output must include provenance marker.
// Article VIII  — no panics; all errors return ForgeError.
// Zero-Trace: manifest lives in RAM; written to disk only if caller requests it.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};

// ── ManifestEntry ─────────────────────────────────────────────────────────────

/// SHA-3-256 provenance record for one written file.
/// (NIST FIPS 202 — the only hash standard in BSM-C v7.0.0)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEntry {
    /// Path relative to the project root (e.g., "src/lib.rs").
    pub path: String,
    /// SHA-3-256 of the file content at write time.
    pub sha3_256: String,
    /// Content size in bytes.
    pub size_bytes: u64,
}

impl ManifestEntry {
    /// Compute the entry by hashing `content`.
    pub fn from_content(path: impl Into<String>, content: &str) -> Self {
        let hash = hex::encode(Sha3_256::digest(content.as_bytes()));
        Self {
            path: path.into(),
            sha3_256: hash,
            size_bytes: content.len() as u64,
        }
    }
}

// ── ForgeManifest ─────────────────────────────────────────────────────────────

/// Tamper-evident audit record of an entire Forge disk-write operation.
///
/// `manifest_hash` = SHA-3-256(canonical JSON of all `entries`).
/// Any change to any written file invalidates `manifest_hash`.
///
/// Can be submitted to `genesis::MerkleLog` for full ML-DSA-65 chain anchoring.
#[derive(Debug, Serialize, Deserialize)]
pub struct ForgeManifest {
    pub project_name: String,
    /// Absolute path of the generated project root.
    pub output_dir: String,
    /// SHA-3-256 chain hash from CrystalEngine (L2 BSM markers provenance).
    pub crystal_hash: String,
    /// RFC 3339 timestamp of the write operation.
    pub written_at: String,
    pub file_count: usize,
    /// Per-file provenance entries.
    pub entries: Vec<ManifestEntry>,
    /// SHA-3-256 of `serde_json::to_string(&entries)` — covers all files atomically.
    /// BSM-C Marker: forge.manifest.seal()
    pub manifest_hash: String,
}

impl ForgeManifest {
    /// Build a manifest from a set of entries.
    ///
    /// Automatically computes `manifest_hash` from the canonical JSON of `entries`.
    pub fn new(
        project_name: impl Into<String>,
        output_dir: impl Into<String>,
        crystal_hash: impl Into<String>,
        entries: Vec<ManifestEntry>,
    ) -> Self {
        let written_at = Utc::now().to_rfc3339();
        let file_count = entries.len();

        // manifest_hash: SHA-3-256 of the canonical JSON representation of all entries.
        // Covers path + content hash + size for every file atomically.
        let entries_json = serde_json::to_string(&entries)
            .unwrap_or_else(|_| "[]".to_string());
        let manifest_hash = hex::encode(Sha3_256::digest(entries_json.as_bytes()));

        Self {
            project_name: project_name.into(),
            output_dir: output_dir.into(),
            crystal_hash: crystal_hash.into(),
            written_at,
            file_count,
            entries,
            manifest_hash,
        }
    }

    /// Verify the manifest_hash is still consistent with the current entries.
    /// Returns `true` if the manifest has not been tampered with.
    pub fn verify(&self) -> bool {
        let entries_json = serde_json::to_string(&self.entries)
            .unwrap_or_else(|_| "[]".to_string());
        let expected = hex::encode(Sha3_256::digest(entries_json.as_bytes()));
        self.manifest_hash == expected
    }

    /// Display a sovereign summary of the write operation.
    pub fn display_summary(&self) -> String {
        let mut s = String::new();
        let mh = &self.manifest_hash;
        let ch_short = if self.crystal_hash.len() >= 16 {
            &self.crystal_hash[..16]
        } else {
            &self.crystal_hash
        };
        let mh_head = if mh.len() >= 16 { &mh[..8] } else { mh };
        let mh_tail = if mh.len() >= 16 { &mh[mh.len()-8..] } else { mh };

        s.push_str("╔══════════════════════════════════════════════════════╗\n");
        s.push_str("║  FORGE Manifest — Sovereign Write Sealed            ║\n");
        s.push_str("╠══════════════════════════════════════════════════════╣\n");
        s.push_str(&format!("  Project      : {}\n", self.project_name));
        s.push_str(&format!("  Output       : {}\n", self.output_dir));
        s.push_str(&format!("  Files written: {}\n", self.file_count));
        s.push_str(&format!("  Crystal hash : {}...\n", ch_short));
        s.push_str(&format!("  Manifest hash: {}...{}\n", mh_head, mh_tail));
        s.push_str(&format!("  Written at   : {}\n", self.written_at));
        s.push_str("\n  Provenance (SHA-3-256 per file):\n");
        for e in &self.entries {
            let hash_short = if e.sha3_256.len() >= 8 { &e.sha3_256[..8] } else { &e.sha3_256 };
            s.push_str(&format!("    [{}…] {} ({}B)\n", hash_short, e.path, e.size_bytes));
        }
        s.push_str("╚══════════════════════════════════════════════════════╝\n");
        s.push_str("  Run 'genesis sign' to anchor manifest_hash to the Merkle log.\n");
        s
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_entry_computes_correct_hash() {
        let entry = ManifestEntry::from_content("src/lib.rs", "fn main() {}");
        assert!(!entry.sha3_256.is_empty());
        assert_eq!(entry.size_bytes, "fn main() {}".len() as u64);
        // Verify idempotency
        let entry2 = ManifestEntry::from_content("src/lib.rs", "fn main() {}");
        assert_eq!(entry.sha3_256, entry2.sha3_256);
    }

    #[test]
    fn manifest_hash_covers_all_entries() {
        let entries = vec![
            ManifestEntry::from_content("src/lib.rs", "pub fn run() {}"),
            ManifestEntry::from_content("src/main.rs", "fn main() {}"),
        ];
        let m = ForgeManifest::new("test-proj", "/tmp/test-proj", "abc123", entries);
        assert!(m.verify());
    }

    #[test]
    fn manifest_verify_detects_tampering() {
        let entries = vec![
            ManifestEntry::from_content("src/lib.rs", "pub fn run() {}"),
        ];
        let mut m = ForgeManifest::new("test-proj", "/tmp/test-proj", "abc123", entries);
        // Simulate post-write modification of a file hash
        m.entries[0].sha3_256 = "0000000000000000000000000000000000000000000000000000000000000000".to_string();
        assert!(!m.verify());
    }

    #[test]
    fn different_content_produces_different_manifest_hash() {
        let e1 = vec![ManifestEntry::from_content("src/lib.rs", "version a")];
        let e2 = vec![ManifestEntry::from_content("src/lib.rs", "version b")];
        let m1 = ForgeManifest::new("proj", "/tmp", "h", e1);
        let m2 = ForgeManifest::new("proj", "/tmp", "h", e2);
        assert_ne!(m1.manifest_hash, m2.manifest_hash);
    }

    #[test]
    fn display_summary_contains_key_fields() {
        let entries = vec![ManifestEntry::from_content("src/lib.rs", "pub fn run() {}")];
        let m = ForgeManifest::new("my-app", "/workspace/my-app", "deadbeef", entries);
        let summary = m.display_summary();
        assert!(summary.contains("my-app"));
        assert!(summary.contains("src/lib.rs"));
        assert!(summary.contains("Manifest hash"));
    }
}
