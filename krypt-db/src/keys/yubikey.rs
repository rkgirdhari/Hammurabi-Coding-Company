// Krypt.DB — Software YubiKey PIV Bridge (BSM-C v7.0.0 SovereigntyPoint 6.13.10)
//
// Hardware YubiKey 5 Series PIV requires the `yubico-piv-tool` C library and a
// physical USB token. This module provides the identical PIV slot API backed by:
//
//   PIV sign   (RSA-2048 / ECDSA-P256) → ML-DSA-65 (NIST FIPS 204)
//   PIV verify (RSA / ECDSA)            → verify_ml_dsa_standalone
//   PIV decrypt (RSA OAEP)              → ML-KEM-768 + AES-256-GCM (NIST FIPS 203)
//
// Fallback chain (Phase III hardware path, when a YubiKey 5 is available):
//   Real YubiKey (yubico-piv-tool) → SoftwareYubiKeyBridge (this module) → SoftwareKeySealer (Argon2id)
//
// Article V.2  — Post-quantum keys are sovereign when YubiKey hardware is absent.
// Article VIII — All operations return Result; no panics.
// #![forbid(unsafe_code)] — zero FFI, zero C library, zero USB dependency.

use thiserror::Error;
use crate::keys::sealing::{SealError, SovereignSealVault, SovereignSealedBlob};
use crate::keys::signing::{verify_ml_dsa_standalone, SovereignIdentity, SovereignIdentityError};

// ── Error ─────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum YubiKeyError {
    #[error("YubiKey initialisation failed: {0}")]
    InitFailed(String),
    #[error("YubiKey sign failed: {0}")]
    SignFailed(String),
    #[error("YubiKey decrypt failed — wrong bridge instance or corrupted blob")]
    DecryptFailed,
}

impl From<SovereignIdentityError> for YubiKeyError {
    fn from(e: SovereignIdentityError) -> Self {
        YubiKeyError::SignFailed(e.to_string())
    }
}

// ── SoftwareYubiKeyBridge ─────────────────────────────────────────────────────

/// Software-mode YubiKey 5 PIV bridge.
///
/// Provides the YubiKey PIV slot API (`sign` / `verify` / `decrypt`) backed by:
///   - `SovereignIdentity` (ML-DSA-65 + Ed25519) for signing — replaces RSA-2048/ECDSA
///   - `SovereignSealVault` (ML-KEM-768) for key transport — replaces RSA OAEP decrypt
///
/// **Hardware migration path (Phase III):** swap this struct for a `YubiKeyManager`
/// wrapping `yubico-piv-tool`. The `sign()` / `verify()` / `decrypt()` call sites are
/// API-compatible; only `generate()` changes to `from_yubikey_piv_slot()`.
pub struct SoftwareYubiKeyBridge {
    identity: SovereignIdentity,
    vault: SovereignSealVault,
}

impl SoftwareYubiKeyBridge {
    /// Generate a fresh software YubiKey identity.
    ///
    /// Equivalent to `ykman piv keys generate` — creates a new ML-DSA-65
    /// signing keypair and ML-KEM-768 encryption keypair in RAM.
    /// All key material is zeroized on drop (Article II).
    pub fn generate() -> Result<Self, YubiKeyError> {
        let identity = SovereignIdentity::generate()
            .map_err(|e| YubiKeyError::InitFailed(e.to_string()))?;
        tracing::info!(
            backend = "software-ml-dsa-65+ml-kem-768",
            "SoftwareYubiKeyBridge: software PIV identity generated (no YubiKey required)"
        );
        Ok(Self {
            identity,
            vault: SovereignSealVault::generate(),
        })
    }

    /// Sign `data` using ML-DSA-65 (replaces YubiKey PIV RSA-2048 / ECDSA-P256).
    ///
    /// Equivalent to `ykman piv sign --slot 9a`.
    pub fn sign(&self, data: &[u8]) -> Result<Vec<u8>, YubiKeyError> {
        self.identity.sign(data).map_err(YubiKeyError::from)
    }

    /// Verify a ML-DSA-65 signature against this bridge's public key.
    ///
    /// Equivalent to verifying the PIV attestation certificate.
    /// Returns `true` only when the signature is cryptographically valid.
    pub fn verify(&self, data: &[u8], signature: &[u8]) -> bool {
        verify_ml_dsa_standalone(&self.identity.public_key_bytes(), data, signature)
    }

    /// Seal a plaintext to this bridge's ML-KEM-768 encapsulation key.
    ///
    /// Equivalent to encrypting data to the PIV `KEY_MANAGEMENT` slot public key.
    /// The plaintext can then be recovered by this bridge via `decrypt()`.
    pub fn seal_for_self(&self, plaintext: &[u8]) -> Result<SovereignSealedBlob, SealError> {
        self.vault.seal(plaintext)
    }

    /// Decrypt a `SovereignSealedBlob` sealed to this bridge's ML-KEM-768 public key.
    ///
    /// Equivalent to PIV RSA OAEP decrypt on the `KEY_MANAGEMENT` slot.
    pub fn decrypt(&self, blob: &SovereignSealedBlob) -> Result<Vec<u8>, YubiKeyError> {
        self.vault.unseal(blob).map_err(|_| YubiKeyError::DecryptFailed)
    }

    /// Export the ML-DSA-65 verifying key bytes (public key) for distribution to verifiers.
    ///
    /// Equivalent to exporting the PIV slot 9a attestation certificate public key.
    pub fn public_key_bytes(&self) -> Vec<u8> {
        self.identity.public_key_bytes()
    }

    /// Export the ML-KEM-768 encapsulation key bytes so senders can seal to this bridge.
    ///
    /// Equivalent to the public portion of the PIV `KEY_MANAGEMENT` slot key.
    pub fn encapsulation_key_bytes(&self) -> Vec<u8> {
        self.vault.encapsulation_key_bytes()
    }

    /// Backend identifier — "software-ml-dsa-65+ml-kem-768" until hardware is wired.
    pub fn backend() -> &'static str { "software-ml-dsa-65+ml-kem-768" }

    /// Whether this bridge is running in software-only mode.
    ///
    /// Returns `true` always. Replace with USB device detection
    /// (via `pcsc` crate + ATR matching) when wiring Phase III hardware.
    pub fn is_software_mode() -> bool { true }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yubikey_sign_verify_roundtrip() {
        let yk = SoftwareYubiKeyBridge::generate().expect("generate");
        let msg = b"sovereign PIV signature -- BSM-C v7.0.0";
        let sig = yk.sign(msg).expect("sign must succeed");
        assert!(yk.verify(msg, &sig), "verify must accept own signature");
    }

    #[test]
    fn yubikey_tampered_message_fails_verify() {
        let yk = SoftwareYubiKeyBridge::generate().expect("generate");
        let sig = yk.sign(b"original message").expect("sign");
        assert!(!yk.verify(b"tampered message", &sig), "tampered message must fail verify");
    }

    #[test]
    fn yubikey_tampered_signature_fails_verify() {
        let yk = SoftwareYubiKeyBridge::generate().expect("generate");
        let msg = b"integrity check";
        let mut sig = yk.sign(msg).expect("sign");
        if let Some(b) = sig.last_mut() { *b ^= 0xFF; }
        assert!(!yk.verify(msg, &sig), "tampered signature must fail verify");
    }

    #[test]
    fn yubikey_seal_decrypt_roundtrip() {
        let yk = SoftwareYubiKeyBridge::generate().expect("generate");
        let plaintext = b"key-transport payload -- ML-KEM-768 PIV decrypt";
        let blob = yk.seal_for_self(plaintext).expect("seal_for_self must succeed");
        let recovered = yk.decrypt(&blob).expect("decrypt must succeed");
        assert_eq!(recovered, plaintext);
    }

    #[test]
    fn yubikey_cross_instance_verify_rejects() {
        let yk_a = SoftwareYubiKeyBridge::generate().expect("yk_a");
        let yk_b = SoftwareYubiKeyBridge::generate().expect("yk_b");
        let sig = yk_a.sign(b"cross-instance test").expect("sign");
        // yk_b verifies against its own (different) public key — must fail
        assert!(!yk_b.verify(b"cross-instance test", &sig));
    }

    #[test]
    fn yubikey_cross_instance_decrypt_rejects() {
        let yk_a = SoftwareYubiKeyBridge::generate().expect("yk_a");
        let yk_b = SoftwareYubiKeyBridge::generate().expect("yk_b");
        let blob = yk_a.seal_for_self(b"yk_a exclusive").expect("seal");
        // yk_b holds a different DK — decapsulation produces wrong shared secret → AES fails
        assert!(yk_b.decrypt(&blob).is_err(), "cross-instance decrypt must fail");
    }

    #[test]
    fn yubikey_is_software_mode() {
        assert!(SoftwareYubiKeyBridge::is_software_mode());
        assert_eq!(SoftwareYubiKeyBridge::backend(), "software-ml-dsa-65+ml-kem-768");
    }

    #[test]
    fn yubikey_public_keys_are_non_empty() {
        let yk = SoftwareYubiKeyBridge::generate().expect("generate");
        assert!(!yk.public_key_bytes().is_empty());
        assert!(!yk.encapsulation_key_bytes().is_empty());
    }
}
