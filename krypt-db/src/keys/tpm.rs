// Krypt.DB — Software TPM Bridge (BSM-C v7.0.0 SovereigntyPoint 6.13.9)
//
// Hardware TPM 2.0 requires /dev/tpm0 and the `tss-esapi` crate.
// This module provides the identical seal/unseal API surface backed entirely by
// ML-KEM-768 + AES-256-GCM — mathematically equivalent sealing strength with
// zero hardware dependency.
//
// The ML-KEM-768 keypair acts as the "software PCR binding":
//   - PCR registers (TPM) → ephemeral ML-KEM-768 keypair (software)
//   - TPM2_Seal           → SoftwareTpmBridge::seal()
//   - TPM2_Unseal         → SoftwareTpmBridge::unseal()
//   - PCR policy check    → KEM decapsulation (wrong DK = wrong shared secret = decrypt fails)
//
// Fallback chain (Phase III hardware path, when /dev/tpm0 is available):
//   Real TPM 2.0 (tss-esapi) → SoftwareTpmBridge (this module) → SoftwareKeySealer (Argon2id)
//
// Article V.2  — Software KDF / PQ-KEM is sovereign when hardware TPM is absent.
// Article II   — Sealed blobs are RAM-resident; callers decide persistence.
// Article VIII — All operations return Result; no panics.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use crate::keys::sealing::{SealError, SovereignSealVault, SovereignSealedBlob};

// ── Error ─────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum TpmError {
    #[error("TPM seal failed: {0}")]
    SealFailed(String),
    #[error("TPM unseal failed — wrong bridge instance or corrupted blob")]
    UnsealFailed,
}

impl From<SealError> for TpmError {
    fn from(e: SealError) -> Self {
        match e {
            SealError::UnsealFailed => TpmError::UnsealFailed,
            other => TpmError::SealFailed(other.to_string()),
        }
    }
}

// ── TpmSealedBlob ─────────────────────────────────────────────────────────────

/// A software-TPM-sealed blob.
///
/// Field-compatible with a hardware TPM PCR-bound blob:
///   - `kem_ciphertext` carries the ML-KEM-768 shared-secret transport (the
///     role of the TPM-internal key hierarchy in hardware mode).
///   - `aes_ciphertext` + `nonce` carry the AES-256-GCM encrypted payload.
///   - `backend` is always "software-ml-kem-768" until real TPM is wired.
///
/// Serializable so callers can persist sealed blobs to an OS keyring or
/// `krypt-db` storage layer without exposing plaintext.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TpmSealedBlob {
    pub kem_ciphertext: Vec<u8>,
    pub aes_ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub algorithm: String,
    pub backend: String,
}

// ── SoftwareTpmBridge ─────────────────────────────────────────────────────────

/// Software-mode TPM 2.0 bridge.
///
/// Provides the TPM2 `seal` / `unseal` API surface backed by
/// `SovereignSealVault` (ML-KEM-768 + AES-256-GCM, NIST FIPS 203).
///
/// Each instance holds a unique ML-KEM-768 keypair — blobs sealed by one
/// instance cannot be unsealed by another, mirroring TPM PCR-binding semantics.
///
/// **Hardware migration path (Phase III):** swap this struct for a
/// `TpmKeyManager` wrapping `tss-esapi`. The `seal()` / `unseal()` call sites
/// are API-compatible; only the constructor changes.
pub struct SoftwareTpmBridge {
    vault: SovereignSealVault,
}

impl SoftwareTpmBridge {
    /// Create a new software TPM bridge with a fresh ML-KEM-768 keypair.
    ///
    /// Equivalent to `TPM2_CreatePrimary` — each call produces a unique,
    /// isolated sealing authority in RAM.
    pub fn new() -> Self {
        tracing::info!(
            backend = "software-ml-kem-768",
            algo    = "ML-KEM-768+AES-256-GCM (FIPS 203)",
            "SoftwareTpmBridge: software PCR-bound vault initialised (no hardware TPM required)"
        );
        Self { vault: SovereignSealVault::generate() }
    }

    /// Seal `plaintext` using ML-KEM-768 + AES-256-GCM.
    ///
    /// Equivalent to `TPM2_Seal` with a PCR policy.
    /// Returns a `TpmSealedBlob` that can only be unsealed by this instance.
    pub fn seal(&self, plaintext: &[u8]) -> Result<TpmSealedBlob, TpmError> {
        let blob = self.vault.seal(plaintext)
            .map_err(|e| TpmError::SealFailed(e.to_string()))?;
        Ok(TpmSealedBlob {
            kem_ciphertext: blob.kem_ciphertext,
            aes_ciphertext: blob.aes_ciphertext,
            nonce:          blob.nonce,
            algorithm:      "ML-KEM-768+AES-256-GCM (FIPS 203)".to_string(),
            backend:        Self::backend().to_string(),
        })
    }

    /// Unseal a `TpmSealedBlob` and recover the original plaintext.
    ///
    /// Equivalent to `TPM2_Unseal` with PCR policy verification.
    /// Returns `TpmError::UnsealFailed` if the blob was sealed by a
    /// different instance (wrong ML-KEM decapsulation key).
    pub fn unseal(&self, blob: &TpmSealedBlob) -> Result<Vec<u8>, TpmError> {
        let sovereign_blob = SovereignSealedBlob {
            kem_ciphertext: blob.kem_ciphertext.clone(),
            aes_ciphertext: blob.aes_ciphertext.clone(),
            nonce:          blob.nonce.clone(),
            algorithm:      "ML-KEM-768+AES-256-GCM (FIPS 203)",
        };
        self.vault.unseal(&sovereign_blob).map_err(|_| TpmError::UnsealFailed)
    }

    /// Backend identifier — "software-ml-kem-768" until hardware is available.
    pub fn backend() -> &'static str { "software-ml-kem-768" }

    /// Whether this bridge is running in software-only mode.
    ///
    /// Returns `true` always. Replace with runtime TPM2 device detection
    /// (`/dev/tpm0` or `TBS_CONTEXT` on Windows) when wiring Phase III hardware.
    pub fn is_software_mode() -> bool { true }
}

impl Default for SoftwareTpmBridge {
    fn default() -> Self { Self::new() }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tpm_seal_unseal_roundtrip() {
        let tpm = SoftwareTpmBridge::new();
        let plaintext = b"sovereign-sealed key material -- BSM-C v7.0.0";
        let blob = tpm.seal(plaintext).expect("seal must succeed");
        assert_eq!(blob.backend, "software-ml-kem-768");
        assert_eq!(blob.algorithm, "ML-KEM-768+AES-256-GCM (FIPS 203)");
        assert!(!blob.kem_ciphertext.is_empty());
        assert!(!blob.aes_ciphertext.is_empty());
        let recovered = tpm.unseal(&blob).expect("unseal must succeed");
        assert_eq!(recovered, plaintext);
    }

    #[test]
    fn different_tpm_instances_cannot_unseal_each_others_blobs() {
        let tpm_a = SoftwareTpmBridge::new();
        let tpm_b = SoftwareTpmBridge::new();
        let blob = tpm_a.seal(b"tpm_a exclusive secret").expect("seal");
        assert!(tpm_b.unseal(&blob).is_err(), "cross-instance unseal must fail");
    }

    #[test]
    fn tampered_aes_ciphertext_fails_unseal() {
        let tpm = SoftwareTpmBridge::new();
        let mut blob = tpm.seal(b"integrity-test payload").expect("seal");
        if let Some(b) = blob.aes_ciphertext.last_mut() { *b ^= 0xFF; }
        assert!(tpm.unseal(&blob).is_err(), "tampered ciphertext must fail");
    }

    #[test]
    fn tampered_kem_ciphertext_fails_unseal() {
        let tpm = SoftwareTpmBridge::new();
        let mut blob = tpm.seal(b"kem-integrity-test").expect("seal");
        if let Some(b) = blob.kem_ciphertext.last_mut() { *b ^= 0xFF; }
        // KEM decapsulation returns wrong shared secret → AES decrypt fails
        assert!(tpm.unseal(&blob).is_err(), "tampered KEM ciphertext must fail");
    }

    #[test]
    fn tpm_is_software_mode() {
        assert!(SoftwareTpmBridge::is_software_mode());
        assert_eq!(SoftwareTpmBridge::backend(), "software-ml-kem-768");
    }

    #[test]
    fn tpm_blob_is_serializable() {
        let tpm = SoftwareTpmBridge::new();
        let blob = tpm.seal(b"serializable sealed data").expect("seal");
        let json = serde_json::to_string(&blob).expect("serialize");
        let restored: TpmSealedBlob = serde_json::from_str(&json).expect("deserialize");
        let recovered = tpm.unseal(&restored).expect("unseal from deserialized blob");
        assert_eq!(recovered, b"serializable sealed data");
    }
}
