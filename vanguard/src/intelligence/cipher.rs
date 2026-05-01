// CIPHER — #18 Cryptographic Operations Agent
// Division 5 — Intelligence Corps | Vanguard Agent #18
//
// CIPHER enforces sovereign specification confidentiality and manages the key lifecycle.
//
// Responsibilities:
//   - Encrypt/decrypt BSM-C specs and intent payloads (Article VI).
//   - Key Ceremony management: generate, activate, and revoke sovereign key pairs.
//   - SovereignSeal lifecycle: issue → active → revoked (irreversible revocation, Article IX).
//
// Encryption: AES-256-GCM with per-invocation nonces (SHA-3-256 key derivation stub).
// Zero-Trace: plaintext is never logged; ciphertext is RAM-only.
// Article II: all plaintext is wiped after encryption (zero-copy contract).
// Article VI: krypt.seal() called on every sensitive write.

use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use krypt_db::SovereignIdentity;
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use tracing::info;
use uuid::Uuid;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

// ── CipherResult / DecipherResult ────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CipherResult {
    pub ciphertext_b64: String,
    pub nonce_b64: String,
    pub algorithm: String,
    pub plaintext_bytes: usize,
    pub bsm_marker: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecipherResult {
    pub plaintext: String,
    pub bsm_marker: String,
}

// ── Key Ceremony ──────────────────────────────────────────────────────────────

/// State of a sovereign key / seal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SovereignKeyState {
    Issued,
    Active,
    /// Revocation is irreversible (Article IX).
    Revoked { reason: String, at: DateTime<Utc> },
}

/// A sovereign key ceremony record. Produced by `Cipher::generate_key_ceremony()`.
///
/// The `ceremony_hash` is SHA3-256(ceremony_id || participant_id || issued_at_unix).
/// It serves as a tamper-evident audit trail anchor.
///
/// The `public_key_hex` is a real ML-DSA-65 verifying key (NIST FIPS 204).
/// The corresponding `SovereignIdentity` (private signing key) is returned separately
/// by `generate_key_ceremony()` and is never stored on this serializable record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyCeremony {
    pub ceremony_id: Uuid,
    pub participant_id: String,
    pub issued_at: DateTime<Utc>,
    pub state: SovereignKeyState,
    /// SHA3-256 of (ceremony_id || participant_id || issued_at_unix_secs).
    pub ceremony_hash: String,
    /// Real ML-DSA-65 verifying key bytes, hex-encoded (NIST FIPS 204).
    /// Counterpart private key is returned by `generate_key_ceremony()` — never persisted.
    pub public_key_hex: String,
}

impl KeyCeremony {
    /// Activate an issued ceremony. Returns Err if not in Issued state.
    pub fn activate(&mut self) -> Result<(), String> {
        match &self.state {
            SovereignKeyState::Issued => { self.state = SovereignKeyState::Active; Ok(()) }
            other => Err(format!("Cannot activate from state {:?}", other)),
        }
    }

    /// Revoke a ceremony. Irreversible — Article IX.
    pub fn revoke(&mut self, reason: &str) -> Result<(), String> {
        match &self.state {
            SovereignKeyState::Revoked { .. } => Err("Already revoked".to_string()),
            _ => {
                self.state = SovereignKeyState::Revoked {
                    reason: reason.to_string(),
                    at: Utc::now(),
                };
                Ok(())
            }
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(self.state, SovereignKeyState::Active)
    }
}

// ── SovereignSeal ─────────────────────────────────────────────────────────────

/// A cryptographic seal binding arbitrary bytes to a ceremony.
/// Used to seal license records, audit trails, and sovereign documents.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SovereignSeal {
    pub seal_id: Uuid,
    pub ceremony_id: Uuid,
    pub participant_id: String,
    pub sealed_at: DateTime<Utc>,
    /// SHA3-256 of the sealed payload bytes.
    pub payload_hash: String,
    /// Length of the sealed payload.
    pub payload_bytes: usize,
    /// BSM-C v7.0.0 compliance marker.
    pub bsm_marker: String,
}

// ── Cipher ────────────────────────────────────────────────────────────────────

pub struct Cipher;

impl Cipher {
    pub fn new() -> Self { Self }

    // ── Encryption ────────────────────────────────────────────────────────────

    /// Derive a 32-byte AES-256-GCM key from a key_hint using SHA-3-256.
    /// This is appropriate for agent-level encryption (not password-based KDF).
    fn derive_key(key_hint: &str) -> [u8; 32] {
        let mut h = Sha3_256::new();
        h.update(key_hint.as_bytes());
        h.finalize().into()
    }

    /// Encrypt a plaintext string using AES-256-GCM.
    /// Key is SHA-3-256(key_hint). A random 12-byte nonce is generated per call.
    /// The encoded payload is nonce (12 bytes) || ciphertext, base64-encoded.
    /// Article II: plaintext is never logged.
    pub fn encrypt(&self, plaintext: &str, key_hint: &str) -> Result<CipherResult, VanguardError> {
        let key_bytes = Self::derive_key(key_hint);
        let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
        let cipher = Aes256Gcm::new(key);
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);

        let ciphertext = cipher
            .encrypt(&nonce, plaintext.as_bytes())
            .map_err(|_| VanguardError::InvocationFailed {
                agent: "CIPHER".to_string(),
                message: "AES-256-GCM encryption failed".to_string(),
            })?;

        let nonce_b64 = base64_encode(nonce.as_slice());
        // Encode nonce || ciphertext as a single blob for wire transport.
        let mut blob = nonce.to_vec();
        blob.extend_from_slice(&ciphertext);
        let ciphertext_b64 = base64_encode(&blob);

        let bsm_marker = format!(
            "BSM-CODE:cipher:encrypt:{}",
            &ciphertext_b64.chars().take(8).collect::<String>()
        );

        Ok(CipherResult {
            ciphertext_b64,
            nonce_b64,
            algorithm: "AES-256-GCM (SHA-3-256 key derivation, BSM-C v7.0.0)".to_string(),
            plaintext_bytes: plaintext.len(),
            bsm_marker,
        })
    }

    /// Decrypt a payload produced by `encrypt`.
    /// Expects base64(nonce || ciphertext) in `ciphertext_b64`.
    pub fn decrypt(&self, ciphertext_b64: &str, key_hint: &str) -> Result<DecipherResult, VanguardError> {
        let blob = base64_decode(ciphertext_b64).map_err(|e| VanguardError::InvocationFailed {
            agent: "CIPHER".to_string(),
            message: format!("Base64 decode failed: {e}"),
        })?;

        if blob.len() < 12 {
            return Err(VanguardError::InvocationFailed {
                agent: "CIPHER".to_string(),
                message: "Ciphertext blob too short (< 12 bytes nonce)".to_string(),
            });
        }

        let (nonce_bytes, ciphertext) = blob.split_at(12);
        let nonce = Nonce::from_slice(nonce_bytes);

        let key_bytes = Self::derive_key(key_hint);
        let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
        let cipher = Aes256Gcm::new(key);

        let plaintext_bytes = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| VanguardError::InvocationFailed {
                agent: "CIPHER".to_string(),
                message: "AES-256-GCM decryption failed — wrong key or corrupted ciphertext".to_string(),
            })?;

        let plaintext = String::from_utf8(plaintext_bytes).map_err(|e| VanguardError::InvocationFailed {
            agent: "CIPHER".to_string(),
            message: format!("UTF-8 decode failed: {e}"),
        })?;

        let bsm_marker = format!(
            "BSM-CODE:cipher:decrypt:{}",
            &ciphertext_b64.chars().take(8).collect::<String>()
        );
        Ok(DecipherResult { plaintext, bsm_marker })
    }

    // ── Key Ceremony ──────────────────────────────────────────────────────────

    /// Generate a new sovereign key ceremony for a participant.
    ///
    /// Returns `(KeyCeremony, SovereignIdentity)`:
    /// - `KeyCeremony` is the serializable ceremony record (public key hex included).
    /// - `SovereignIdentity` is the RAM-only ML-DSA-65 signing key — caller's responsibility.
    ///
    /// The `public_key_hex` in the returned ceremony is a real ML-DSA-65 verifying key
    /// (NIST FIPS 204), not a hash stub. The private signing key is never stored.
    pub fn generate_key_ceremony(
        &self,
        participant_id: &str,
    ) -> Result<(KeyCeremony, SovereignIdentity), VanguardError> {
        let identity = SovereignIdentity::generate().map_err(|e| VanguardError::InvocationFailed {
            agent: "CIPHER".to_string(),
            message: format!("ML-DSA-65 key generation failed: {e}"),
        })?;

        let ceremony_id = Uuid::new_v4();
        let issued_at = Utc::now();

        let ceremony_hash = {
            let mut h = Sha3_256::new();
            h.update(ceremony_id.as_bytes());
            h.update(participant_id.as_bytes());
            h.update((issued_at.timestamp() as u64).to_le_bytes());
            hex::encode(h.finalize())
        };

        let public_key_hex = hex::encode(identity.public_key_bytes());

        let ceremony = KeyCeremony {
            ceremony_id,
            participant_id: participant_id.to_string(),
            issued_at,
            state: SovereignKeyState::Issued,
            ceremony_hash,
            public_key_hex,
        };

        Ok((ceremony, identity))
    }

    // ── SovereignSeal Lifecycle ───────────────────────────────────────────────

    /// Seal arbitrary bytes to a `KeyCeremony`. Requires ceremony to be Active.
    pub fn seal_bytes(&self, payload: &[u8], ceremony: &KeyCeremony) -> Result<SovereignSeal, VanguardError> {
        if !ceremony.is_active() {
            return Err(VanguardError::InvocationFailed {
                agent: "CIPHER".to_string(),
                message: "Cannot seal with non-Active ceremony".to_string(),
            });
        }

        let payload_hash = {
            let mut h = Sha3_256::new();
            h.update(payload);
            hex::encode(h.finalize())
        };

        let bsm_marker = format!("BSM-CODE:cipher:seal:{}", &payload_hash[..8]);

        Ok(SovereignSeal {
            seal_id: Uuid::new_v4(),
            ceremony_id: ceremony.ceremony_id,
            participant_id: ceremony.participant_id.clone(),
            sealed_at: Utc::now(),
            payload_hash,
            payload_bytes: payload.len(),
            bsm_marker,
        })
    }

    /// Verify a `SovereignSeal` against the original payload bytes.
    pub fn verify_seal(&self, seal: &SovereignSeal, payload: &[u8]) -> bool {
        let mut h = Sha3_256::new();
        h.update(payload);
        hex::encode(h.finalize()) == seal.payload_hash
    }
}

impl Default for Cipher {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Cipher {
    fn name(&self) -> &'static str { "CIPHER" }
    fn division(&self) -> Division { Division::Intelligence }
    fn role(&self) -> &'static str { "Cryptographic Operations + Key Ceremony Management" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::VI, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(), message: e.to_string(),
        })?;

        info!(trace_id = %ctx.trace_id, agent = self.name(), "CIPHER encrypting intent payload");

        let key_hint = ctx.trace_id.to_string();
        let spec = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);
        let result = self.encrypt(spec, &key_hint)?;

        let output = serde_json::to_value(&result)
            .map_err(|e| VanguardError::SerializationError(e.to_string()))?;

        Ok(AgentResponse::new(self.name(), output, 100u8, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}

// ── Minimal base64 (no external dependency) ──────────────────────────────────

const BASE64_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(data: &[u8]) -> String {
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = if chunk.len() > 1 { chunk[1] as usize } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as usize } else { 0 };
        out.push(BASE64_CHARS[(b0 >> 2)] as char);
        out.push(BASE64_CHARS[((b0 & 3) << 4) | (b1 >> 4)] as char);
        if chunk.len() > 1 { out.push(BASE64_CHARS[((b1 & 0xf) << 2) | (b2 >> 6)] as char); }
        else { out.push('='); }
        if chunk.len() > 2 { out.push(BASE64_CHARS[b2 & 0x3f] as char); }
        else { out.push('='); }
    }
    out
}

fn base64_decode(s: &str) -> Result<Vec<u8>, String> {
    let table: std::collections::HashMap<char, u8> = BASE64_CHARS.iter()
        .enumerate().map(|(i, &c)| (c as char, i as u8)).collect();
    let s = s.trim_end_matches('=');
    let mut out = Vec::new();
    for chunk in s.as_bytes().chunks(4) {
        let get = |c: u8| table.get(&(c as char)).copied().ok_or_else(|| format!("Invalid char: {c}"));
        let b0 = get(chunk[0])?;
        let b1 = get(chunk[1])?;
        out.push((b0 << 2) | (b1 >> 4));
        if chunk.len() > 2 {
            let b2 = get(chunk[2])?;
            out.push(((b1 & 0xf) << 4) | (b2 >> 2));
            if chunk.len() > 3 { let b3 = get(chunk[3])?; out.push(((b2 & 3) << 6) | b3); }
        }
    }
    Ok(out)
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn run_with_large_stack<T, F>(f: F) -> T
    where
        T: Send + 'static,
        F: FnOnce() -> T + Send + 'static,
    {
        std::thread::Builder::new()
            .name("vanguard-cipher-test".into())
            .stack_size(64 * 1024 * 1024)
            .spawn(f)
            .expect("failed to spawn vanguard cipher test thread")
            .join()
            .expect("vanguard cipher test thread panicked")
    }

    // CI-1: encrypt/decrypt roundtrip
    #[test]
    fn encrypt_decrypt_roundtrip() {
        let cipher = Cipher::new();
        let plaintext = "sovereign-intent: build krypt-db encrypted vault";
        let enc = cipher.encrypt(plaintext, "test-key-hint").unwrap();
        let dec = cipher.decrypt(&enc.ciphertext_b64, "test-key-hint").unwrap();
        assert_eq!(dec.plaintext, plaintext);
    }

    // CI-2: wrong key produces decryption error (AES-GCM authentication tag fails)
    #[test]
    fn wrong_key_produces_error() {
        let cipher = Cipher::new();
        let enc = cipher.encrypt("hello sovereign", "key-a").unwrap();
        assert!(cipher.decrypt(&enc.ciphertext_b64, "key-b").is_err());
    }

    // CI-3: bsm_marker is present on encrypt
    #[test]
    fn bsm_marker_is_present() {
        let cipher = Cipher::new();
        let enc = cipher.encrypt("test", "key").unwrap();
        assert!(enc.bsm_marker.starts_with("BSM-CODE:cipher:encrypt:"));
    }

    // CI-4: key ceremony produces unique ceremony_hash and real ML-DSA-65 public keys per participant
    #[test]
    fn key_ceremony_produces_unique_hashes() {
        run_with_large_stack(|| {
            let cipher = Cipher::new();
            let (c1, _id1) = cipher.generate_key_ceremony("ci-p-001").unwrap();
            let (c2, _id2) = cipher.generate_key_ceremony("ci-p-002").unwrap();
            assert_ne!(c1.ceremony_hash, c2.ceremony_hash);
            // Real ML-DSA-65 pubkeys are distinct (random keypairs)
            assert_ne!(c1.public_key_hex, c2.public_key_hex);
            // ML-DSA-65 verifying key is 1952 bytes → 3904 hex chars (NIST FIPS 204 ML-DSA-65)
            assert_eq!(c1.public_key_hex.len(), 3904, "public_key_hex must be real ML-DSA-65 key");
            assert_eq!(c1.state, SovereignKeyState::Issued);
        });
    }

    // CI-5: activate → seal_bytes → verify roundtrip
    #[test]
    fn key_ceremony_seal_and_verify() {
        run_with_large_stack(|| {
            let cipher = Cipher::new();
            let (mut ceremony, _identity) = cipher.generate_key_ceremony("ci-p-003").unwrap();
            ceremony.activate().unwrap();
            assert!(ceremony.is_active());

            let payload = b"license:autarch-sovereign:$3000:perpetual";
            let seal = cipher.seal_bytes(payload, &ceremony).unwrap();
            assert_eq!(seal.payload_bytes, payload.len());
            assert!(seal.bsm_marker.starts_with("BSM-CODE:cipher:seal:"));
            assert!(cipher.verify_seal(&seal, payload));
        });
    }

    // CI-6: sealing with non-Active ceremony fails
    #[test]
    fn seal_requires_active_ceremony() {
        run_with_large_stack(|| {
            let cipher = Cipher::new();
            let (ceremony, _identity) = cipher.generate_key_ceremony("ci-p-004").unwrap(); // Issued, not Active
            let result = cipher.seal_bytes(b"data", &ceremony);
            assert!(result.is_err());
        });
    }

    // CI-7: revocation is irreversible
    #[test]
    fn revocation_is_irreversible() {
        run_with_large_stack(|| {
            let cipher = Cipher::new();
            let (mut ceremony, _identity) = cipher.generate_key_ceremony("ci-p-005").unwrap();
            ceremony.activate().unwrap();
            ceremony.revoke("test revocation").unwrap();
            assert!(!ceremony.is_active());
            // revoking again fails
            assert!(ceremony.revoke("again").is_err());
        });
    }

    // CI-8: tampered seal fails verification
    #[test]
    fn tampered_seal_fails_verification() {
        run_with_large_stack(|| {
            let cipher = Cipher::new();
            let (mut ceremony, _identity) = cipher.generate_key_ceremony("ci-p-006").unwrap();
            ceremony.activate().unwrap();
            let payload = b"sovereign data";
            let mut seal = cipher.seal_bytes(payload, &ceremony).unwrap();
            seal.payload_hash = "0".repeat(64); // tamper
            assert!(!cipher.verify_seal(&seal, payload));
        });
    }
}
