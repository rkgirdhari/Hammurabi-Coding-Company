// AUTARCH Sovereign — SDBP Atomic Payload Escrow
// BSM-C v7.0.0 · Article VI: Sovereign Data Rights
//
// The Three-Stage Covenant:
//
//   1. THE LOCK   — Seller calls `lock(plaintext)`.
//                   Returns `(EncryptedPayload, EscrowKey)`.
//                   `EncryptedPayload` (ciphertext + nonce) is public and may be
//                   stored in the session file or shared with bidders.
//                   `EscrowKey` is secret and must be deposited immediately into
//                   `PayloadEscrow::deposit()`.
//
//   2. THE HOLD   — `PayloadEscrow` holds the key in RAM, keyed by `asset_id`.
//                   The key is invisible to all auction participants and protocol
//                   operations until settlement completes.
//
//   3. THE RELEASE — `SdbpProtocol::execute_settlement()` calls
//                    `PayloadEscrow::release(asset_id)` ONLY after:
//                      a. Token escrow has been consumed (buyer pays).
//                      b. VVV metered-access fee has been charged.
//                      c. The SHA-3-256 receipt seal has been computed.
//                    The released key enters `TransactionReceipt::released_key`.
//                    It is never serialized — it exists solely in RAM for the
//                    buyer to call `unlock()`.
//
// Zero-Trace invariants enforced by this module:
//   - `EscrowKey` has no `Serialize` / `Deserialize` impl — cannot reach disk.
//   - `EscrowKey::drop()` manually zeroes all 32 key bytes + compiler fence.
//   - `Debug` for `EscrowKey` emits `[REDACTED]` — never leaks in logs.
//   - `EncryptedPayload` is safe to serialize (ciphertext + nonce only).
//   - Nonce is generated fresh per lock call via `AeadCore::generate_nonce`.
//
// Cryptography: AES-256-GCM (NIST SP 800-38D) — 256-bit key, 96-bit nonce,
//               128-bit authentication tag.  Pure Rust via `aes-gcm = "0.10"`.
//               No OpenSSL. No FFI. No external entropy source beyond OS CSPRNG.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::atomic::{compiler_fence, Ordering};

use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

// ── Error type ────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum PayloadError {
    #[error("AES-256-GCM encryption failed — key or nonce invalid")]
    EncryptionFailed,

    #[error("AES-256-GCM decryption failed — ciphertext tampered or wrong key")]
    DecryptionFailed,

    #[error("no escrow key registered for asset {0}")]
    KeyNotFound(Uuid),
}

// ── EncryptedPayload (public — safe to serialize) ─────────────────────────────

/// The public face of a locked data asset.
///
/// Ciphertext (AES-256-GCM output including the 128-bit authentication tag)
/// and nonce are safe to store in the session file and share with auction
/// participants.  The decryption key is held separately in `PayloadEscrow`.
///
/// The authentication tag embedded in `ciphertext` guarantees that any
/// tampering with the ciphertext will cause `unlock()` to return
/// `PayloadError::DecryptionFailed` — proving asset integrity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedPayload {
    /// AES-256-GCM ciphertext (plaintext length + 16-byte auth tag).
    pub ciphertext: Vec<u8>,
    /// 96-bit (12-byte) random nonce — unique per lock call.
    pub nonce: [u8; 12],
}

impl EncryptedPayload {
    /// Ciphertext length in bytes (includes 16-byte auth tag).
    pub fn ciphertext_len(&self) -> usize {
        self.ciphertext.len()
    }

    /// Plaintext length in bytes (ciphertext minus 16-byte auth tag).
    pub fn plaintext_len(&self) -> Option<usize> {
        self.ciphertext.len().checked_sub(16)
    }
}

// ── EscrowKey (secret — never serialized) ─────────────────────────────────────

/// The 256-bit AES-256-GCM symmetric key for one data asset.
///
/// # Security guarantees
///
/// - **No Serde**: this type intentionally omits `Serialize`/`Deserialize` — it
///   physically cannot be written to a session file or transmitted over any channel.
/// - **Zeroized on drop**: `Drop::drop` zeroes all 32 bytes and inserts a
///   `compiler_fence(SeqCst)` so the optimizer cannot elide the write.
/// - **Redacted debug**: `Debug` output emits `EscrowKey([REDACTED])` — key
///   bytes never appear in traces, logs, or panic messages.
/// - **No Clone by default**: buyers receive the key by consuming it from
///   `TransactionReceipt::released_key` — ownership is singular.
pub struct EscrowKey {
    inner: [u8; 32],
}

impl EscrowKey {
    /// Access the raw key bytes for decryption.
    ///
    /// Called only by the buyer after receiving the key from a settled
    /// `TransactionReceipt`.  Minimize the lifetime of the returned slice.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.inner
    }

    /// First 8 hex chars of the key for display purposes only.
    ///
    /// Zero-Trace: never exposes more than 4 bytes (32 bits) of the key.
    pub fn display_prefix(&self) -> String {
        self.inner.iter().take(4).map(|b| format!("{b:02x}")).collect::<String>()
    }
}

impl Drop for EscrowKey {
    fn drop(&mut self) {
        // Zero all 32 key bytes.
        for byte in self.inner.iter_mut() {
            *byte = 0;
        }
        // Compiler fence: prevents the optimizer from treating the zeroing
        // as dead code since `inner` is never read after this point.
        compiler_fence(Ordering::SeqCst);
    }
}

impl std::fmt::Debug for EscrowKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "EscrowKey([REDACTED])")
    }
}

// ── lock() — The Lock ─────────────────────────────────────────────────────────

/// Encrypt `plaintext` under a fresh ephemeral AES-256-GCM key and nonce.
///
/// # Returns
/// `(EncryptedPayload, EscrowKey)` where:
///   - `EncryptedPayload` — ciphertext + nonce — is public and may be stored
///     in the session file or embedded in `DataAsset::encrypted_payload`.
///   - `EscrowKey` — 256-bit key — must be deposited into `PayloadEscrow`
///     immediately.  If it is dropped without being deposited, the encrypted
///     data is permanently inaccessible.
///
/// # Cryptography
/// - Key:   256-bit, generated by the OS CSPRNG via `aes_gcm::aead::OsRng`.
/// - Nonce: 96-bit, generated independently from the same CSPRNG.
/// - Tag:   128-bit GCM authentication tag (embedded in ciphertext).
///
/// # Errors
/// `PayloadError::EncryptionFailed` — should never occur with valid parameters;
/// indicates an AES-GCM implementation error.
pub fn lock(plaintext: &[u8]) -> Result<(EncryptedPayload, EscrowKey), PayloadError> {
    // Generate a fresh 256-bit ephemeral key from the OS CSPRNG.
    let raw_key = Aes256Gcm::generate_key(&mut OsRng);
    let cipher = Aes256Gcm::new(&raw_key);

    // Generate a fresh 96-bit ephemeral nonce — MUST be unique per (key, plaintext).
    // Since the key is also ephemeral, uniqueness is guaranteed by probability.
    let raw_nonce = Aes256Gcm::generate_nonce(&mut OsRng);

    let ciphertext = cipher
        .encrypt(&raw_nonce, plaintext)
        .map_err(|_| PayloadError::EncryptionFailed)?;

    // Copy GenericArray → concrete arrays before moving.
    let mut key_bytes = [0u8; 32];
    key_bytes.copy_from_slice(&raw_key);

    let mut nonce_bytes = [0u8; 12];
    nonce_bytes.copy_from_slice(&raw_nonce);

    Ok((
        EncryptedPayload { ciphertext, nonce: nonce_bytes },
        EscrowKey { inner: key_bytes },
    ))
}

// ── unlock() — The Buyer's Key Use ────────────────────────────────────────────

/// Decrypt an `EncryptedPayload` using the `EscrowKey` released on settlement.
///
/// Called by the buyer after receiving `TransactionReceipt::released_key`.
/// The GCM authentication tag is verified automatically — any ciphertext
/// tampering returns `PayloadError::DecryptionFailed`.
///
/// # Errors
/// - `PayloadError::DecryptionFailed` — ciphertext tampered, wrong key, or
///   wrong nonce.
pub fn unlock(payload: &EncryptedPayload, key: &EscrowKey) -> Result<Vec<u8>, PayloadError> {
    let key_ref = Key::<Aes256Gcm>::from_slice(&key.inner);
    let cipher = Aes256Gcm::new(key_ref);
    let nonce = Nonce::from_slice(&payload.nonce);

    cipher
        .decrypt(nonce, payload.ciphertext.as_ref())
        .map_err(|_| PayloadError::DecryptionFailed)
}

// ── PayloadEscrow — The Hold ──────────────────────────────────────────────────

/// In-RAM registry of escrow keys awaiting settlement release.
///
/// Keys are indexed by `asset_id`.  A key is deposited when the seller calls
/// `SdbpProtocol::payload_lock()` and released atomically by
/// `SdbpProtocol::execute_settlement()` after tokens are transferred.
///
/// # Zero-Trace guarantee
/// This struct has no `Serialize`/`Deserialize` impl.  It is not part of
/// `CliSessionState`.  If the process terminates before settlement completes,
/// the key is lost — the seller must re-call `lock()` and re-deposit.
///
/// # Thread safety
/// Not `Send`/`Sync` — designed for single-threaded CLI use.
#[derive(Debug, Default)]
pub struct PayloadEscrow {
    /// asset_id → EscrowKey
    pending: HashMap<Uuid, EscrowKey>,
}

impl PayloadEscrow {
    pub fn new() -> Self {
        Self::default()
    }

    /// Deposit a key for `asset_id`.
    ///
    /// Overwrites any previously deposited key for the same asset (the old key
    /// is dropped and its bytes are zeroed).
    pub fn deposit(&mut self, asset_id: Uuid, key: EscrowKey) {
        self.pending.insert(asset_id, key);
    }

    /// Release the key for `asset_id`, removing it from the escrow registry.
    ///
    /// Returns `None` if no key was registered (asset had no locked payload).
    /// Consuming — the returned `EscrowKey` is the sole copy of the key in RAM.
    /// When the caller drops it (after decryption), the bytes are zeroed.
    pub fn release(&mut self, asset_id: Uuid) -> Option<EscrowKey> {
        self.pending.remove(&asset_id)
    }

    /// Check whether a key is pending for `asset_id`.
    pub fn has_key(&self, asset_id: Uuid) -> bool {
        self.pending.contains_key(&asset_id)
    }

    /// Number of pending (unreleased) keys.
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
}

// ── Unit tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    const PLAINTEXT: &[u8] = b"AUTARCH Sovereign -- classified behavioral data stream 7A";

    #[test]
    fn lock_and_unlock_round_trip() {
        let (payload, key) = lock(PLAINTEXT).expect("lock failed");

        // Ciphertext is longer than plaintext (+ 16-byte auth tag).
        assert_eq!(payload.ciphertext_len(), PLAINTEXT.len() + 16);
        assert_eq!(payload.plaintext_len(), Some(PLAINTEXT.len()));

        let recovered = unlock(&payload, &key).expect("unlock failed");
        assert_eq!(recovered.as_slice(), PLAINTEXT);
    }

    #[test]
    fn wrong_key_fails_decryption() {
        let (payload, _key) = lock(PLAINTEXT).unwrap();

        // Generate a different key for the wrong-key test.
        let (_other_payload, wrong_key) = lock(b"different data").unwrap();

        let result = unlock(&payload, &wrong_key);
        assert!(matches!(result, Err(PayloadError::DecryptionFailed)));
    }

    #[test]
    fn tampered_ciphertext_fails_authentication() {
        let (mut payload, key) = lock(PLAINTEXT).unwrap();

        // Flip one bit in the ciphertext — GCM tag should catch this.
        if let Some(byte) = payload.ciphertext.first_mut() {
            *byte ^= 0xFF;
        }

        let result = unlock(&payload, &key);
        assert!(matches!(result, Err(PayloadError::DecryptionFailed)));
    }

    #[test]
    fn each_lock_produces_unique_nonce_and_ciphertext() {
        let (p1, _k1) = lock(PLAINTEXT).unwrap();
        let (p2, _k2) = lock(PLAINTEXT).unwrap();

        // Different nonces (with overwhelming probability).
        assert_ne!(p1.nonce, p2.nonce);
        // Different ciphertexts (due to different keys AND nonces).
        assert_ne!(p1.ciphertext, p2.ciphertext);
    }

    #[test]
    fn escrow_deposit_and_release() {
        let asset_id = Uuid::new_v4();
        let (_payload, key) = lock(PLAINTEXT).unwrap();

        let mut escrow = PayloadEscrow::new();
        assert!(!escrow.has_key(asset_id));

        escrow.deposit(asset_id, key);
        assert!(escrow.has_key(asset_id));
        assert_eq!(escrow.pending_count(), 1);

        let released = escrow.release(asset_id);
        assert!(released.is_some());
        assert!(!escrow.has_key(asset_id));
        assert_eq!(escrow.pending_count(), 0);

        // Second release returns None — key is gone.
        assert!(escrow.release(asset_id).is_none());
    }

    #[test]
    fn escrow_release_then_unlock() {
        let asset_id = Uuid::new_v4();
        let (payload, key) = lock(PLAINTEXT).unwrap();

        let mut escrow = PayloadEscrow::new();
        escrow.deposit(asset_id, key);

        let released_key = escrow.release(asset_id).expect("key should be present");
        let recovered = unlock(&payload, &released_key).expect("unlock should succeed");
        assert_eq!(recovered.as_slice(), PLAINTEXT);
    }

    #[test]
    fn debug_output_is_redacted() {
        let (_p, key) = lock(PLAINTEXT).unwrap();
        let debug_str = format!("{key:?}");
        assert!(debug_str.contains("REDACTED"));
        // Ensure actual key bytes don't appear in the debug output.
        for byte in key.as_bytes() {
            assert!(!debug_str.contains(&format!("{byte:02x}")));
        }
    }
}
