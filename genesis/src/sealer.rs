// AUTARCH Genesis — Workspace Sealer
// BSM-C Marker: genesis.sign()
//
// Seals a fully-validated L3 workspace into an immutable, sovereign entity:
//   1. Walk all workspace files, hash each with SHA-3-256 (GAP-16).
//   2. Build a deterministic aggregate hash = SHA-3-256(all per-file hashes
//      sorted by path, then crystal_hash appended) — binds L2→L4 chain.
//   3. Sign the aggregate hash with ML-DSA-65 (NIST FIPS 204, GAP-4).
//   4. Append to the Merkle audit log (SHA-3 tree, GAP-16).
//   5. Write <workspace>/.genesis.seal.json alongside the workspace.
//
// Zero-Trace: SovereignIdentity lives in RAM only, zeroized on drop (Article II).
// Article IX.1 — every artifact that exits the pipeline carries this seal.
// Article VIII — all errors return SealError, never panic.

use std::path::{Path, PathBuf};
use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use thiserror::Error;
use walkdir::WalkDir;

use crate::merkle::MerkleLog;
use crate::provenance::{BuildManifest, ProvenanceBundle};

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum SealError {
    #[error("Workspace path does not exist: {0}")]
    WorkspaceNotFound(String),
    #[error("Identity generation failed: {0}")]
    IdentityError(String),
    #[error("Signing failed: {0}")]
    SignFailed(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Merkle log error: {0}")]
    MerkleError(#[from] anyhow::Error),
    #[error("Serialisation error: {0}")]
    Json(#[from] serde_json::Error),
}

// ── SealedWorkspace ───────────────────────────────────────────────────────────

/// The result of sealing a workspace with `GenesisSealer::seal_workspace()`.
///
/// Contains the ML-DSA-65 signature, crystal chain hash, Merkle root,
/// and the full provenance bundle for Article IX compliance.
#[derive(Debug, Serialize, Deserialize)]
pub struct SealedWorkspace {
    /// Workspace root path that was sealed.
    pub workspace_path: String,
    /// SHA-3-256 crystal chain hash from L2 CrystalEngine — binds L2→L4.
    pub crystal_hash: String,
    /// SHA-3-256 aggregate hash of all workspace files + crystal_hash.
    pub aggregate_sha3: String,
    /// ML-DSA-65 signature over aggregate_sha3, hex-encoded.
    pub ml_dsa_sig: String,
    /// ML-DSA-65 verifying key, hex-encoded (for non-repudiation).
    pub ml_dsa_pubkey: String,
    /// Merkle root after this seal was appended to the audit log.
    pub merkle_root: String,
    /// Merkle log entry index.
    pub merkle_index: usize,
    /// RFC-3339 UTC timestamp of sealing.
    pub sealed_at: String,
    /// Firmware version of the AUTARCH IDE that sealed this workspace.
    pub firmware_version: String,
    /// Full provenance bundle (manifest + per-artifact hashes).
    pub provenance: ProvenanceBundle,
}

// ── GenesisSealer ─────────────────────────────────────────────────────────────

/// Seals a validated workspace with ML-DSA-65 + SHA-3-256 + Merkle audit log.
///
/// BSM-C Marker: genesis.sign()
///
/// # Example
/// ```no_run
/// use genesis_lib::GenesisSealer;
/// let sealed = GenesisSealer::new("7.0.0", "genesis-log.json")
///     .seal_workspace("/output/my-project", "abc123crystal", None)?;
/// println!("Sealed: {}", sealed.aggregate_sha3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct GenesisSealer {
    /// AUTARCH firmware version string (e.g. "7.0.0").
    firmware_version: String,
    /// Path to the Merkle audit log file.
    log_path: PathBuf,
    /// Composer/author identifier recorded in the manifest.
    composer: String,
}

impl GenesisSealer {
    /// Create a new sealer targeting `log_path` for the Merkle audit log.
    pub fn new(firmware_version: impl Into<String>, log_path: impl Into<PathBuf>) -> Self {
        Self {
            firmware_version: firmware_version.into(),
            log_path: log_path.into(),
            composer: "Hammurabi Coding Company <hcc@hammurabicodingcompany.com>".to_string(),
        }
    }

    /// Set the composer identity recorded in the manifest.
    pub fn with_composer(mut self, composer: impl Into<String>) -> Self {
        self.composer = composer.into();
        self
    }

    /// Seal the workspace at `workspace_path`.
    ///
    /// - `crystal_hash`: the SHA-3-256 chain hash from L2 CrystalEngine.
    ///   Binds the L2 BSM marker sequence to this L4 seal.
    /// - `write_seal`: if `Some(path)`, write `.genesis.seal.json` there;
    ///   if `None`, write alongside the workspace root.
    ///
    /// Returns the `SealedWorkspace` record (also written to disk).
    pub fn seal_workspace(
        &self,
        workspace_path: impl AsRef<Path>,
        crystal_hash: &str,
        write_seal: Option<&Path>,
    ) -> Result<SealedWorkspace, SealError> {
        let ws_path = workspace_path.as_ref();

        if !ws_path.exists() {
            return Err(SealError::WorkspaceNotFound(ws_path.to_string_lossy().to_string()));
        }

        // ── Step 1: Walk all workspace files, hash each with SHA-3 ────────
        let mut file_hashes: Vec<(String, String)> = walk_and_hash(ws_path)?;
        // Sort by relative path for determinism
        file_hashes.sort_by(|a, b| a.0.cmp(&b.0));

        tracing::info!(
            bsm_code = "genesis.seal.hash",
            files = file_hashes.len(),
            workspace = %ws_path.display(),
            "GenesisSealer: hashed {} files with SHA-3-256",
            file_hashes.len()
        );

        // ── Step 2: Aggregate hash = SHA-3-256 of all file hashes + crystal_hash ──
        // crystal_hash is appended LAST — pins the L2→L4 chain.
        let aggregate_sha3 = compute_aggregate_hash(&file_hashes, crystal_hash);

        // ── Step 3: Sign with ML-DSA-65 (GAP-4, NIST FIPS 204) ──────────
        let identity = krypt_db::SovereignIdentity::generate()
            .map_err(|e| SealError::IdentityError(e.to_string()))?;

        let sig_bytes = identity
            .sign(aggregate_sha3.as_bytes())
            .map_err(|e| SealError::SignFailed(e.to_string()))?;

        let ml_dsa_sig    = hex::encode(&sig_bytes);
        let ml_dsa_pubkey = hex::encode(&identity.public_key_bytes());

        tracing::info!(
            bsm_code = "genesis.sign.ok",
            algo = "ML-DSA-65+SHA3",
            aggregate = &aggregate_sha3[..16],
            "ML-DSA-65 seal applied (GAP-4, NIST FIPS 204)"
        );

        // ── Step 4: Append to Merkle audit log ───────────────────────────
        let mut merkle = MerkleLog::open(&self.log_path)
            .map_err(SealError::MerkleError)?;

        let merkle_index = merkle.append(
            &ws_path.to_string_lossy(),
            &aggregate_sha3,
            &self.firmware_version,
        ).map_err(SealError::MerkleError)?;

        let merkle_root = merkle.root().unwrap_or_default();

        // ── Step 5: Build provenance bundle ──────────────────────────────
        let crate_names: Vec<String> = file_hashes
            .iter()
            .filter(|(p, _)| p.ends_with("Cargo.toml") && !p.ends_with("workspace/Cargo.toml"))
            .map(|(p, _)| {
                PathBuf::from(p)
                    .parent()
                    .and_then(|d| d.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "unknown".to_string())
            })
            .collect();

        let manifest = BuildManifest::new(
            if crate_names.is_empty() {
                vec![ws_path.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "workspace".to_string())]
            } else {
                crate_names
            },
            &merkle_root,
            &self.firmware_version,
            &self.composer,
        );

        let provenance = ProvenanceBundle::new(manifest, &aggregate_sha3)
            .with_ml_dsa_signature(&ml_dsa_sig);

        let sealed_at = Utc::now().to_rfc3339();

        let seal = SealedWorkspace {
            workspace_path: ws_path.to_string_lossy().to_string(),
            crystal_hash: crystal_hash.to_string(),
            aggregate_sha3,
            ml_dsa_sig,
            ml_dsa_pubkey,
            merkle_root,
            merkle_index,
            sealed_at,
            firmware_version: self.firmware_version.clone(),
            provenance,
        };

        // ── Step 6: Write seal file ───────────────────────────────────────
        let seal_path = write_seal
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| ws_path.join(".genesis.seal.json"));

        let seal_json = serde_json::to_string_pretty(&seal)?;
        std::fs::write(&seal_path, &seal_json)?;

        tracing::info!(
            bsm_code = "genesis.seal.written",
            path = %seal_path.display(),
            merkle_root = &seal.merkle_root[..16],
            "Genesis seal written — workspace is sovereign"
        );

        Ok(seal)
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Walk all non-hidden files in `workspace_path`, return (relative_path, sha3_hex) pairs.
fn walk_and_hash(workspace_path: &Path) -> Result<Vec<(String, String)>, SealError> {
    let mut pairs = Vec::new();

    for entry in WalkDir::new(workspace_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter(|e| {
            let p = e.path().to_string_lossy();
            // Exclude the seal file itself and transient artifacts
            !p.contains(".genesis.seal.json")
                && !p.contains("target/")
                && !p.contains(".git/")
        })
    {
        let path = entry.path();
        let content = match std::fs::read(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let sha3 = MerkleLog::hash_bytes(&content);

        // Store path relative to workspace root for portability
        let rel = path
            .strip_prefix(workspace_path)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| path.to_string_lossy().to_string());

        pairs.push((rel, sha3));
    }

    Ok(pairs)
}

/// Compute the aggregate SHA-3-256 hash over sorted file hashes + crystal_hash.
///
/// Hash = SHA-3-256( for each (path, sha3) in sorted order: path || ":" || sha3 || "\n"
///                   then: "crystal:" || crystal_hash )
fn compute_aggregate_hash(file_hashes: &[(String, String)], crystal_hash: &str) -> String {
    let mut hasher = Sha3_256::new();
    for (path, sha3) in file_hashes {
        hasher.update(path.as_bytes());
        hasher.update(b":");
        hasher.update(sha3.as_bytes());
        hasher.update(b"\n");
    }
    // Pin L2 crystal chain hash
    hasher.update(b"crystal:");
    hasher.update(crystal_hash.as_bytes());
    hex::encode(hasher.finalize())
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_temp_workspace(name: &str) -> PathBuf {
        let ws = std::env::temp_dir().join(format!("autarch_seal_test_{name}"));
        let _ = std::fs::remove_dir_all(&ws);
        std::fs::create_dir_all(ws.join("src")).unwrap();
        std::fs::write(ws.join("src/lib.rs"), b"pub fn run() {}").unwrap();
        std::fs::write(ws.join("Cargo.toml"), b"[package]\nname = \"test\"\n").unwrap();
        std::fs::write(ws.join("spec.bs"), b"namespace test { crystal_hash: \"abc\" }").unwrap();
        ws
    }

    #[test]
    fn seal_workspace_produces_seal_file() {
        let ws = make_temp_workspace("seal");
        let log = std::env::temp_dir().join("autarch_seal_test_log.json");
        let _ = std::fs::remove_file(&log);

        let sealer = GenesisSealer::new("7.0.0", &log);
        let result = sealer.seal_workspace(&ws, "test_crystal_hash_abc123", None);

        assert!(result.is_ok(), "seal_workspace failed: {:?}", result.err());
        let sealed = result.unwrap();

        assert!(!sealed.aggregate_sha3.is_empty());
        assert!(!sealed.ml_dsa_sig.is_empty());
        assert!(!sealed.ml_dsa_pubkey.is_empty());
        assert!(!sealed.merkle_root.is_empty());
        assert_eq!(sealed.crystal_hash, "test_crystal_hash_abc123");
        assert!(ws.join(".genesis.seal.json").exists());

        // Cleanup
        let _ = std::fs::remove_dir_all(&ws);
        let _ = std::fs::remove_file(&log);
    }

    #[test]
    fn aggregate_hash_deterministic() {
        let pairs = vec![
            ("src/lib.rs".to_string(), "aabb".to_string()),
            ("Cargo.toml".to_string(), "ccdd".to_string()),
        ];
        let h1 = compute_aggregate_hash(&pairs, "crystal123");
        let h2 = compute_aggregate_hash(&pairs, "crystal123");
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
    }

    #[test]
    fn aggregate_hash_changes_when_crystal_changes() {
        let pairs = vec![("src/lib.rs".to_string(), "aabb".to_string())];
        let h1 = compute_aggregate_hash(&pairs, "crystal_a");
        let h2 = compute_aggregate_hash(&pairs, "crystal_b");
        assert_ne!(h1, h2, "Different crystal hashes must produce different aggregate hashes");
    }

    #[test]
    fn seal_workspace_missing_path_returns_error() {
        let log = std::env::temp_dir().join("autarch_seal_missing_log.json");
        let sealer = GenesisSealer::new("7.0.0", &log);
        let result = sealer.seal_workspace("/nonexistent/workspace", "hash", None);
        assert!(matches!(result, Err(SealError::WorkspaceNotFound(_))));
    }
}
