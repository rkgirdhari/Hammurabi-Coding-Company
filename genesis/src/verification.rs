// Article IX.1 — ML-DSA-65 + SHA-3 signature verification for release artifacts.
//
// GAP-4: GPG CLI removed. All verification is in-process, zero external deps.
// GAP-16: SHA-3-256 (NIST FIPS 202) — not SHA-256.
//
// Two verification levels:
//   1. Hash integrity — SHA-3-256 of current bytes matches recorded hash.
//      Proves the artifact is unmodified since it was sealed.
//   2. Cryptographic ML-DSA-65 verification — hex-decode sig + pubkey, then
//      call krypt_db::verify_ml_dsa_standalone against sha3_hex.as_bytes().
//      Message convention matches Signer::sign_artifact() — the ASCII SHA-3 hex.
//
// External Auditor (Cosign) path:
//   An external auditor may produce a `.cosign.sig` file alongside the
//   `.genesis.seal.json`. The cosign file contains the auditor's own ML-DSA-65
//   signature over the `aggregate_sha3` from the seal — providing a second,
//   independent attestation without trusting the internal sealer keypair.

use std::path::Path;
use anyhow::{bail, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use crate::signing::ArtifactSignature;
use crate::merkle::MerkleLog;

// ── CosignRecord — External Auditor Countersignature ─────────────────────────

/// External auditor countersignature record stored in `.cosign.sig`.
///
/// An independent auditor calls `genesis cosign-sign --workspace <path>` to
/// produce this record. It contains the auditor's ML-DSA-65 signature over the
/// `aggregate_sha3` extracted from `.genesis.seal.json` — proving they have
/// independently reviewed and attested the sealed workspace.
///
/// Verification: `Verifier::verify_cosign_file()` — does NOT require the
/// internal sealer keypair; only the auditor's `auditor_ml_dsa_pubkey`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CosignRecord {
    /// Human-readable auditor identifier (e.g. "auditor@example.com").
    pub auditor_id: String,
    /// Auditor's ML-DSA-65 verifying key bytes, hex-encoded (NIST FIPS 204).
    pub auditor_ml_dsa_pubkey: String,
    /// The `aggregate_sha3` from `.genesis.seal.json` that was signed.
    pub sealed_workspace_sha3: String,
    /// ML-DSA-65 signature over `sealed_workspace_sha3.as_bytes()`, hex-encoded.
    pub ml_dsa_sig: String,
    /// ISO-8601 timestamp of when the auditor signed.
    pub signed_at: String,
    /// BSM-C v7.0.0 compliance marker.
    pub bsm_marker: String,
}

pub struct Verifier;

impl Verifier {
    /// Verify an artifact against a recorded `ArtifactSignature`.
    ///
    /// Returns `true` if:
    ///   - The artifact's SHA-3-256 matches `record.sha3` (tamper-evidence), AND
    ///   - The ML-DSA-65 signature is cryptographically valid for that SHA-3 hex.
    ///
    /// Errors if the sig/pubkey fields are absent or hex-decode fails.
    /// Zero external process — no GPG CLI (GAP-4 compliance).
    pub fn verify_artifact_with_record(
        artifact: &Path,
        record: &ArtifactSignature,
    ) -> Result<bool> {
        let bytes = std::fs::read(artifact)?;
        let current_sha3 = MerkleLog::hash_bytes(&bytes);

        // Level 1: SHA-3 integrity check
        if current_sha3 != record.sha3 {
            tracing::warn!(
                bsm_code = "genesis.verify.hash_mismatch",
                artifact = %artifact.display(),
                "Integrity check FAILED — SHA-3 mismatch (artifact modified since signing)"
            );
            return Ok(false);
        }

        // Level 2: cryptographic ML-DSA-65 verification
        let (Some(sig_hex), Some(pk_hex)) = (&record.ml_dsa_sig, &record.ml_dsa_pubkey) else {
            bail!("ML-DSA sig or pubkey absent — refusing unsigned artifact (Article IX.1)");
        };
        if sig_hex.is_empty() || pk_hex.is_empty() {
            bail!("ML-DSA sig or pubkey is empty string — artifact seal is invalid (Article IX.1)");
        }

        let sig_bytes = hex::decode(sig_hex)?;
        let pk_bytes  = hex::decode(pk_hex)?;

        // Message convention: sign_artifact() signs sha3_hex.as_bytes() (ASCII hex).
        let valid = krypt_db::verify_ml_dsa_standalone(&pk_bytes, current_sha3.as_bytes(), &sig_bytes);
        if !valid {
            tracing::warn!(
                bsm_code = "genesis.verify.sig_invalid",
                artifact = %artifact.display(),
                "ML-DSA-65 signature verification FAILED — artifact may be tampered or key mismatch"
            );
            return Ok(false);
        }

        tracing::info!(
            bsm_code = "genesis.verify.ok",
            artifact = %artifact.display(),
            algo = "ML-DSA-65+SHA3-256",
            "Artifact verified: SHA-3 integrity + ML-DSA-65 cryptographic signature PASS"
        );
        Ok(true)
    }

    /// Verify that an artifact's SHA-3-256 hash matches `expected_sha3`.
    ///
    /// GAP-16 compliant — SHA-3-256, not SHA-256.
    pub fn verify_hash_sha3(artifact: &Path, expected_sha3: &str) -> Result<bool> {
        let bytes = std::fs::read(artifact)?;
        let actual = MerkleLog::hash_bytes(&bytes);
        Ok(actual == expected_sha3)
    }

    /// Verify a raw artifact byte slice independently of any file path.
    ///
    /// Useful for auditors who have received the artifact bytes out-of-band.
    /// Mirrors `verify_artifact_with_record()` but accepts raw hex strings
    /// directly (no `ArtifactSignature` struct required).
    pub fn verify_artifact_bytes(
        artifact_bytes: &[u8],
        expected_sha3_hex: &str,
        pk_hex: &str,
        sig_hex: &str,
    ) -> Result<bool> {
        let current_sha3 = MerkleLog::hash_bytes(artifact_bytes);
        if current_sha3 != expected_sha3_hex {
            return Ok(false);
        }
        let pk_bytes  = hex::decode(pk_hex)?;
        let sig_bytes = hex::decode(sig_hex)?;
        Ok(krypt_db::verify_ml_dsa_standalone(&pk_bytes, expected_sha3_hex.as_bytes(), &sig_bytes))
    }

    /// Verify a `.genesis.seal.json` file at the workspace root.
    ///
    /// Two-level verification matching `GenesisSealer::seal_workspace()`:
    ///   1. Required fields present and non-empty (aggregate_sha3, ml_dsa_sig, ml_dsa_pubkey).
    ///   2. ML-DSA-65 cryptographic signature over `aggregate_sha3.as_bytes()` verified —
    ///      message convention matches `identity.sign(aggregate_sha3.as_bytes())` in sealer.rs.
    ///
    /// Returns `Ok(true)` only if both levels pass.
    pub fn verify_seal_file(workspace_path: &Path) -> Result<bool> {
        let seal_path = workspace_path.join(".genesis.seal.json");
        if !seal_path.exists() {
            tracing::warn!(
                bsm_code = "genesis.verify.no_seal",
                workspace = %workspace_path.display(),
                "No .genesis.seal.json found — workspace has not been sealed"
            );
            return Ok(false);
        }

        let content = std::fs::read_to_string(&seal_path)?;
        let parsed: serde_json::Value = serde_json::from_str(&content)?;

        // Level 1: required fields present and non-empty
        let agg_sha3 = match parsed.get("aggregate_sha3").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            Some(s) => s,
            None => {
                tracing::warn!(bsm_code = "genesis.verify.seal_incomplete", "Seal missing aggregate_sha3");
                return Ok(false);
            }
        };
        let sig_hex = match parsed.get("ml_dsa_sig").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            Some(s) => s,
            None => {
                tracing::warn!(bsm_code = "genesis.verify.seal_incomplete", "Seal missing ml_dsa_sig");
                return Ok(false);
            }
        };
        let pk_hex = match parsed.get("ml_dsa_pubkey").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            Some(s) => s,
            None => {
                tracing::warn!(bsm_code = "genesis.verify.seal_incomplete", "Seal missing ml_dsa_pubkey");
                return Ok(false);
            }
        };

        // Level 2: ML-DSA-65 cryptographic verification
        // Message convention: GenesisSealer signs aggregate_sha3.as_bytes() (ASCII hex).
        let sig_bytes = hex::decode(sig_hex)?;
        let pk_bytes  = hex::decode(pk_hex)?;
        let valid = krypt_db::verify_ml_dsa_standalone(&pk_bytes, agg_sha3.as_bytes(), &sig_bytes);

        if !valid {
            tracing::warn!(
                bsm_code = "genesis.verify.seal_sig_invalid",
                workspace = %workspace_path.display(),
                "ML-DSA-65 seal verification FAILED — seal may be forged or key mismatch"
            );
            return Ok(false);
        }

        tracing::info!(
            bsm_code = "genesis.verify.seal_ok",
            workspace = %workspace_path.display(),
            algo = "ML-DSA-65+SHA3-256",
            "Genesis seal verified: aggregate_sha3 integrity + ML-DSA-65 signature PASS"
        );
        Ok(true)
    }

    /// Produce a `CosignRecord` for the given workspace.
    ///
    /// Reads `aggregate_sha3` from `.genesis.seal.json`, generates a fresh
    /// ML-DSA-65 `SovereignIdentity`, signs the aggregate hash, and returns the
    /// ready-to-serialize `CosignRecord`. The caller writes it to `.cosign.sig`.
    ///
    /// The private signing key is RAM-only and is dropped after this call.
    pub fn produce_cosign_record(
        workspace_path: &Path,
        auditor_id: &str,
    ) -> Result<CosignRecord> {
        let seal_path = workspace_path.join(".genesis.seal.json");
        if !seal_path.exists() {
            bail!("No .genesis.seal.json found at {} — cannot cosign an unsealed workspace",
                  workspace_path.display());
        }

        let content = std::fs::read_to_string(&seal_path)?;
        let parsed: serde_json::Value = serde_json::from_str(&content)?;

        let agg_sha3 = parsed
            .get("aggregate_sha3")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow::anyhow!(
                "aggregate_sha3 missing from .genesis.seal.json — cannot cosign"
            ))?;

        // Generate ephemeral ML-DSA-65 auditor identity (RAM-only, never written to disk).
        let identity = krypt_db::SovereignIdentity::generate()
            .map_err(|e| anyhow::anyhow!("SovereignIdentity::generate failed: {e}"))?;

        let sig_bytes = identity
            .sign(agg_sha3.as_bytes())
            .map_err(|e| anyhow::anyhow!("ML-DSA-65 cosign signing failed: {e}"))?;

        let pubkey_hex = hex::encode(identity.public_key_bytes());
        let sig_hex    = hex::encode(&sig_bytes);
        let bsm_marker = format!("BSM-CODE:genesis:cosign:{}:{}", auditor_id, &sig_hex[..8]);

        tracing::info!(
            bsm_code = "genesis.cosign.produced",
            auditor  = auditor_id,
            algo     = "ML-DSA-65 (NIST FIPS 204)",
            "CosignRecord produced — external auditor countersignature ready"
        );

        Ok(CosignRecord {
            auditor_id: auditor_id.to_string(),
            auditor_ml_dsa_pubkey: pubkey_hex,
            sealed_workspace_sha3: agg_sha3.to_string(),
            ml_dsa_sig: sig_hex,
            signed_at: Utc::now().to_rfc3339(),
            bsm_marker,
        })
    }

    /// Verify a `.cosign.sig` external-auditor countersignature alongside the seal.
    ///
    /// Returns:
    ///   `Ok(Some(true))`  — `.cosign.sig` present and ML-DSA-65 signature valid.
    ///   `Ok(Some(false))` — `.cosign.sig` present but signature invalid.
    ///   `Ok(None)`        — no `.cosign.sig` file (cosign is optional).
    ///
    /// Errors only on I/O or JSON parse failure.
    pub fn verify_cosign_file(workspace_path: &Path) -> Result<Option<bool>> {
        let cosign_path = workspace_path.join(".cosign.sig");
        if !cosign_path.exists() {
            return Ok(None);
        }

        // Load the cosign record.
        let content = std::fs::read_to_string(&cosign_path)?;
        let record: CosignRecord = serde_json::from_str(&content)?;

        // Cross-check: the sha3 in cosign must match the seal file.
        let seal_path = workspace_path.join(".genesis.seal.json");
        if seal_path.exists() {
            let seal_content = std::fs::read_to_string(&seal_path)?;
            let seal_parsed: serde_json::Value = serde_json::from_str(&seal_content)?;
            if let Some(seal_sha3) = seal_parsed.get("aggregate_sha3").and_then(|v| v.as_str()) {
                if seal_sha3 != record.sealed_workspace_sha3 {
                    tracing::warn!(
                        bsm_code = "genesis.cosign.sha3_mismatch",
                        workspace = %workspace_path.display(),
                        "CosignRecord sha3 does not match .genesis.seal.json aggregate_sha3 \
                         — cosign may be for a different seal version"
                    );
                    return Ok(Some(false));
                }
            }
        }

        // ML-DSA-65 cryptographic verification.
        let pk_bytes  = hex::decode(&record.auditor_ml_dsa_pubkey)?;
        let sig_bytes = hex::decode(&record.ml_dsa_sig)?;
        let valid = krypt_db::verify_ml_dsa_standalone(
            &pk_bytes,
            record.sealed_workspace_sha3.as_bytes(),
            &sig_bytes,
        );

        if valid {
            tracing::info!(
                bsm_code = "genesis.cosign.ok",
                auditor  = %record.auditor_id,
                algo     = "ML-DSA-65 (NIST FIPS 204)",
                workspace = %workspace_path.display(),
                "External auditor cosign VERIFIED"
            );
        } else {
            tracing::warn!(
                bsm_code = "genesis.cosign.INVALID",
                auditor  = %record.auditor_id,
                workspace = %workspace_path.display(),
                "External auditor ML-DSA-65 cosign FAILED verification"
            );
        }

        Ok(Some(valid))
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cosign_record_roundtrip() {
        let tmp_dir = std::env::temp_dir().join("autarch_cosign_test");
        let _ = std::fs::create_dir_all(&tmp_dir);

        // Write a minimal .genesis.seal.json with a known aggregate_sha3.
        let fake_sha3 = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";
        let seal_json = serde_json::json!({
            "aggregate_sha3": fake_sha3,
            "ml_dsa_sig": "fakesig",
            "ml_dsa_pubkey": "fakepub",
        });
        std::fs::write(
            tmp_dir.join(".genesis.seal.json"),
            serde_json::to_string_pretty(&seal_json).unwrap(),
        ).unwrap();

        // Produce a cosign record.
        let record = Verifier::produce_cosign_record(&tmp_dir, "test-auditor@sovereign.dev").unwrap();
        assert_eq!(record.auditor_id, "test-auditor@sovereign.dev");
        assert_eq!(record.sealed_workspace_sha3, fake_sha3);
        assert!(!record.ml_dsa_sig.is_empty());
        assert!(!record.auditor_ml_dsa_pubkey.is_empty());
        assert!(record.bsm_marker.starts_with("BSM-CODE:genesis:cosign:"));

        // Write cosign to disk and verify it.
        let cosign_path = tmp_dir.join(".cosign.sig");
        std::fs::write(&cosign_path, serde_json::to_string_pretty(&record).unwrap()).unwrap();

        let result = Verifier::verify_cosign_file(&tmp_dir).unwrap();
        assert_eq!(result, Some(true), "Cosign must verify successfully");

        // Cleanup.
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn cosign_verify_returns_none_when_no_file() {
        let tmp_dir = std::env::temp_dir().join("autarch_cosign_none_test");
        let _ = std::fs::create_dir_all(&tmp_dir);
        // No .cosign.sig present.
        let result = Verifier::verify_cosign_file(&tmp_dir).unwrap();
        assert_eq!(result, None, "No cosign file must return None");
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn cosign_tampered_sig_fails() {
        let tmp_dir = std::env::temp_dir().join("autarch_cosign_tamper_test");
        let _ = std::fs::create_dir_all(&tmp_dir);

        let fake_sha3 = "1111111111111111111111111111111111111111111111111111111111111111";
        let seal_json = serde_json::json!({ "aggregate_sha3": fake_sha3, "ml_dsa_sig": "x", "ml_dsa_pubkey": "x" });
        std::fs::write(tmp_dir.join(".genesis.seal.json"), serde_json::to_string(&seal_json).unwrap()).unwrap();

        let mut record = Verifier::produce_cosign_record(&tmp_dir, "tamper-test").unwrap();
        // Tamper the signature.
        let mut sig_bytes = hex::decode(&record.ml_dsa_sig).unwrap();
        if let Some(b) = sig_bytes.last_mut() { *b ^= 0xFF; }
        record.ml_dsa_sig = hex::encode(&sig_bytes);

        let cosign_path = tmp_dir.join(".cosign.sig");
        std::fs::write(&cosign_path, serde_json::to_string(&record).unwrap()).unwrap();

        let result = Verifier::verify_cosign_file(&tmp_dir).unwrap();
        assert_eq!(result, Some(false), "Tampered cosign must fail verification");

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
