// M10 — Genesis Self-Replication
// Purpose: Genesis Engine can replicate itself (signed copy) to ensure
//          sovereign deployment integrity. A signed Genesis binary can
//          bootstrap a new AUTARCH installation with verified provenance.
// Article IX — Release Sovereignty.

use std::path::{Path, PathBuf};
use anyhow::Result;
use sha3::{Sha3_256, Digest};

/// Self-replication record for Genesis Engine.
#[derive(Debug, serde::Serialize)]
pub struct ReplicationRecord {
    pub source_path: String,
    pub destination_path: String,
    pub sha3_256_source: String,
    pub sha3_256_dest: String,
    pub verified: bool,
    pub timestamp: String,
}

/// Genesis self-copy logic.
/// Creates a verified copy of the Genesis binary at a new location.
/// The copy is verified by SHA-256 before and after to confirm integrity.
pub struct SelfCopy;

impl SelfCopy {
    /// Copy the Genesis binary to `destination` with integrity verification.
    /// Returns a `ReplicationRecord` proving the copy is identical.
    pub fn replicate(source: &Path, destination: &Path) -> Result<ReplicationRecord> {
        let source_hash = Self::sha256_file(source)?;

        // Create destination directory if needed
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }

        std::fs::copy(source, destination)?;

        let dest_hash = Self::sha256_file(destination)?;
        let verified = source_hash == dest_hash;

        if !verified {
            return Err(anyhow::anyhow!(
                "Self-copy integrity check FAILED: source={source_hash}, dest={dest_hash}"
            ));
        }

        tracing::info!(
            "Genesis self-copy verified: {} → {} (SHA3-256: {})",
            source.display(), destination.display(), &dest_hash[..16]
        );

        Ok(ReplicationRecord {
            source_path: source.to_string_lossy().to_string(),
            destination_path: destination.to_string_lossy().to_string(),
            sha3_256_source: source_hash,
            sha3_256_dest: dest_hash,
            verified: true,
            timestamp: chrono::Utc::now().to_rfc3339(),
        })
    }

    /// Find the current Genesis binary path.
    pub fn current_binary_path() -> Result<PathBuf> {
        std::env::current_exe().map_err(Into::into)
    }

    fn sha256_file(path: &Path) -> Result<String> {
        let bytes = std::fs::read(path)?;
        Ok(hex::encode(Sha3_256::digest(&bytes)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_self_copy_verifies_integrity() {
        let tmp = std::env::temp_dir();
        let src = tmp.join("genesis_test_src.bin");
        let dst = tmp.join("genesis_test_dst.bin");

        // Write test binary
        let mut f = std::fs::File::create(&src).unwrap();
        f.write_all(b"AUTARCH Genesis test binary").unwrap();

        let record = SelfCopy::replicate(&src, &dst).unwrap();
        assert!(record.verified);
        assert_eq!(record.sha3_256_source, record.sha3_256_dest);

        // Cleanup
        let _ = std::fs::remove_file(&src);
        let _ = std::fs::remove_file(&dst);
    }
}
