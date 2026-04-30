// Step 12 — Genesis + Provenance
// GAP-4 (BSM-C Living Registry): Artifact signing MUST use ML-DSA-65
// (SovereignIdentity::sign()), NOT the GPG CLI. GPG requires external
// tooling installation and introduces non-sovereign key material. ML-DSA
// is pure Rust, RAM-resident, and post-quantum (NIST FIPS 204).
//
// Article IX.1 — every release artifact shall carry the sovereign seal.
// Article VIII — Hardware Independence: no GPG CLI dependency.

use anyhow::{Result, bail};
use std::path::Path;
use chrono::Utc;
use serde::{Deserialize, Serialize};

/// Signed artifact record produced by `Signer::sign_artifact()`.
#[derive(Debug, Serialize, Deserialize)]
pub struct ArtifactSignature {
    pub artifact_path: String,
    /// SHA-3-256 hex of the artifact bytes (GAP-16 + GAP-4).
    pub sha3: String,
    pub signed_at: String,
    pub signer: String,
    /// ML-DSA-65 signature over `sha3` bytes, hex-encoded.
    pub ml_dsa_sig: Option<String>,
    /// ML-DSA-65 verifying key bytes, hex-encoded.
    pub ml_dsa_pubkey: Option<String>,
}

/// ML-DSA-65 artifact signer — zero external tooling required.
///
/// GAP-4 replacement for the GPG CLI.  All signing is RAM-resident and
/// uses the post-quantum ML-DSA-65 algorithm (NIST FIPS 204).
pub struct Signer {
    pub signer_id: String,
}

impl Signer {
    pub fn new(signer_id: impl Into<String>) -> Self {
        Self { signer_id: signer_id.into() }
    }

    /// Compute SHA-3-256 of an artifact file (GAP-16 compliance).
    pub fn hash_artifact(&self, path: &Path) -> Result<String> {
        let bytes = std::fs::read(path)?;
        Ok(crate::merkle::MerkleLog::hash_bytes(&bytes))
    }

    /// Sign an artifact with ML-DSA-65 (RAM-only, no external process).
    ///
    /// GAP-4: replaces `gpg --detach-sign`. The `identity` parameter holds
    /// the caller's `SovereignIdentity` (Ed25519 + ML-DSA-65). The signature
    /// is over the SHA-3-256 hash of the artifact, hex-encoded.
    ///
    /// # Errors
    /// Returns `Err` only if the artifact file cannot be read or if the
    /// ML-DSA signing key fails (should never happen after `generate()`).
    pub fn sign_artifact(
        &self,
        artifact_path: &Path,
        identity: &krypt_db::SovereignIdentity,
    ) -> Result<ArtifactSignature> {
        let bytes = std::fs::read(artifact_path)
            .map_err(|e| anyhow::anyhow!("Cannot read artifact {}: {e}", artifact_path.display()))?;

        let sha3 = crate::merkle::MerkleLog::hash_bytes(&bytes);

        // Sign the SHA-3 hash bytes (not the raw file — avoids 2× I/O for large files)
        let sig_bytes = identity.sign(sha3.as_bytes())
            .map_err(|e| anyhow::anyhow!("ML-DSA signing failed: {e}"))?;

        let pubkey_bytes = identity.public_key_bytes();

        tracing::info!(
            bsm_code = "genesis.sign.ok",
            artifact = %artifact_path.display(),
            algo = "ML-DSA-65",
            "Artifact signed with ML-DSA-65 (GAP-4, NIST FIPS 204)"
        );

        Ok(ArtifactSignature {
            artifact_path: artifact_path.to_string_lossy().to_string(),
            sha3,
            signed_at: Utc::now().to_rfc3339(),
            signer: self.signer_id.clone(),
            ml_dsa_sig: Some(hex::encode(&sig_bytes)),
            ml_dsa_pubkey: Some(hex::encode(&pubkey_bytes)),
        })
    }

    /// Verify a previously produced `ArtifactSignature` against the stored
    /// ML-DSA-65 public key and the current artifact file bytes.
    ///
    /// # Verification steps
    /// 1. SHA-3-256 the current file — compare against `record.sha3` (tamper check).
    /// 2. Hex-decode `ml_dsa_sig` and `ml_dsa_pubkey` from the record.
    /// 3. Call `krypt_db::verify_ml_dsa_standalone()` — full NIST FIPS 204 verification.
    ///
    /// Returns `Ok(true)` only when both the hash and the ML-DSA-65 signature
    /// are valid. Returns `Ok(false)` on any mismatch. Returns `Err` only when
    /// the artifact file cannot be read or hex decoding fails.
    pub fn verify_artifact(
        &self,
        artifact_path: &Path,
        record: &ArtifactSignature,
    ) -> Result<bool> {
        // ── Step 1: File integrity via SHA-3-256 (GAP-16 + Article IX.1) ──────
        let bytes = std::fs::read(artifact_path)
            .map_err(|e| anyhow::anyhow!(
                "Cannot read artifact {}: {e}", artifact_path.display()
            ))?;
        let current_sha3 = crate::merkle::MerkleLog::hash_bytes(&bytes);

        if current_sha3 != record.sha3 {
            tracing::warn!(
                bsm_code  = "genesis.verify.hash_mismatch",
                artifact  = %artifact_path.display(),
                stored    = %record.sha3,
                current   = %current_sha3,
                "Artifact SHA-3 mismatch — file tampered or replaced"
            );
            return Ok(false);
        }

        // ── Step 2: Require both sig and pubkey — no structural-only fallback ──
        let (Some(sig_hex), Some(pk_hex)) = (&record.ml_dsa_sig, &record.ml_dsa_pubkey) else {
            bail!(
                "ArtifactSignature missing ML-DSA sig or pubkey for '{}' — \
                 forgery risk: refusing to accept unsigned artifact (Article IX.1)",
                artifact_path.display()
            );
        };

        let sig_bytes = hex::decode(sig_hex)
            .map_err(|e| anyhow::anyhow!("ML-DSA sig hex decode failed: {e}"))?;
        let pk_bytes  = hex::decode(pk_hex)
            .map_err(|e| anyhow::anyhow!("ML-DSA pubkey hex decode failed: {e}"))?;

        // ── Step 3: Full ML-DSA-65 cryptographic verification ─────────────────
        // sign_artifact() signed `sha3_hex.as_bytes()` — we must verify the same.
        // The SHA-3 hex string is the canonical message (ASCII, deterministic).
        let valid = krypt_db::verify_ml_dsa_standalone(
            &pk_bytes,
            current_sha3.as_bytes(),   // the message that was signed
            &sig_bytes,
        );

        if valid {
            tracing::info!(
                bsm_code = "genesis.verify.ok",
                artifact = %artifact_path.display(),
                signer   = %record.signer,
                algo     = "ML-DSA-65 (NIST FIPS 204)",
                "Artifact signature VERIFIED — sovereign seal intact"
            );
        } else {
            tracing::error!(
                bsm_code = "genesis.verify.FORGERY_DETECTED",
                artifact = %artifact_path.display(),
                signer   = %record.signer,
                "ML-DSA-65 signature INVALID — FORGERY or key mismatch detected (Article IX.1 violation)"
            );
        }

        Ok(valid)
    }
}

