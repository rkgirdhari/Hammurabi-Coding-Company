use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use argon2::Argon2;
use thiserror::Error;
use zeroize::Zeroize;

#[derive(Error, Debug)]
pub enum CipherError {
    #[error("Encryption failed")]
    EncryptionFailed,
    #[error("Decryption failed — data corrupted or wrong key")]
    DecryptionFailed,
    #[error("Key derivation failed: {0}")]
    KeyDerivation(String),
    #[error("Invalid ciphertext length")]
    InvalidLength,
}

/// AES-256-GCM cipher with Argon2id key derivation.
/// The key is zeroized on drop.
pub struct AesGcmCipher {
    key: Box<[u8; 32]>,
}

impl AesGcmCipher {
    /// Derive a 256-bit key from a password using Argon2id.
    pub fn derive_from_password(password: &[u8]) -> Result<Self, CipherError> {
        // Use a fixed salt for deterministic key derivation from master password.
        // In production, salt should be stored alongside the database.
        let salt = [
            0x41u8, 0x55, 0x54, 0x41, 0x52, 0x43, 0x48, 0x5f, 0x4b, 0x45, 0x59, 0x5f, 0x53, 0x41,
            0x4c, 0x54,
        ]; // "AUTARCH_KEY_SALT"

        let argon2 = Argon2::default();
        let mut key = Box::new([0u8; 32]);

        argon2
            .hash_password_into(password, &salt, key.as_mut())
            .map_err(|e| CipherError::KeyDerivation(e.to_string()))?;

        Ok(Self { key })
    }

    /// Encrypt plaintext. Returns nonce (12 bytes) + ciphertext.
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CipherError> {
        let key = Key::<Aes256Gcm>::from_slice(&*self.key);
        let cipher = Aes256Gcm::new(key);
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);

        let ciphertext = cipher
            .encrypt(&nonce, plaintext)
            .map_err(|_| CipherError::EncryptionFailed)?;

        let mut result = nonce.to_vec();
        result.extend_from_slice(&ciphertext);
        Ok(result)
    }

    /// Decrypt nonce+ciphertext pair produced by `encrypt`.
    pub fn decrypt(&self, data: &[u8]) -> Result<Vec<u8>, CipherError> {
        if data.len() < 12 {
            return Err(CipherError::InvalidLength);
        }
        let (nonce_bytes, ciphertext) = data.split_at(12);
        let nonce = Nonce::from_slice(nonce_bytes);
        let key = Key::<Aes256Gcm>::from_slice(&*self.key);
        let cipher = Aes256Gcm::new(key);

        cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| CipherError::DecryptionFailed)
    }

    /// Securely wipe the key from memory.
    pub fn wipe(&mut self) {
        self.key.zeroize();
    }
}

impl Drop for AesGcmCipher {
    fn drop(&mut self) {
        self.wipe();
    }
}
