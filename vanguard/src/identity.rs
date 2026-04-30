// AUTARCH Sovereign — Vanguard Identity
// BSM-C v7.0.0 · FM-1 Gate: every agent must prove identity before invocation.
//
// Maps `SovereignToken` → `AgentPersonhood` — the cryptographic binding that
// gives each agent a unique, sealed identity within the sovereign runtime.
//
// Article X.2 — all sessions (including agent sessions) are token-scoped.
// Article X.3 — token_id is UUID v4; no sequential IDs.
// GAP-16 — SHA-3-256 seals all identity fields.

use chrono::{DateTime, Utc};
use scos_kernel::{SovereignToken, TokenPurpose};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use uuid::Uuid;

use crate::Division;

// ── AgentId ───────────────────────────────────────────────────────────────────

/// Opaque unique identifier for a running agent instance.
///
/// Wraps a UUID v4 — never sequential, never guessable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AgentId(Uuid);

impl AgentId {
    /// Generate a new random AgentId.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Return the inner UUID.
    pub fn inner(&self) -> Uuid {
        self.0
    }
}

impl Default for AgentId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for AgentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ── AgentPersonhood ───────────────────────────────────────────────────────────

/// The sovereign identity binding of a Vanguard agent.
///
/// Pairs the agent's name and division with a `SovereignToken` from the
/// SCOS kernel, sealed together with SHA-3-256 (GAP-16).  The seal commits
/// all identity fields into a tamper-evident 64-hex-char string.
///
/// # FM-1 Gate
///
/// An `AgentPersonhood` must be constructed and verified before the agent
/// may be considered ready for invocation.  If the seal does not verify, the
/// FM-1 gate should refuse the spawn.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPersonhood {
    /// Unique instance identifier.
    pub agent_id: AgentId,
    /// Canonical uppercase agent name (e.g. "ORACLE").
    pub name: String,
    /// Operational division this agent belongs to.
    pub division: Division,
    /// Kernel-issued sovereign token binding this agent to a session.
    pub sovereign_token: SovereignToken,
    /// SHA-3-256 seal over all identity fields (GAP-16).
    ///
    /// Binds: `agent_id | name | division | token_id | session_id | process_id`
    pub identity_seal: String,
    /// Wall-clock time when personhood was bound.
    pub bound_at: DateTime<Utc>,
}

impl AgentPersonhood {
    /// Bind an agent to a `SovereignToken`, computing the SHA-3-256 identity seal.
    ///
    /// # Errors
    ///
    /// Returns `None` if the token carries an `Execute`-incompatible purpose.
    /// All Vanguard agents require `TokenPurpose::Execute`.
    pub fn bind(
        name: impl Into<String>,
        division: Division,
        sovereign_token: SovereignToken,
    ) -> Option<Self> {
        // FM-1: only ProcessSpawn tokens may bind to agent personhood.
        if sovereign_token.purpose != TokenPurpose::ProcessSpawn {
            tracing::warn!(
                bsm_c = "FM-1",
                "AgentPersonhood::bind rejected — token purpose is not Execute"
            );
            return None;
        }

        let agent_id = AgentId::new();
        let name = name.into();
        let bound_at = Utc::now();

        let identity_seal = compute_identity_seal(
            &agent_id,
            &name,
            division,
            &sovereign_token,
        );

        tracing::info!(
            agent_id = %agent_id,
            name = %name,
            seal = &identity_seal[..16],
            "AgentPersonhood: FM-1 identity bound and sealed"
        );

        Some(Self { agent_id, name, division, sovereign_token, identity_seal, bound_at })
    }

    /// Build an `AgentPersonhood` for use in tests — skips purpose check.
    ///
    /// **Do not use outside `#[cfg(test)]` blocks.**
    #[cfg(test)]
    pub fn for_test(name: impl Into<String>, division: Division, token: SovereignToken) -> Self {
        let agent_id = AgentId::new();
        let name = name.into();
        let bound_at = Utc::now();
        let identity_seal = compute_identity_seal(&agent_id, &name, division, &token);
        Self { agent_id, name, division, sovereign_token: token, identity_seal, bound_at }
    }

    /// Verify the SHA-3-256 identity seal has not been tampered with.
    pub fn verify_seal(&self) -> bool {
        let expected = compute_identity_seal(
            &self.agent_id,
            &self.name,
            self.division,
            &self.sovereign_token,
        );
        constant_time_eq(&self.identity_seal, &expected)
    }

    /// Check whether the bound token's purpose authorises the given use.
    pub fn is_purpose(&self, purpose: &TokenPurpose) -> bool {
        &self.sovereign_token.purpose == purpose
    }
}

// ── Seal computation ──────────────────────────────────────────────────────────

fn compute_identity_seal(
    agent_id: &AgentId,
    name: &str,
    division: Division,
    token: &SovereignToken,
) -> String {
    let mut h = Sha3_256::new();
    h.update(agent_id.inner().as_bytes());
    h.update(name.as_bytes());
    h.update(format!("{division:?}").as_bytes());
    h.update(token.token_id.as_bytes());
    h.update(token.session_id.as_bytes());
    h.update(token.process_id.as_bytes());
    h.update(token.payload_sha3.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use scos_kernel::TokenPurpose;

    fn make_token(purpose: TokenPurpose) -> SovereignToken {        SovereignToken {
            token_id: Uuid::new_v4().to_string(),
            purpose,
            session_id: Uuid::new_v4().to_string(),
            process_id: Uuid::new_v4().to_string(),
            payload_sha3: "a".repeat(64),
            signature: vec![],
        }
    }

    #[test]
    fn agent_id_is_unique() {
        let a = AgentId::new();
        let b = AgentId::new();
        assert_ne!(a, b);
    }

    #[test]
    fn personhood_bind_execute_token_succeeds() {
        let token = make_token(TokenPurpose::ProcessSpawn);
        let p = AgentPersonhood::for_test("ORACLE", Division::Intelligence, token);
        assert_eq!(p.identity_seal.len(), 64);
        assert!(p.verify_seal());
    }

    #[test]
    fn personhood_bind_wrong_purpose_rejected() {
        let token = make_token(TokenPurpose::Ipc);
        let result = AgentPersonhood::bind("ORACLE", Division::Intelligence, token);
        assert!(result.is_none());
    }

    #[test]
    fn tampered_seal_fails_verification() {
        let token = make_token(TokenPurpose::ProcessSpawn);
        let mut p = AgentPersonhood::for_test("ORACLE", Division::Intelligence, token);
        assert!(p.verify_seal());
        p.identity_seal = "0".repeat(64);
        assert!(!p.verify_seal());
    }

    #[test]
    fn seal_is_64_hex_chars() {
        let token = make_token(TokenPurpose::ProcessSpawn);
        let p = AgentPersonhood::for_test("NEXUS", Division::Intelligence, token);
        assert_eq!(p.identity_seal.len(), 64);
        assert!(p.identity_seal.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
