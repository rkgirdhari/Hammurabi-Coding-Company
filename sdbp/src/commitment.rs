// AUTARCH Sovereign — SDBP Cryptographic Commitments
// Zero-Trace: commitments are one-way; originals are never persisted to disk.
// BSM-C v7.0.0, GAP-16: SHA-3-256 (NIST FIPS 202) replaces BLAKE3 for all hashing.

use std::collections::HashMap;

use sha3::{Digest, Sha3_256};

use crate::error::SdbpError;

// ── Public helpers ─────────────────────────────────────────────────────────────

/// Compute SHA3-256(amount_le_bytes || nonce_utf8_bytes) and return the hex string.
///
/// This is the canonical commitment scheme used by ZKBA bids (BSM-C v7.0.0).
pub fn compute_bid_commitment(amount: u64, nonce: &str) -> Result<String, SdbpError> {
    if nonce.is_empty() {
        return Err(SdbpError::EmptyNonce);
    }
    let mut hasher = Sha3_256::new();
    hasher.update(&amount.to_le_bytes());
    hasher.update(nonce.as_bytes());
    Ok(hex_encode(&hasher.finalize()))
}

/// Compute SHA3-256 over arbitrary bytes and return the hex string.
/// GAP-16: All SDBP hashes are SHA-3-256 (NIST FIPS 202).
pub fn sha3_hex(data: &[u8]) -> String {
    let mut hasher = Sha3_256::new();
    hasher.update(data);
    hex_encode(&hasher.finalize())
}

/// Verify that `commitment == SHA3-256(amount_le || nonce_utf8)`.
///
/// Returns `true` on match, `false` otherwise — never panics.
pub fn verify_bid_commitment(commitment: &str, amount: u64, nonce: &str) -> bool {
    match compute_bid_commitment(amount, nonce) {
        Ok(computed) => constant_time_eq(commitment.as_bytes(), computed.as_bytes()),
        Err(_) => false,
    }
}

/// Validate that a commitment string is a well-formed 64-char lowercase hex string.
/// SHA-3-256 outputs 32 bytes = 64 hex chars; same format as prior BLAKE3 scheme.
pub fn validate_commitment_format(commitment: &str) -> Result<(), SdbpError> {
    if commitment.len() == 64 && commitment.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(SdbpError::InvalidCommitmentFormat)
    }
}

// ── Commitment registry ────────────────────────────────────────────────────────

/// In-memory registry that maps a commitment hex string to the participant that
/// submitted it.  Used to prevent double-submission of the same commitment.
///
/// Zero-Trace: this lives entirely in RAM; nothing is flushed to disk.
#[derive(Debug, Default)]
pub struct CommitmentRegistry {
    /// commitment_hex → submitter opaque tag (e.g. bid ID as hex)
    inner: HashMap<String, String>,
}

impl CommitmentRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a commitment.  Returns an error if the commitment is already present
    /// (replay / double-submit attack prevention).
    pub fn register(&mut self, commitment: &str, tag: &str) -> Result<(), SdbpError> {
        validate_commitment_format(commitment)?;
        if self.inner.contains_key(commitment) {
            // Truncate to 8 hex chars in the error — Zero-Trace: don't echo full hash.
            return Err(SdbpError::DuplicateCommitment(commitment[..8].to_string()));
        }
        self.inner.insert(commitment.to_string(), tag.to_string());
        Ok(())
    }

    /// Check whether a commitment exists in the registry.
    pub fn contains(&self, commitment: &str) -> bool {
        self.inner.contains_key(commitment)
    }

    /// Retrieve the tag associated with a commitment.
    pub fn get_tag(&self, commitment: &str) -> Option<&str> {
        self.inner.get(commitment).map(|s| s.as_str())
    }

    /// Remove a commitment once it has been fully consumed (post-reveal).
    pub fn remove(&mut self, commitment: &str) {
        self.inner.remove(commitment);
    }

    /// Number of registered commitments.
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

// ── Internal helpers ───────────────────────────────────────────────────────────

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Constant-time byte comparison to prevent timing side-channels.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

// ── Unit tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_commitment() {
        let amount = 1_000_000u64;
        let nonce = "sovereign-nonce-abc123";
        let commitment = compute_bid_commitment(amount, nonce).unwrap();
        assert_eq!(commitment.len(), 64);
        assert!(verify_bid_commitment(&commitment, amount, nonce));
        assert!(!verify_bid_commitment(&commitment, amount + 1, nonce));
        assert!(!verify_bid_commitment(&commitment, amount, "wrong-nonce"));
    }

    #[test]
    fn empty_nonce_rejected() {
        assert!(matches!(
            compute_bid_commitment(100, ""),
            Err(SdbpError::EmptyNonce)
        ));
    }

    #[test]
    fn invalid_commitment_format_rejected() {
        assert!(matches!(
            validate_commitment_format("tooshort"),
            Err(SdbpError::InvalidCommitmentFormat)
        ));
        // 64 chars but contains non-hex 'z'
        let bad = "z".repeat(64);
        assert!(matches!(
            validate_commitment_format(&bad),
            Err(SdbpError::InvalidCommitmentFormat)
        ));
    }

    #[test]
    fn registry_prevents_duplicate_commitment() {
        let mut reg = CommitmentRegistry::new();
        let c = compute_bid_commitment(500, "nonce1").unwrap();
        reg.register(&c, "bid-1").unwrap();
        // second registration of same commitment should fail
        assert!(reg.register(&c, "bid-2").is_err());
    }

    #[test]
    fn sha3_hex_is_deterministic() {
        let h1 = sha3_hex(b"autarch sovereign");
        let h2 = sha3_hex(b"autarch sovereign");
        assert_eq!(h1, h2);
        assert_ne!(h1, sha3_hex(b"different data"));
    }
}
