// BSM-C Marker: krypt.vault()
// AES-256-GCM sealing for sovereign semantic memory with honey-deception fallback.

use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use argon2::{Algorithm, Argon2, Params, Version};
use eduba_library::auditor::AstNodeView;
use thiserror::Error;
use zeroize::Zeroize;

use crate::honey::HoneyPot;

const KRYPT_VAULT_SALT: &[u8; 16] = b"AUTARCH_VAULT__1";

#[derive(Debug, Error)]
pub enum SealError {
    #[error("vault key derivation failed: {0}")]
    KeyDerivation(String),
    #[error("vault cipher initialization failed")]
    CipherInitialization,
    #[error("vault seal failed")]
    EncryptionFailed,
}

#[derive(Debug, Error)]
pub enum DecryptionError {
    #[error("ciphertext is shorter than the AES-GCM nonce envelope")]
    InvalidCiphertext,
    #[error("vault authentication failed; synthetic AST issued instead")]
    HoneyAst(AstNodeView),
}

/// AES-256-GCM vault for Eduba semantic memory and sovereign state.
pub struct KryptVault {
    cipher: Aes256Gcm,
    key_material: Box<[u8; 32]>,
    honey_pot: HoneyPot,
}

impl KryptVault {
    /// Construct a vault from a sovereign passphrase using Argon2id.
    pub fn new(passphrase: &[u8]) -> Result<Self, SealError> {
        let params = Params::new(65_536, 3, 1, Some(32))
            .map_err(|err| SealError::KeyDerivation(err.to_string()))?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut key_material = Box::new([0u8; 32]);
        argon2
            .hash_password_into(passphrase, KRYPT_VAULT_SALT, key_material.as_mut())
            .map_err(|err| SealError::KeyDerivation(err.to_string()))?;

        let cipher = Aes256Gcm::new_from_slice(key_material.as_ref())
            .map_err(|_| SealError::CipherInitialization)?;

        Ok(Self {
            cipher,
            key_material,
            honey_pot: HoneyPot::new(),
        })
    }

    /// Encrypt a plaintext payload into `nonce || ciphertext`.
    pub fn seal(&self, plaintext: &[u8]) -> Result<Vec<u8>, SealError> {
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let ciphertext = self
            .cipher
            .encrypt(&nonce, plaintext)
            .map_err(|_| SealError::EncryptionFailed)?;

        let mut sealed = nonce.to_vec();
        sealed.extend_from_slice(&ciphertext);
        Ok(sealed)
    }

    /// Attempt to decrypt a sealed payload. Authentication failures are routed
    /// to Honey-Encryption so probe attempts receive plausible synthetic AST data.
    pub fn unseal(&self, ciphertext: &[u8]) -> Result<Vec<u8>, DecryptionError> {
        if ciphertext.len() < 12 {
            return Err(DecryptionError::InvalidCiphertext);
        }

        let (nonce_bytes, payload) = ciphertext.split_at(12);
        let nonce = Nonce::from_slice(nonce_bytes);

        self.cipher.decrypt(nonce, payload).map_err(|_| {
            DecryptionError::HoneyAst(
                self.honey_pot
                    .generate_honey_ast(self.key_material.as_ref()),
            )
        })
    }
}

impl Drop for KryptVault {
    fn drop(&mut self) {
        self.key_material.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::{DecryptionError, KryptVault};

    #[test]
    fn seal_then_unseal_recovers_plaintext() {
        let vault = KryptVault::new(b"sovereign-passphrase").expect("vault");
        let sealed = vault.seal(b"semantic memory").expect("seal");
        let unsealed = vault.unseal(&sealed).expect("unseal");

        assert_eq!(unsealed, b"semantic memory");
    }

    #[test]
    fn wrong_key_yields_honey_ast() {
        let vault = KryptVault::new(b"correct-passphrase").expect("vault");
        let sealed = vault.seal(b"semantic memory").expect("seal");

        let wrong_vault = KryptVault::new(b"probe-passphrase").expect("wrong vault");
        let err = wrong_vault.unseal(&sealed).expect_err("honey");

        match err {
            DecryptionError::HoneyAst(ast) => {
                assert!(ast.file_id.starts_with("honey://ast/"));
                assert!(!ast.source_excerpt.is_empty());
            }
            DecryptionError::InvalidCiphertext => {
                panic!("expected honey AST for authenticated decrypt failure")
            }
        }
    }
}
