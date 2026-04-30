// AUTARCH Sovereign — Vault Integration Tests
// BSM-C v7.0.0 · Phase I of E2E Verification Suite
//
// Verifies sdbp::payload AES-256-GCM Atomic Escrow guarantees from the
// integration boundary — i.e., from the perspective of any crate that
// depends on sdbp. Complements the unit tests embedded in payload.rs.
//
// Constitutional basis: Article VI — Sovereign Data Rights
// Zero-Trace invariants verified: keys never leave RAM, debug is redacted,
// AEAD authentication tag rejects any tampering.

use sdbp::payload::{lock, unlock, PayloadError, PayloadEscrow};
use uuid::Uuid;

// ── TEST 1.1 — Key + nonce uniqueness across calls ────────────────────────────

/// Every lock() call must generate a statistically unique AES-256 key and
/// 96-bit nonce via OS CSPRNG.  A collision would be a catastrophic regression.
#[test]
fn unique_key_and_nonce_per_lock_call() {
    let (enc1, key1) = lock(b"data block alpha").expect("lock 1 failed");
    let (enc2, key2) = lock(b"data block alpha").expect("lock 2 failed");

    // Same plaintext — different keys (256-bit OsRng, collision impossible).
    assert_ne!(
        key1.as_bytes(),
        key2.as_bytes(),
        "CRITICAL: Duplicate AES-256 keys — OsRng regression"
    );
    // Different nonces per call.
    assert_ne!(
        enc1.nonce,
        enc2.nonce,
        "CRITICAL: Nonce reuse detected — semantic security violated"
    );
    // Different keys ⇒ different ciphertexts even for identical plaintext.
    assert_ne!(
        enc1.ciphertext,
        enc2.ciphertext,
        "CRITICAL: Identical ciphertexts from different keys"
    );
}

// ── TEST 1.2 — EscrowKey Debug is redacted ────────────────────────────────────

/// Key material must never leak through tracing, logging, or panic messages.
/// EscrowKey::fmt() must emit "REDACTED" — not raw bytes.
#[test]
fn escrow_key_debug_never_leaks_raw_bytes() {
    let (_enc, key) = lock(b"sovereign classified payload").unwrap();
    // Capture the raw bytes before the key is moved into the format macro.
    let key_bytes = *key.as_bytes();

    let debug_str = format!("{key:?}");

    assert!(
        debug_str.contains("REDACTED"),
        "Debug output must contain REDACTED sentinel — got: {debug_str}"
    );
    // No individual key byte should appear as a hex pair in the debug output.
    for byte in key_bytes {
        assert!(
            !debug_str.contains(&format!("{byte:02x}")),
            "Raw key byte {:02x} leaked in Debug output — Zero-Trace violation",
            byte
        );
    }
}

// ── TEST 1.3 — Ciphertext length includes 16-byte GCM authentication tag ──────

/// AES-256-GCM appends a 128-bit (16-byte) authentication tag to the ciphertext.
/// Verifying the length proves the cipher is operating in AEAD mode.
#[test]
fn ciphertext_length_includes_auth_tag() {
    let plaintext = b"AUTARCH Sovereign -- behavioral data stream 7A";
    let (enc, _key) = lock(plaintext).unwrap();

    assert_eq!(
        enc.ciphertext_len(),
        plaintext.len() + 16,
        "AES-GCM ciphertext must be plaintext_len + 16 (128-bit AEAD tag)"
    );
    assert_eq!(
        enc.plaintext_len(),
        Some(plaintext.len()),
        "plaintext_len() must return original plaintext length"
    );
    assert_eq!(enc.nonce.len(), 12, "Nonce must be 96-bit (12 bytes)");
}

// ── TEST 1.4 — Full Three-Stage Covenant via PayloadEscrow ───────────────────

/// Simulates the complete Sovereign Data Rights lifecycle:
///   THE LOCK   → lock() encrypts the plaintext
///   THE HOLD   → PayloadEscrow::deposit() holds the key in RAM
///   THE RELEASE → PayloadEscrow::release() delivers the key after settlement
///   THE DECRYPT → unlock() recovers the plaintext
#[test]
fn escrow_covenant_full_roundtrip() {
    let asset_id = Uuid::new_v4();
    let plaintext = b"classified behavioral data stream -- asset 7A";

    // Stage 1 — THE LOCK
    let (enc, key) = lock(plaintext).unwrap();

    // Stage 2 — THE HOLD
    let mut escrow = PayloadEscrow::new();
    escrow.deposit(asset_id, key);
    assert!(escrow.has_key(asset_id), "Key must be held in escrow after deposit");
    assert_eq!(escrow.pending_count(), 1);

    // Stage 3 — THE RELEASE (settlement granted)
    let released = escrow.release(asset_id).expect("release must return the deposited key");
    assert!(!escrow.has_key(asset_id), "Key must be consumed from escrow after release");
    assert_eq!(escrow.pending_count(), 0);

    // Stage 4 — Buyer decrypts with the released key
    let recovered = unlock(&enc, &released).expect("unlock after escrow release must succeed");
    assert_eq!(&recovered[..], plaintext, "Plaintext integrity violated in Three-Stage Covenant");
}

// ── TEST 1.5 — Wrong key returns DecryptionFailed ─────────────────────────────

/// unlock() must return Err(DecryptionFailed) on a key mismatch — not a panic
/// or a garbage plaintext.  The GCM authentication tag enforces this.
#[test]
fn wrong_key_returns_decryption_failed() {
    let (enc, _correct_key) = lock(b"real sovereign payload").unwrap();
    let (_other_enc, wrong_key) = lock(b"different payload").unwrap();

    let result = unlock(&enc, &wrong_key);
    assert!(
        matches!(result, Err(PayloadError::DecryptionFailed)),
        "Wrong key must return PayloadError::DecryptionFailed, got {result:?}"
    );
}

// ── TEST 1.6 — AEAD authentication tag rejects tampered ciphertext ────────────

/// AES-GCM embeds a 128-bit authentication tag in the ciphertext.
/// A single flipped bit must cause DecryptionFailed — proving that data
/// integrity is cryptographically enforced, not just length-checked.
#[test]
fn tampered_ciphertext_rejected_by_aead() {
    let (mut enc, key) = lock(b"original sovereign payload").unwrap();
    // Flip the first byte of the ciphertext — AEAD must catch this.
    enc.ciphertext[0] ^= 0xFF;

    let result = unlock(&enc, &key);
    assert!(
        matches!(result, Err(PayloadError::DecryptionFailed)),
        "Tampered ciphertext accepted — AEAD authentication failure: {result:?}"
    );
}

/// Tampering the LAST byte (inside the GCM tag itself) must also fail.
#[test]
fn tampered_auth_tag_rejected_by_aead() {
    let (mut enc, key) = lock(b"original sovereign payload").unwrap();
    // The last 16 bytes are the GCM tag — corrupt the final byte.
    let last = enc.ciphertext.len() - 1;
    enc.ciphertext[last] ^= 0x01;

    let result = unlock(&enc, &key);
    assert!(
        matches!(result, Err(PayloadError::DecryptionFailed)),
        "Tampered auth tag accepted — AEAD regression: {result:?}"
    );
}

// ── TEST 1.7 — Escrow release is single-use (no replay) ──────────────────────

/// Each asset key is consumed exactly once.  A second release() call for the
/// same asset_id must return None — preventing key replay attacks.
#[test]
fn escrow_release_is_single_use() {
    let asset_id = Uuid::new_v4();
    let (_enc, key) = lock(b"one-time sovereign payload").unwrap();

    let mut escrow = PayloadEscrow::new();
    escrow.deposit(asset_id, key);

    let first = escrow.release(asset_id);
    let second = escrow.release(asset_id);

    assert!(first.is_some(), "First release must return the deposited key");
    assert!(second.is_none(), "Second release must return None — key replay prevented");
}

// ── TEST 1.8 — Multiple assets held independently in escrow ───────────────────

/// Releasing one asset must not affect other pending keys.
/// Each asset is isolated — cross-asset key contamination is impossible.
#[test]
fn multiple_assets_held_and_released_independently() {
    let id_a = Uuid::new_v4();
    let id_b = Uuid::new_v4();
    let id_c = Uuid::new_v4();

    let (enc_a, key_a) = lock(b"asset A payload").unwrap();
    let (enc_b, key_b) = lock(b"asset B payload").unwrap();
    let (_enc_c, key_c) = lock(b"asset C payload").unwrap();

    let mut escrow = PayloadEscrow::new();
    escrow.deposit(id_a, key_a);
    escrow.deposit(id_b, key_b);
    escrow.deposit(id_c, key_c);
    assert_eq!(escrow.pending_count(), 3);

    // Release B only — A and C must remain in escrow.
    let released_b = escrow.release(id_b).unwrap();
    assert_eq!(escrow.pending_count(), 2);
    assert!(escrow.has_key(id_a), "Asset A must remain in escrow");
    assert!(!escrow.has_key(id_b), "Asset B must be released");
    assert!(escrow.has_key(id_c), "Asset C must remain in escrow");

    // Released key B must correctly decrypt payload B.
    let recovered_b = unlock(&enc_b, &released_b).unwrap();
    assert_eq!(&recovered_b[..], b"asset B payload");

    // Asset A's key still decrypts asset A's payload.
    let released_a = escrow.release(id_a).unwrap();
    let recovered_a = unlock(&enc_a, &released_a).unwrap();
    assert_eq!(&recovered_a[..], b"asset A payload");
}
