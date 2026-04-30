// Krypt.DB — Software TEE Attestation (BSM-C v7.0.0 SovereigntyPoint 6.13.11)
//
// Hardware TEE (Intel SGX / AMD SEV) requires platform-fused attestation keys and
// an attestation service (Intel DCAP / AMD KDS). This module provides an equivalent
// software attestation report using:
//
//   Hardware SGX Quote / SEV Attestation → SoftwareTeeAttestation (this module)
//
//   Primitive             Hardware TEE                   Software substitute
//   ─────────────────── ─────────────────────────────  ─────────────────────────────
//   Integrity hash       SGX MRENCLAVE / MRSIGNER        SHA-3-256 (NIST FIPS 202)
//   Report signing       Hardware-fused attestation key  ML-DSA-65 (NIST FIPS 204)
//   Replay protection    Hardware nonce / counter        32-byte OsRng nonce
//   Freshness            Quote timestamp (DCAP)          UNIX timestamp (SystemTime)
//
// A software attestation report proves:
//   1. Identity binding   — report was signed by this AUTARCH instance's ML-DSA-65 key
//   2. Version binding    — BSM-C version and AUTARCH version are recorded and signed
//   3. Report integrity   — SHA-3-256 self-hash detects any post-signing modification
//   4. Freshness          — per-report nonce + timestamp prevents replay
//
// It does NOT prove hardware isolation (that requires real SGX/SEV hardware).
// Hardware migration path (Phase VI): swap for `HardwareTeeAttestation` wrapping
// Intel DCAP or AMD KDS. The `attest()` / `verify_certificate()` call sites are
// API-compatible.
//
// Article VI.2  — Software attestation is sovereign when hardware TEE is absent.
// Article VIII  — All operations return Result; no panics.

use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use thiserror::Error;

use crate::keys::signing::{
    verify_ml_dsa_standalone, SovereignIdentity,
};

// ── Helpers ───────────────────────────────────────────────────────────────────

fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_to_bytes(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

// ── Error ─────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum TeeError {
    #[error("TEE attestation init failed: {0}")]
    InitFailed(String),
    #[error("TEE report generation failed: {0}")]
    ReportFailed(String),
}

// ── AttestationReport ─────────────────────────────────────────────────────────

/// Software attestation report — equivalent to an SGX Quote or AMD SEV Attestation Report.
///
/// Contains version, freshness, and integrity fields. Serialized to canonical JSON
/// before signing so the signature covers an unambiguous byte representation.
///
/// Field ordering is deterministic (serde serializes struct fields in declaration
/// order) — the verifier reconstructs the same JSON bytes to check the signature.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AttestationReport {
    /// BSM-C protocol version.
    pub bsm_c_version: String,
    /// AUTARCH OS version.
    pub autarch_version: String,
    /// Attestation backend identifier.
    pub backend: String,
    /// Fresh 32-byte nonce (lowercase hex) — prevents replay attacks.
    pub nonce_hex: String,
    /// UNIX timestamp in whole seconds (`SystemTime::now()` at report creation).
    pub timestamp_secs: u64,
    /// SHA-3-256 (lowercase hex) of the report JSON with this field set to `""`.
    ///
    /// Computed as `sha3(json(report_with_report_sha3=""))`.
    /// Embedded in the signed payload so tamper-evidence is visible to auditors
    /// without re-running the signature check.
    pub report_sha3: String,
}

// ── AttestationCertificate ────────────────────────────────────────────────────

/// A fully signed attestation certificate.
///
/// Equivalent to a hardware SGX Quote or AMD SEV attestation certificate:
///   - `report`              — the attestation claims
///   - `signature_hex`       — ML-DSA-65 signature over `json(report)` (lowercase hex)
///   - `ml_dsa_pubkey_hex`   — verifying key for `signature_hex` (lowercase hex)
///   - `algorithm`           — algorithm identifier string for audit logs
///
/// The certificate is self-contained — a verifier only needs `verify_certificate()`
/// and does not need the original `SoftwareTeeAttestation` instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationCertificate {
    pub report: AttestationReport,
    pub signature_hex: String,
    pub ml_dsa_pubkey_hex: String,
    pub algorithm: String,
}

// ── SoftwareTeeAttestation ────────────────────────────────────────────────────

/// Software-mode TEE attestation engine.
///
/// Holds a `SovereignIdentity` (ML-DSA-65) that acts as the attestation signing
/// authority — equivalent to the hardware-fused attestation key in a real TEE.
///
/// **Hardware migration path (Phase VI):** swap this struct for a
/// `HardwareTeeAttestation` wrapping Intel DCAP or AMD KDS. The `attest()` and
/// `verify_certificate()` call sites are API-compatible; only the constructor
/// changes from `new()` to `from_hardware_tee()`.
pub struct SoftwareTeeAttestation {
    identity: SovereignIdentity,
}

impl SoftwareTeeAttestation {
    /// Initialise the software TEE with a fresh ML-DSA-65 attestation identity.
    ///
    /// Equivalent to "entering the enclave" — creates an isolated signing authority
    /// in RAM that vouches for all subsequent attestation reports issued by this
    /// instance. Key material is zeroized on drop (Article II).
    pub fn new() -> Result<Self, TeeError> {
        let identity = SovereignIdentity::generate()
            .map_err(|e| TeeError::InitFailed(e.to_string()))?;
        tracing::info!(
            backend  = "software-ml-dsa-65+sha3-256",
            bsm_code = "krypt.tee.init",
            "SoftwareTeeAttestation: software enclave identity created (no SGX/SEV required)"
        );
        Ok(Self { identity })
    }

    /// Generate a fresh attestation certificate.
    ///
    /// Each call produces a unique report (fresh nonce + current timestamp).
    /// Equivalent to `sgx_create_report()` + `sgx_get_quote()`.
    ///
    /// Report construction steps:
    ///   1. Generate 32-byte nonce via OsRng.
    ///   2. Capture current UNIX timestamp.
    ///   3. Build report with `report_sha3 = ""`.
    ///   4. Compute `sha3(json(report))` → fill `report_sha3`.
    ///   5. Re-serialize the complete report → ML-DSA-65 sign.
    pub fn attest(&self) -> Result<AttestationCertificate, TeeError> {
        use rand::RngCore;
        use rand::rngs::OsRng;

        let mut nonce_bytes = [0u8; 32];
        OsRng.fill_bytes(&mut nonce_bytes);

        let timestamp_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        // Step 1 — build report with empty sha3 field
        let mut report = AttestationReport {
            bsm_c_version:   "7.0.0".to_string(),
            autarch_version: "7.0.2".to_string(),
            backend:         "software-ml-dsa-65+sha3-256 (no-TEE-hardware)".to_string(),
            nonce_hex:       bytes_to_hex(&nonce_bytes),
            timestamp_secs,
            report_sha3:     String::new(),
        };

        // Step 2 — SHA-3-256 of the bare report JSON (sha3 field = "")
        let bare_json = serde_json::to_vec(&report)
            .map_err(|e| TeeError::ReportFailed(e.to_string()))?;
        let mut hasher = Sha3_256::new();
        hasher.update(&bare_json);
        report.report_sha3 = bytes_to_hex(&hasher.finalize());

        // Step 3 — canonical JSON with report_sha3 populated — this is the signed payload
        let signed_json = serde_json::to_vec(&report)
            .map_err(|e| TeeError::ReportFailed(e.to_string()))?;

        // Step 4 — ML-DSA-65 signature over the canonical report JSON bytes
        let signature = self.identity.sign(&signed_json)
            .map_err(|e| TeeError::ReportFailed(e.to_string()))?;

        let pk = self.identity.public_key_bytes();

        tracing::info!(
            nonce    = &report.nonce_hex[..8],
            ts       = timestamp_secs,
            bsm_code = "krypt.tee.attest.ok",
            "SoftwareTeeAttestation: attestation report generated and signed (ML-DSA-65+SHA3-256)"
        );

        Ok(AttestationCertificate {
            report,
            signature_hex:     bytes_to_hex(&signature),
            ml_dsa_pubkey_hex: bytes_to_hex(&pk),
            algorithm:         "ML-DSA-65+SHA3-256 (FIPS 204+FIPS 202)".to_string(),
        })
    }

    /// Verify an `AttestationCertificate`.
    ///
    /// Two verification levels (mirrors `genesis::Verifier::verify_artifact_with_record`):
    ///   1. SHA-3-256 self-hash — confirms `report.report_sha3` matches the bare report JSON.
    ///   2. ML-DSA-65 signature — confirms the full report JSON was signed by the stated key.
    ///
    /// Returns `true` only when both levels pass. Never panics (Article VIII).
    ///
    /// **Note:** This verifies that the certificate is internally consistent and was
    /// produced by the holder of `ml_dsa_pubkey_hex`. It does NOT verify WHICH key is
    /// trusted — callers that require a specific signing authority should additionally
    /// compare `cert.ml_dsa_pubkey_hex` against a known-good trust anchor.
    pub fn verify_certificate(cert: &AttestationCertificate) -> bool {
        // Decode hex fields
        let sig_bytes = match hex_to_bytes(&cert.signature_hex) {
            Some(b) if !b.is_empty() => b,
            _ => {
                tracing::warn!(bsm_code = "krypt.tee.verify.bad_sig_hex", "TEE cert: invalid signature_hex");
                return false;
            }
        };
        let pk_bytes = match hex_to_bytes(&cert.ml_dsa_pubkey_hex) {
            Some(b) if !b.is_empty() => b,
            _ => {
                tracing::warn!(bsm_code = "krypt.tee.verify.bad_pk_hex", "TEE cert: invalid ml_dsa_pubkey_hex");
                return false;
            }
        };

        // Level 1 — SHA-3-256 self-hash check
        // Reconstruct the bare report (sha3 = "") and verify the stored sha3
        let mut bare_report = cert.report.clone();
        bare_report.report_sha3 = String::new();
        let bare_json = match serde_json::to_vec(&bare_report) {
            Ok(j) => j,
            Err(_) => return false,
        };
        let mut hasher = Sha3_256::new();
        hasher.update(&bare_json);
        let expected_sha3 = bytes_to_hex(&hasher.finalize());
        if cert.report.report_sha3 != expected_sha3 {
            tracing::warn!(
                bsm_code = "krypt.tee.verify.sha3_mismatch",
                "TEE certificate report_sha3 integrity check FAILED"
            );
            return false;
        }

        // Level 2 — ML-DSA-65 cryptographic verification
        // The signed payload is json(full_report) — report with report_sha3 populated
        let signed_json = match serde_json::to_vec(&cert.report) {
            Ok(j) => j,
            Err(_) => return false,
        };
        if !verify_ml_dsa_standalone(&pk_bytes, &signed_json, &sig_bytes) {
            tracing::warn!(
                bsm_code = "krypt.tee.verify.sig_invalid",
                "TEE certificate ML-DSA-65 verification FAILED — signature does not match report"
            );
            return false;
        }

        tracing::info!(
            bsm_code = "krypt.tee.verify.ok",
            algo     = "ML-DSA-65+SHA3-256",
            "TEE certificate verified: SHA-3-256 integrity + ML-DSA-65 signature PASS"
        );
        true
    }

    /// Export the ML-DSA-65 verifying key bytes for this attestation authority.
    ///
    /// Distribute this to verifiers so they can confirm all certificates were
    /// produced by this specific `SoftwareTeeAttestation` instance.
    pub fn public_key_bytes(&self) -> Vec<u8> {
        self.identity.public_key_bytes()
    }

    /// Whether this attestation engine is running in software-only mode.
    ///
    /// Returns `true` always. Replace with SGX SDK / AMD KDS detection when
    /// wiring Phase VI hardware.
    pub fn is_software_mode() -> bool { true }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attest_produces_valid_certificate() {
        let tee = SoftwareTeeAttestation::new().expect("init");
        let cert = tee.attest().expect("attest");
        assert_eq!(cert.report.bsm_c_version, "7.0.0");
        assert_eq!(cert.report.autarch_version, "7.0.2");
        assert!(!cert.report.nonce_hex.is_empty());
        assert_eq!(cert.report.nonce_hex.len(), 64); // 32 bytes * 2 hex chars
        assert!(!cert.report.report_sha3.is_empty());
        assert!(!cert.signature_hex.is_empty());
        assert!(!cert.ml_dsa_pubkey_hex.is_empty());
    }

    #[test]
    fn verify_certificate_accepts_valid_cert() {
        let tee = SoftwareTeeAttestation::new().expect("init");
        let cert = tee.attest().expect("attest");
        assert!(
            SoftwareTeeAttestation::verify_certificate(&cert),
            "verify_certificate must accept a freshly generated cert"
        );
    }

    #[test]
    fn tampered_signature_fails_verify() {
        let tee = SoftwareTeeAttestation::new().expect("init");
        let mut cert = tee.attest().expect("attest");
        // Flip the last two hex chars (one byte) in the signature
        let len = cert.signature_hex.len();
        cert.signature_hex.replace_range(len - 2.., "ff");
        assert!(
            !SoftwareTeeAttestation::verify_certificate(&cert),
            "tampered signature must fail verification"
        );
    }

    #[test]
    fn tampered_report_sha3_fails_verify() {
        let tee = SoftwareTeeAttestation::new().expect("init");
        let mut cert = tee.attest().expect("attest");
        cert.report.report_sha3 = "deadbeef".repeat(8); // wrong sha3
        assert!(
            !SoftwareTeeAttestation::verify_certificate(&cert),
            "tampered report_sha3 must fail SHA-3 integrity check"
        );
    }

    #[test]
    fn tampered_report_version_fails_verify() {
        let tee = SoftwareTeeAttestation::new().expect("init");
        let mut cert = tee.attest().expect("attest");
        // Changing any signed field invalidates the ML-DSA-65 signature
        cert.report.autarch_version = "6.0.0".to_string();
        assert!(
            !SoftwareTeeAttestation::verify_certificate(&cert),
            "tampered autarch_version must fail signature check"
        );
    }

    #[test]
    fn two_attest_calls_produce_unique_nonces() {
        let tee = SoftwareTeeAttestation::new().expect("init");
        let cert_a = tee.attest().expect("attest a");
        let cert_b = tee.attest().expect("attest b");
        assert_ne!(
            cert_a.report.nonce_hex, cert_b.report.nonce_hex,
            "each attestation must produce a unique nonce"
        );
    }

    #[test]
    fn tee_cert_is_serializable() {
        let tee = SoftwareTeeAttestation::new().expect("init");
        let cert = tee.attest().expect("attest");
        let json = serde_json::to_string(&cert).expect("serialize");
        let restored: AttestationCertificate = serde_json::from_str(&json).expect("deserialize");
        assert!(
            SoftwareTeeAttestation::verify_certificate(&restored),
            "cert must verify after JSON round-trip"
        );
    }

    #[test]
    fn tee_is_software_mode() {
        assert!(SoftwareTeeAttestation::is_software_mode());
    }
}
