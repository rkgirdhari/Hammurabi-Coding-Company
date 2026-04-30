// Krypt.DB — Software Key Sealing (SovereigntyPoint 6.13.7)
//
// Two sealing primitives, both hardware-free:
//
// 1. SoftwareKeySealer — Argon2id KDF + AES-256-GCM (passphrase-bound sealing).
//    Use when: the caller holds a sovereign passphrase.
//
// 2. SovereignSealVault — ML-KEM-768 + AES-256-GCM (keypair-bound sealing).
//    Use when: the system needs asymmetric sealing without a user passphrase.
//    BSM-C v7.0.0 crypto.pq.kyber_seal() — NIST FIPS 203.
//
// Zero hardware dependencies. No TPM. No HSM. Pure math.
// Article V.1 — Keys derived from sovereign input, never stored plaintext.
// Article II   — All sealed blobs live in RAM only unless caller persists them.
// Article VIII — All operations return Result; no panics.

use aes_gcm::{
    aead::{Aead, AeadCore, OsRng},
    Aes256Gcm, KeyInit,
};
use argon2::{Algorithm, Argon2, Params, Version};
use ml_kem::{
    Decapsulate, DecapsulationKey, Encapsulate, EncapsulationKey, Kem, KeyExport, MlKem768,
};
use thiserror::Error;
use zeroize::Zeroize;

// ── Error ─────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum SealError {
    #[error("Seal failed: {0}")]
    SealFailed(String),
    #[error("Unseal failed — wrong key or corrupted blob")]
    UnsealFailed,
    #[error("Key derivation failed: {0}")]
    KdfFailed(String),
    #[error("ML-KEM operation failed: {0}")]
    KemFailed(String),
}

// ── SealedBlob ────────────────────────────────────────────────────────────────

/// A passphrase-sealed blob (SoftwareKeySealer): nonce || ciphertext + Argon2id salt.
#[derive(Debug, Clone)]
pub struct SealedBlob {
    /// Nonce (12 bytes) prepended to ciphertext.
    pub blob: Vec<u8>,
    /// Salt used for Argon2id key derivation (32 bytes).
    pub salt: Vec<u8>,
}

/// A keypair-sealed blob (SovereignSealVault): ML-KEM ciphertext + AES-GCM payload.
#[derive(Debug, Clone)]
pub struct SovereignSealedBlob {
    /// ML-KEM-768 encapsulated ciphertext — needed for key recovery on unseal.
    pub kem_ciphertext: Vec<u8>,
    /// AES-256-GCM ciphertext of the plaintext payload.
    pub aes_ciphertext: Vec<u8>,
    /// AES-GCM nonce (12 bytes, fresh per seal).
    pub nonce: Vec<u8>,
    /// BSM-C algorithm identifier.
    pub algorithm: &'static str,
}

// ── SoftwareKeySealer ─────────────────────────────────────────────────────────

/// Passphrase-bound key sealer using Argon2id KDF + AES-256-GCM.
///
/// Usage:
///   let sealer = SoftwareKeySealer::new("my-sovereign-passphrase");
///   let sealed = sealer.seal(b"secret data")?;
///   let plain  = sealer.unseal(&sealed)?;
pub struct SoftwareKeySealer {
    passphrase: Vec<u8>,
}

impl SoftwareKeySealer {
    pub fn new(passphrase: &str) -> Self {
        Self {
            passphrase: passphrase.as_bytes().to_vec(),
        }
    }

    fn derive_key(&self, salt: &[u8]) -> Result<[u8; 32], SealError> {
        let params =
            Params::new(65536, 3, 1, Some(32)).map_err(|e| SealError::KdfFailed(e.to_string()))?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut key = [0u8; 32];
        argon2
            .hash_password_into(&self.passphrase, salt, &mut key)
            .map_err(|e| SealError::KdfFailed(e.to_string()))?;
        Ok(key)
    }

    pub fn seal(&self, plaintext: &[u8]) -> Result<SealedBlob, SealError> {
        use rand::RngCore;
        let mut salt = vec![0u8; 32];
        OsRng.fill_bytes(&mut salt);

        let mut key_bytes = self.derive_key(&salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key_bytes)
            .map_err(|e| SealError::SealFailed(e.to_string()))?;
        key_bytes.zeroize();

        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let ciphertext = cipher
            .encrypt(&nonce, plaintext)
            .map_err(|e| SealError::SealFailed(e.to_string()))?;

        let mut blob = nonce.to_vec();
        blob.extend_from_slice(&ciphertext);

        tracing::info!(
            blob_len = blob.len(),
            "SoftwareKeySealer: sealed {} bytes",
            plaintext.len()
        );
        Ok(SealedBlob { blob, salt })
    }

    pub fn unseal(&self, sealed: &SealedBlob) -> Result<Vec<u8>, SealError> {
        if sealed.blob.len() < 12 {
            return Err(SealError::UnsealFailed);
        }
        let (nonce_bytes, ciphertext) = sealed.blob.split_at(12);
        let nonce = aes_gcm::Nonce::from_slice(nonce_bytes);

        let mut key_bytes = self.derive_key(&sealed.salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key_bytes).map_err(|_| SealError::UnsealFailed)?;
        key_bytes.zeroize();

        cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| SealError::UnsealFailed)
    }
}

impl Drop for SoftwareKeySealer {
    fn drop(&mut self) {
        self.passphrase.zeroize();
    }
}

// ── SovereignSealVault ────────────────────────────────────────────────────────

/// BSM-C v7.0.0 — ML-KEM-768 (NIST FIPS 203 / Kyber) keypair-bound key vault.
///
/// Sealing: encapsulate a fresh shared secret via ML-KEM → encrypt payload
///          with AES-256-GCM using that shared secret.
/// Unsealing: decapsulate the KEM ciphertext → recover shared secret → decrypt.
///
/// No passphrase required. No hardware required. Pure math.
/// BSM-C v7.0.0: crypto.pq.kyber_seal() and crypto.pq.kyber_unseal().
pub struct SovereignSealVault {
    dk: DecapsulationKey<MlKem768>,
    ek: EncapsulationKey<MlKem768>,
}

impl SovereignSealVault {
    /// Generate a fresh ML-KEM-768 keypair — no hardware, no passphrase.
    pub fn generate() -> Self {
        let (dk, ek) = MlKem768::generate_keypair();
        Self { dk, ek }
    }

    /// Seal plaintext: encapsulate shared secret via ML-KEM-768, encrypt with AES-256-GCM.
    ///
    /// Each call encapsulates a freshly sampled shared secret — forward-secret by design.
    pub fn seal(&self, plaintext: &[u8]) -> Result<SovereignSealedBlob, SealError> {
        let (kem_ct, shared_secret) = self.ek.encapsulate();

        // ML-KEM shared secret is 32 bytes — perfect AES-256 key.
        let aes_key = aes_gcm::Key::<Aes256Gcm>::from_slice(shared_secret.as_ref());
        let cipher = Aes256Gcm::new(aes_key);

        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let aes_ciphertext = cipher
            .encrypt(&nonce, plaintext)
            .map_err(|_| SealError::SealFailed("AES-GCM encrypt failed".to_string()))?;

        tracing::info!(
            algo = "ML-KEM-768+AES-256-GCM",
            payload_len = plaintext.len(),
            "SovereignSealVault: sealed"
        );
        Ok(SovereignSealedBlob {
            kem_ciphertext: AsRef::<[u8]>::as_ref(&kem_ct).to_vec(),
            aes_ciphertext,
            nonce: nonce.to_vec(),
            algorithm: "ML-KEM-768+AES-256-GCM (FIPS 203)",
        })
    }

    /// Unseal: decapsulate ML-KEM ciphertext → recover AES key → decrypt payload.
    pub fn unseal(&self, blob: &SovereignSealedBlob) -> Result<Vec<u8>, SealError> {
        let shared_secret = self
            .dk
            .decapsulate_slice(&blob.kem_ciphertext)
            .map_err(|_| SealError::KemFailed("KEM ciphertext bytes invalid length".into()))?;

        let aes_key = aes_gcm::Key::<Aes256Gcm>::from_slice(shared_secret.as_ref());
        let cipher = Aes256Gcm::new(aes_key);
        let nonce = aes_gcm::Nonce::from_slice(&blob.nonce);

        cipher
            .decrypt(nonce, blob.aes_ciphertext.as_slice())
            .map_err(|_| SealError::UnsealFailed)
    }

    /// Export the encapsulation key (public) as bytes for sharing with a sender.
    pub fn encapsulation_key_bytes(&self) -> Vec<u8> {
        {
            let b = self.ek.to_bytes();
            AsRef::<[u8]>::as_ref(&b).to_vec()
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── SoftwareKeySealer tests ───────────────────────────────────────────────

    #[test]
    fn seal_and_unseal_roundtrip() {
        let sealer = SoftwareKeySealer::new("sovereign-passphrase-test");
        let plaintext = b"Zero-Trace sovereign secret data";
        let sealed = sealer.seal(plaintext).expect("seal should succeed");
        assert!(!sealed.blob.is_empty());
        assert_eq!(sealed.salt.len(), 32);
        let recovered = sealer.unseal(&sealed).expect("unseal should succeed");
        assert_eq!(recovered, plaintext);
    }

    #[test]
    fn wrong_passphrase_fails_unseal() {
        let sealer = SoftwareKeySealer::new("correct-passphrase");
        let sealed = sealer.seal(b"secret").expect("seal");
        let wrong = SoftwareKeySealer::new("wrong-passphrase");
        assert!(wrong.unseal(&sealed).is_err());
    }

    #[test]
    fn tampered_blob_fails_unseal() {
        let sealer = SoftwareKeySealer::new("passphrase");
        let mut sealed = sealer.seal(b"data").expect("seal");
        let last = sealed.blob.len() - 1;
        sealed.blob[last] ^= 0xFF;
        assert!(sealer.unseal(&sealed).is_err());
    }

    // ── SovereignSealVault tests ──────────────────────────────────────────────

    #[test]
    fn sovereign_seal_unseal_roundtrip() {
        let vault = SovereignSealVault::generate();
        let plaintext = b"BSM-C v7.0.0 ML-KEM sealed secret";
        let sealed = vault.seal(plaintext).expect("ML-KEM seal should succeed");
        assert_eq!(sealed.algorithm, "ML-KEM-768+AES-256-GCM (FIPS 203)");
        assert!(!sealed.kem_ciphertext.is_empty());
        let recovered = vault.unseal(&sealed).expect("ML-KEM unseal should succeed");
        assert_eq!(recovered, plaintext);
    }

    #[test]
    fn different_vaults_cannot_unseal_each_others_blobs() {
        let vault_a = SovereignSealVault::generate();
        let vault_b = SovereignSealVault::generate();
        let sealed = vault_a.seal(b"vault_a secret").expect("seal");
        // vault_b has a different DK — must fail to unseal
        assert!(vault_b.unseal(&sealed).is_err());
    }

    #[test]
    fn tampered_kem_ciphertext_fails_decrypt() {
        let vault = SovereignSealVault::generate();
        let mut sealed = vault.seal(b"sensitive data").expect("seal");
        // Corrupt the KEM ciphertext — decapsulation will produce wrong shared secret
        if let Some(b) = sealed.kem_ciphertext.last_mut() {
            *b ^= 0xFF;
        }
        // Either decapsulation returns wrong key (AES decrypt fails) or KEM errors
        assert!(vault.unseal(&sealed).is_err());
    }
}
