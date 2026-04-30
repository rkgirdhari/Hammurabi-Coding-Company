// AUTARCH HammurabiSCOS — Sovereign Session Token
// BSM-C Marker: scos.session.token
//
// X.2: SovereignIdentity must be generated at boot before any session token
//      is issued. SovereignToken is bound to a SovereignIdentity.
// X.3: Every IPC token is UUID-based and SHA-3-256 hashed before transit.
//
// Design:
//   SovereignToken = { purpose, session_id, process_id, sha3(payload),
//                      ml_dsa_signature(sha3(session_id || process_id || purpose || payload_sha3)) }
//
// Article II: No cloud. Token is generated and verified entirely in-memory.

use krypt_db::SovereignIdentity;
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use std::fmt;
use thiserror::Error;
use uuid::Uuid;

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum SessionError {
    #[error("X.2 VIOLATION: no SovereignIdentity — call scos.kernel.init() first (FM-2)")]
    NoIdentity,

    #[error("X.3 VIOLATION: token signature is invalid or empty")]
    InvalidTokenSignature,

    #[error("Session not found: {0}")]
    SessionNotFound(String),

    #[error("Identity generation failed: {0}")]
    IdentityError(String),

    #[error("Session expired (X.2): {0}")]
    SessionExpired(String),
}

// ── TokenPurpose ──────────────────────────────────────────────────────────────

/// The authorized purpose of a `SovereignToken`.
/// Tokens are single-purpose — an IPC token cannot be used for memory access.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TokenPurpose {
    /// Used by `IpcBus::send()` — authorizes cross-process message delivery.
    Ipc,
    /// Used by KryptDb read/write — authorizes encrypted memory access.
    MemoryAccess,
    /// Used by the scheduler — authorizes process spawn.
    ProcessSpawn,
    /// Used by the heartbeat monitor — authorizes pulse registration.
    HeartbeatPulse,
}

impl fmt::Display for TokenPurpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ipc           => write!(f, "ipc"),
            Self::MemoryAccess  => write!(f, "memory_access"),
            Self::ProcessSpawn  => write!(f, "process_spawn"),
            Self::HeartbeatPulse => write!(f, "heartbeat_pulse"),
        }
    }
}

// ── SovereignToken ────────────────────────────────────────────────────────────

/// A cryptographically-bound sovereign token authorizing a single purpose.
///
/// ## Guarantees (Article X.3)
/// - `token_id` is a UUID v4 — no collision risk.
/// - `payload_sha3` is SHA-3-256 of the payload bytes being authorized.
/// - `signature` is ML-DSA-65 over `SHA-3-256(session_id || process_id || purpose || payload_sha3)`.
/// - An empty `signature` is rejected by every consumer (IpcBus, scheduler, etc.)
///
/// Tokens cannot be forged without the private key held by SovereignIdentity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SovereignToken {
    /// Unique token ID — UUID v4 (X.3).
    pub token_id: String,
    /// Authorized purpose — checked by every consumer.
    pub purpose: TokenPurpose,
    /// Session that issued this token (X.2).
    pub session_id: String,
    /// Process to which this token is bound.
    pub process_id: String,
    /// SHA-3-256 of the payload this token authorizes.
    pub payload_sha3: String,
    /// ML-DSA-65 signature of `SHA-3-256(session_id || process_id || purpose || payload_sha3)`.
    pub signature: Vec<u8>,
}

impl SovereignToken {
    /// Issue a new `SovereignToken`.
    ///
    /// Signs with `identity` using ML-DSA-65. Fails if the signature is empty
    /// (X.8 — runtime probe verified at boot).
    pub fn issue(
        purpose:     TokenPurpose,
        session_id:  &str,
        process_id:  &str,
        payload:     &[u8],
        identity:    &SovereignIdentity,
    ) -> Result<Self, SessionError> {
        let token_id     = Uuid::new_v4().to_string();
        let payload_sha3 = hex::encode(Sha3_256::digest(payload));

        // Build the signing message: SHA-3-256(session_id || process_id || purpose || payload_sha3)
        let sign_msg = compute_sign_message(session_id, process_id, &purpose.to_string(), &payload_sha3);

        // Sign with ML-DSA-65 (X.8)
        let signature = identity
            .sign(&sign_msg)
            .map_err(|e| SessionError::IdentityError(format!("{e}")))?;

        if signature.is_empty() {
            return Err(SessionError::InvalidTokenSignature);
        }

        Ok(Self {
            token_id,
            purpose,
            session_id: session_id.to_string(),
            process_id: process_id.to_string(),
            payload_sha3,
            signature,
        })
    }

    /// Verify this token's ML-DSA-65 signature with the given identity.
    ///
    /// Returns `true` only if the signature is non-empty AND structurally valid.
    pub fn verify(&self, identity: &SovereignIdentity) -> bool {
        if self.signature.is_empty() {
            return false;
        }
        let sign_msg = compute_sign_message(
            &self.session_id,
            &self.process_id,
            &self.purpose.to_string(),
            &self.payload_sha3,
        );
        identity.verify(&sign_msg, &self.signature).is_ok()
    }

    /// Returns `true` if this token has an ML-DSA signature (structural check, X.3).
    pub fn is_signed(&self) -> bool {
        !self.signature.is_empty()
    }
}

// ── KernelSession ─────────────────────────────────────────────────────────────

/// A bounded session wrapping a `SovereignIdentity` for a sovereign process.
///
/// Represents the lifecycle of a sovereign process's authenticated session:
/// - Created by the scheduler on process spawn
/// - Sealed by the process when it exits (identity zeroizes on drop, Article II)
/// - Expired if the heartbeat monitor detects a missed pulse (X.9)
pub struct KernelSession {
    /// Unique session ID (bound in every issued token).
    pub session_id:  String,
    /// UUID of the process that owns this session.
    pub process_id:  String,
    /// ML-DSA-65 signing identity for this session (RAM-only, Article II).
    identity:        SovereignIdentity,
    /// RFC-3339 UTC timestamp when this session was opened.
    pub opened_at:   String,
    /// RFC-3339 UTC timestamp when this session expires (None = indefinite).
    pub expires_at:  Option<String>,
    /// Whether this session has been explicitly sealed.
    pub sealed:      bool,
}

impl KernelSession {
    /// Open a new KernelSession for a process.
    ///
    /// Generates a fresh `SovereignIdentity` (ML-DSA-65) for this session.
    pub fn open(
        process_id:  impl Into<String>,
        _passphrase: &str,
        expires_at:  Option<String>,
    ) -> Result<Self, SessionError> {
        let session_id = Uuid::new_v4().to_string();
        let process_id = process_id.into();
        let opened_at  = chrono::Utc::now().to_rfc3339();

        let identity = SovereignIdentity::generate()
            .map_err(|e| SessionError::IdentityError(format!("{e}")))?;

        Ok(Self {
            session_id,
            process_id,
            identity,
            opened_at,
            expires_at,
            sealed: false,
        })
    }

    /// Issue a token for this session authorizing `purpose` on `payload`.
    pub fn issue_token(
        &self,
        purpose:  TokenPurpose,
        payload:  &[u8],
    ) -> Result<SovereignToken, SessionError> {
        if self.sealed {
            return Err(SessionError::SessionExpired(self.session_id.clone()));
        }
        SovereignToken::issue(
            purpose,
            &self.session_id,
            &self.process_id,
            payload,
            &self.identity,
        )
    }

    /// Return a reference to this session's signing identity.
    pub fn identity(&self) -> &SovereignIdentity {
        &self.identity
    }

    /// Seal this session — Article II (identity zeroizes on drop).
    pub fn seal(&mut self) {
        self.sealed = true;
        // SovereignIdentity zeroizes ed25519_secret on drop (krypt-db Drop impl).
    }
}

impl std::fmt::Debug for KernelSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KernelSession")
            .field("session_id", &self.session_id)
            .field("process_id", &self.process_id)
            .field("opened_at",  &self.opened_at)
            .field("expires_at", &self.expires_at)
            .field("sealed",     &self.sealed)
            .field("identity",   &"<SovereignIdentity: RAM-only, Article II>")
            .finish()
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Build the canonical signing message for a token.
///
/// SHA-3-256(session_id || ":" || process_id || ":" || purpose || ":" || payload_sha3)
pub fn compute_sign_message(
    session_id:  &str,
    process_id:  &str,
    purpose:     &str,
    payload_sha3: &str,
) -> Vec<u8> {
    let mut hasher = Sha3_256::new();
    hasher.update(session_id.as_bytes());
    hasher.update(b":");
    hasher.update(process_id.as_bytes());
    hasher.update(b":");
    hasher.update(purpose.as_bytes());
    hasher.update(b":");
    hasher.update(payload_sha3.as_bytes());
    hasher.finalize().to_vec()
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_identity() -> SovereignIdentity {
        SovereignIdentity::generate()
            .expect("SovereignIdentity::generate must succeed")
    }

    #[test]
    fn token_issue_and_verify_roundtrip() {
        let identity = fresh_identity();
        let payload  = b"test payload for IPC";

        let token = SovereignToken::issue(
            TokenPurpose::Ipc,
            "session-abc",
            "process-xyz",
            payload,
            &identity,
        ).expect("token issue must succeed");

        assert!(!token.signature.is_empty(), "signature must not be empty (X.8)");
        assert!(token.is_signed());
        assert!(token.verify(&identity), "token must verify with same identity");
    }

    #[test]
    fn token_wrong_identity_fails_verify() {
        let signer   = fresh_identity();
        let verifier = fresh_identity(); // different key pair
        let payload  = b"payload";

        let token = SovereignToken::issue(
            TokenPurpose::Ipc,
            "sid",
            "pid",
            payload,
            &signer,
        ).unwrap();

        // A different identity's key should not verify this token
        assert!(!token.verify(&verifier), "token must not verify with different identity");
    }

    #[test]
    fn token_purpose_binding() {
        let identity = fresh_identity();
        let token = SovereignToken::issue(
            TokenPurpose::MemoryAccess,
            "sid",
            "pid",
            b"payload",
            &identity,
        ).unwrap();
        assert_eq!(token.purpose, TokenPurpose::MemoryAccess);
    }

    #[test]
    fn sign_message_is_deterministic() {
        let m1 = compute_sign_message("sid", "pid", "ipc", "sha3abc");
        let m2 = compute_sign_message("sid", "pid", "ipc", "sha3abc");
        assert_eq!(m1, m2);
        assert_eq!(m1.len(), 32);
    }

    #[test]
    fn sign_message_differs_on_purpose_change() {
        let m1 = compute_sign_message("sid", "pid", "ipc", "sha3");
        let m2 = compute_sign_message("sid", "pid", "memory_access", "sha3");
        assert_ne!(m1, m2);
    }

    #[test]
    fn kernel_session_open_and_seal() {
        let mut sess = KernelSession::open("proc-001", "passphrase", None)
            .expect("session open must succeed");
        assert!(!sess.sealed);

        let token = sess.issue_token(TokenPurpose::HeartbeatPulse, b"pulse")
            .expect("token issue must succeed before seal");

        assert!(token.is_signed());

        sess.seal();
        assert!(sess.sealed);

        let result = sess.issue_token(TokenPurpose::Ipc, b"after seal");
        assert!(
            matches!(result, Err(SessionError::SessionExpired(_))),
            "sealed session must not issue tokens"
        );
    }
}
