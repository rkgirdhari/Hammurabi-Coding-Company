#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

pub mod encryption;
pub mod honey;
pub mod keys;
pub mod security_wipe;
pub mod storage;
pub mod tee;
pub mod vault;
pub mod zero_trace;

pub use encryption::aes_gcm::AesGcmCipher;
pub use honey::HoneyPot;
pub use storage::sqlite::EncryptedSqlite;
pub use vault::{DecryptionError, KryptVault, SealError};
pub use zero_trace::protocol::{BurnProtocol, BurnResult, BurnStorageResult, ZeroTraceSession};

// BSM-C v7.0.0 Panic-Wire — dual-trigger scuttle protocol
pub use security_wipe::{
    check_safety, execute_wipe, initialize_security_file, is_panic_active, trigger_wipe,
    verify_security_file, SafetyStatus, WipeError,
};

// BSM-C v7.0.0 sovereign key primitives
pub use keys::{
    SealError as KeySealError, SealedBlob, SigningKeyError, SoftwareKeySealer,
    SoftwareSigningKey, SovereignIdentity, SovereignSealVault, SovereignSealedBlob,
    // Standalone ML-DSA-65 verify — for stored-pubkey artifact audit (genesis)
    verify_ml_dsa_standalone,
    // Hardware-workaround bridges (software-backed until Phase III/VI hardware is wired)
    SoftwareTpmBridge, TpmError, TpmSealedBlob,
    SoftwareYubiKeyBridge, YubiKeyError,
};
// Software TEE attestation (ML-DSA-65 + SHA-3-256 report signing)
pub use tee::{AttestationCertificate, AttestationReport, SoftwareTeeAttestation, TeeError};

/// Krypt.DB — AUTARCH encrypted storage layer
///
/// All data is encrypted at rest with AES-256-GCM.
/// Sessions are RAM-only and leave no persistent artifacts.
/// Zero-Trace Protocol ensures no data survives session end.
pub struct KryptDb {
    pub cipher: AesGcmCipher,
    pub storage: EncryptedSqlite,
    pub session: ZeroTraceSession,
}

impl KryptDb {
    /// Initialize Krypt.DB with a master key derived from Argon2id.
    pub async fn init(password: &[u8], db_path: Option<&str>) -> anyhow::Result<Self> {
        let cipher = AesGcmCipher::derive_from_password(password)?;
        let storage = EncryptedSqlite::new(db_path, &cipher).await?;
        let session = ZeroTraceSession::new();

        Ok(Self {
            cipher,
            storage,
            session,
        })
    }

    /// Encrypt and store a value under a key.
    pub async fn set(&mut self, key: &str, value: &[u8]) -> anyhow::Result<()> {
        let encrypted = self.cipher.encrypt(value)?;
        self.storage.put(key, &encrypted).await
    }

    /// Retrieve and decrypt a value.
    pub async fn get(&self, key: &str) -> anyhow::Result<Option<Vec<u8>>> {
        match self.storage.get(key).await? {
            Some(encrypted) => Ok(Some(self.cipher.decrypt(&encrypted)?)),
            None => Ok(None),
        }
    }

    /// Delete a key (secure wipe).
    pub async fn delete(&mut self, key: &str) -> anyhow::Result<()> {
        self.storage.delete(key).await
    }

    /// List all stored keys.
    pub async fn list_keys(&self) -> anyhow::Result<Vec<String>> {
        self.storage.list_keys().await
    }

    /// Terminate session — wipe all RAM-resident secrets.
    pub fn terminate(mut self) {
        self.session.wipe();
        self.cipher.wipe();
    }
}
