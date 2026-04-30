// network — BSM-C GAP-9: Network Tier Enforcement
//
// BSM-C Living Registry GAP-9, Section 6.2:
//   "The three network tiers must be enforced at the software layer:
//    ISOLATION (default) — no outbound traffic permitted.
//    BRIDGE     — Venice AI only, explicit opt-in required.
//    MESH       — Muscelii sovereign P2P mesh only."
//
// Every outbound connection attempt MUST pass through `NetworkGuard::evaluate()`
// before a socket is opened. Any attempt to call an external host without
// transitioning out of ISOLATION triggers a TERMINUS-level refusal.
//
// Tier transition rules (BSM-C Section 6.2.3):
//   ISOLATION → BRIDGE  — requires VENICE_BRIDGE_OPT_IN=1 or explicit call
//   ISOLATION → MESH    — always permitted (Muscelii is sovereign)
//   BRIDGE    → MESH    — always permitted
//   BRIDGE    → ISOLATION — always permitted (downgrade)
//   MESH      → BRIDGE  — requires opt-in
//   MESH      → ISOLATION — always permitted (downgrade)
//
// Article VIII — Hardware Independence: no hardware firewall assumed.
// Article I    — Sovereignty of Code: software enforces its own perimeter.
// Article II   — Zero-Trace: audit records contain only hashed destinations.

use sha3::{Sha3_256, Digest};
use chrono::Utc;
use thiserror::Error;
use tracing::{debug, error, info, warn};

// ── NetworkTier ───────────────────────────────────────────────────────────────

/// The three BSM-C network tiers (Section 6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkTier {
    /// No outbound traffic permitted. Default at process start.
    /// Any outbound attempt returns `NetworkError::IsolationViolation`.
    Isolation,

    /// Venice AI only. Permits HTTPS to `api.venice.ai` exclusively.
    /// Requires explicit opt-in (`VENICE_BRIDGE_OPT_IN=1` or API call).
    Bridge,

    /// Muscelii sovereign P2P mesh only.
    /// Permits RFC-1918 addresses, loopback, and `autarch://` scheme.
    /// Never permits clearnet hosts.
    Mesh,
}

impl std::fmt::Display for NetworkTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Isolation => write!(f, "ISOLATION"),
            Self::Bridge    => write!(f, "BRIDGE"),
            Self::Mesh      => write!(f, "MESH"),
        }
    }
}

// ── NetworkError ──────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum NetworkError {
    /// Outbound attempt while in ISOLATION tier.
    #[error("TERMINUS: outbound blocked — ISOLATION tier active (dest_hash={dest_hash})")]
    IsolationViolation { dest_hash: String },

    /// Destination not permitted in BRIDGE tier (non-Venice host).
    #[error("TERMINUS: BRIDGE tier only permits api.venice.ai (dest_hash={dest_hash})")]
    BridgeHostNotAllowed { dest_hash: String },

    /// Destination not permitted in MESH tier (clearnet host detected).
    #[error("TERMINUS: MESH tier only permits RFC-1918 / local / autarch:// (dest_hash={dest_hash})")]
    MeshHostNotAllowed { dest_hash: String },

    /// Transition to BRIDGE requires explicit opt-in.
    #[error("TERMINUS: transition to BRIDGE tier requires VENICE_BRIDGE_OPT_IN=1")]
    BridgeOptInRequired,

    /// Downgrade from higher tier is always allowed but this validates the from/to pair.
    #[error("Invalid tier transition: {from} → {to}")]
    InvalidTransition { from: String, to: String },
}

// ── NetworkAuditRecord ────────────────────────────────────────────────────────

/// Structured audit record emitted for every `evaluate()` call.
///
/// Article II compliance: the raw destination is **never** stored.
/// Only the SHA-3-256 hash of the destination string is recorded.
#[derive(Debug, Clone)]
pub struct NetworkAuditRecord {
    /// SHA-3-256 hex of the destination string (never the plaintext).
    pub dest_hash: String,
    /// Tier active at time of this evaluation.
    pub tier: NetworkTier,
    /// Whether the request was allowed (true) or blocked (false).
    pub allowed: bool,
    /// RFC-3339 timestamp of the evaluation.
    pub timestamp: String,
}

impl NetworkAuditRecord {
    fn new(dest_hash: String, tier: NetworkTier, allowed: bool) -> Self {
        Self {
            dest_hash,
            tier,
            allowed,
            timestamp: Utc::now().to_rfc3339(),
        }
    }
}

// ── NetworkGuard ──────────────────────────────────────────────────────────────

/// Software network perimeter enforcer (BSM-C GAP-9).
///
/// Instantiated in `SovereignSession` at `sovereignty::init()`. All outbound
/// calls route through `evaluate()` before any socket operation. The guard
/// lives in RAM and is wiped with the session on drop.
///
/// # Default state
/// `NetworkTier::Isolation` — no traffic is permitted until an explicit
/// `transition_to()` call grants a higher tier.
pub struct NetworkGuard {
    tier: NetworkTier,
    /// Whether BRIDGE opt-in was explicitly granted.
    bridge_opted_in: bool,
    /// RAM-only audit ledger — never written to disk.
    audit_log: Vec<NetworkAuditRecord>,
}

impl NetworkGuard {
    /// Create a new guard in ISOLATION tier (secure default).
    pub fn new() -> Self {
        info!(
            bsm_code = "network.guard.init",
            tier = %NetworkTier::Isolation,
            "NetworkGuard initialised — ISOLATION tier active (GAP-9, Article I)"
        );
        Self {
            tier: NetworkTier::Isolation,
            bridge_opted_in: false,
            audit_log: Vec::new(),
        }
    }

    /// Create from environment — reads `VENICE_BRIDGE_OPT_IN` to set initial tier.
    pub fn from_env() -> Self {
        let opted_in = std::env::var("VENICE_BRIDGE_OPT_IN")
            .map(|v| v == "1")
            .unwrap_or(false);
        let tier = if opted_in { NetworkTier::Bridge } else { NetworkTier::Isolation };
        info!(
            bsm_code = "network.guard.from_env",
            tier = %tier,
            "NetworkGuard from_env - tier: {}", tier
        );
        Self {
            tier,
            bridge_opted_in: opted_in,
            audit_log: Vec::new(),
        }
    }

    /// Current network tier.
    pub fn tier(&self) -> NetworkTier {
        self.tier
    }

    /// Transition to a new tier, subject to BSM-C 6.2.3 transition rules.
    ///
    /// # Errors
    /// - `BridgeOptInRequired` if transitioning to BRIDGE without opt-in.
    /// - `InvalidTransition` for any other disallowed pairing (currently none).
    pub fn transition_to(&mut self, target: NetworkTier) -> Result<(), NetworkError> {
        match (self.tier, target) {
            // Downgrades always allowed
            (_, NetworkTier::Isolation) => {
                info!(
                    bsm_code = "network.tier.transition",
                    from = %self.tier,
                    to   = %NetworkTier::Isolation,
                    "NetworkGuard: tier downgrade to ISOLATION"
                );
                self.tier = NetworkTier::Isolation;
                Ok(())
            }

            // ISOLATION/MESH → BRIDGE requires opt-in
            (_, NetworkTier::Bridge) => {
                if !self.bridge_opted_in {
                    error!(
                        bsm_code = "network.bridge.blocked",
                        "NetworkGuard: BRIDGE transition blocked — opt-in not granted"
                    );
                    return Err(NetworkError::BridgeOptInRequired);
                }
                info!(
                    bsm_code = "network.tier.transition",
                    from = %self.tier,
                    to   = %NetworkTier::Bridge,
                    "NetworkGuard: tier upgraded to BRIDGE (Venice AI permitted)"
                );
                self.tier = NetworkTier::Bridge;
                Ok(())
            }

            // Any tier → MESH always allowed (sovereign)
            (_, NetworkTier::Mesh) => {
                info!(
                    bsm_code = "network.tier.transition",
                    from = %self.tier,
                    to   = %NetworkTier::Mesh,
                    "NetworkGuard: tier set to MESH (Muscelii sovereign P2P)"
                );
                self.tier = NetworkTier::Mesh;
                Ok(())
            }
        }
    }

    /// Grant BRIDGE tier opt-in (mirrors `VENICE_BRIDGE_OPT_IN=1`).
    /// Does not automatically transition — caller must call `transition_to(Bridge)`.
    pub fn grant_bridge_opt_in(&mut self) {
        self.bridge_opted_in = true;
        info!(
            bsm_code = "network.bridge.opt_in",
            "NetworkGuard: BRIDGE tier opt-in granted by sovereign architect"
        );
    }

    /// **Core enforcement point** — must be called before any outbound socket op.
    ///
    /// Checks the `destination` string against the current tier's allow-list.
    /// Emits a `NetworkAuditRecord` to the RAM-only ledger for every call.
    ///
    /// `destination` format: `"https://api.venice.ai/..."` or `"192.168.1.5:8080"`
    /// or `"autarch://peer-id"`.
    ///
    /// # Errors
    /// Returns the appropriate `NetworkError` variant if the call is blocked.
    pub fn evaluate(&mut self, destination: &str) -> Result<(), NetworkError> {
        let dest_hash = hex_hash(destination);

        let result = match self.tier {
            NetworkTier::Isolation => {
                warn!(
                    bsm_code = "network.isolation.block",
                    dest_hash = %dest_hash,
                    "TERMINUS: outbound blocked — ISOLATION tier (GAP-9)"
                );
                Err(NetworkError::IsolationViolation { dest_hash: dest_hash.clone() })
            }

            NetworkTier::Bridge => {
                if is_venice_host(destination) {
                    debug!(
                        bsm_code = "network.bridge.allow",
                        dest_hash = %dest_hash,
                        "NetworkGuard: BRIDGE allow — Venice AI host confirmed"
                    );
                    Ok(())
                } else {
                    warn!(
                        bsm_code = "network.bridge.block",
                        dest_hash = %dest_hash,
                        "TERMINUS: BRIDGE tier — non-Venice destination blocked"
                    );
                    Err(NetworkError::BridgeHostNotAllowed { dest_hash: dest_hash.clone() })
                }
            }

            NetworkTier::Mesh => {
                if is_mesh_destination(destination) {
                    debug!(
                        bsm_code = "network.mesh.allow",
                        dest_hash = %dest_hash,
                        "NetworkGuard: MESH allow — sovereign local destination"
                    );
                    Ok(())
                } else {
                    warn!(
                        bsm_code = "network.mesh.block",
                        dest_hash = %dest_hash,
                        "TERMINUS: MESH tier — clearnet destination blocked"
                    );
                    Err(NetworkError::MeshHostNotAllowed { dest_hash: dest_hash.clone() })
                }
            }
        };

        let allowed = result.is_ok();
        self.audit_log.push(NetworkAuditRecord::new(dest_hash, self.tier, allowed));
        result
    }

    /// RAM-only audit ledger — all evaluate() calls recorded here.
    pub fn audit_log(&self) -> &[NetworkAuditRecord] {
        &self.audit_log
    }

    /// Count of blocked outbound attempts in this session.
    pub fn blocked_count(&self) -> usize {
        self.audit_log.iter().filter(|r| !r.allowed).count()
    }

    /// Count of allowed outbound attempts in this session.
    pub fn allowed_count(&self) -> usize {
        self.audit_log.iter().filter(|r| r.allowed).count()
    }
}

impl Default for NetworkGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for NetworkGuard {
    fn drop(&mut self) {
        // Wipe audit log from RAM on session end — Article II.
        self.audit_log.clear();
        self.audit_log.shrink_to_fit();
    }
}

// ── Destination validators ────────────────────────────────────────────────────

/// BRIDGE tier: only permits Venice AI hosts.
///
/// Allowed: `api.venice.ai`, `*.venice.ai`
fn is_venice_host(destination: &str) -> bool {
    let lower = destination.to_lowercase();
    // Strip scheme
    let host_part = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    // Extract host (before first '/' or ':')
    let host = host_part.split(&['/', ':']).next().unwrap_or(host_part);
    host == "api.venice.ai" || host.ends_with(".venice.ai")
}

/// MESH tier: permits RFC-1918, loopback, multicast, and `autarch://` scheme.
///
/// - Loopback:     `127.x.x.x`, `::1`, `localhost`
/// - RFC-1918:     `10.x.x.x`, `172.16-31.x.x`, `192.168.x.x`
/// - Multicast:    `224.x.x.x`, `239.x.x.x`
/// - IPv6 link-local: `fe80::`
/// - Sovereign:    `autarch://` scheme
fn is_mesh_destination(destination: &str) -> bool {
    let lower = destination.to_lowercase();

    // autarch:// sovereign scheme
    if lower.starts_with("autarch://") {
        return true;
    }

    // Strip scheme to get host
    let host_part = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .or_else(|| lower.strip_prefix("tcp://"))
        .or_else(|| lower.strip_prefix("udp://"))
        .unwrap_or(&lower);
    let host = host_part.split(&['/', ':']).next().unwrap_or(host_part);

    // Loopback
    if host == "localhost" || host == "::1" || host.starts_with("127.") {
        return true;
    }

    // RFC-1918 and multicast (simple prefix checks)
    if host.starts_with("10.") || host.starts_with("192.168.") {
        return true;
    }
    if host.starts_with("172.") {
        // 172.16.0.0/12 — second octet 16–31
        if let Some(second) = host.split('.').nth(1) {
            if let Ok(n) = second.parse::<u8>() {
                if (16..=31).contains(&n) {
                    return true;
                }
            }
        }
    }
    // Multicast
    if host.starts_with("224.") || host.starts_with("239.") {
        return true;
    }
    // IPv6 link-local
    if host.starts_with("fe80:") {
        return true;
    }

    false
}

/// Produce a SHA-3-256 hex string from a destination — used in audit records (NIST FIPS 202).
/// Raw destination is never stored (Article II).
fn hex_hash(s: &str) -> String {
    hex::encode(Sha3_256::digest(s.as_bytes()))
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── NetworkTier display ───────────────────────────────────────────────────

    #[test]
    fn tier_display_strings() {
        assert_eq!(NetworkTier::Isolation.to_string(), "ISOLATION");
        assert_eq!(NetworkTier::Bridge.to_string(), "BRIDGE");
        assert_eq!(NetworkTier::Mesh.to_string(), "MESH");
    }

    // ── ISOLATION tier ───────────────────────────────────────────────────────

    #[test]
    fn isolation_blocks_all_outbound() {
        let mut guard = NetworkGuard::new();
        assert_eq!(guard.tier(), NetworkTier::Isolation);

        let destinations = [
            "https://api.venice.ai/chat",
            "https://google.com",
            "192.168.1.1:8080",
            "autarch://peer-abc",
        ];
        for dest in &destinations {
            let result = guard.evaluate(dest);
            assert!(
                matches!(result, Err(NetworkError::IsolationViolation { .. })),
                "ISOLATION should block: {dest}"
            );
        }
        assert_eq!(guard.blocked_count(), 4);
        assert_eq!(guard.allowed_count(), 0);
    }

    #[test]
    fn isolation_audit_log_records_attempts() {
        let mut guard = NetworkGuard::new();
        let _ = guard.evaluate("https://example.com");
        let _ = guard.evaluate("https://other.com");
        assert_eq!(guard.audit_log().len(), 2);
        assert!(guard.audit_log().iter().all(|r| !r.allowed));
    }

    // ── BRIDGE tier ───────────────────────────────────────────────────────────

    #[test]
    fn bridge_allows_venice_ai() {
        let mut guard = NetworkGuard::new();
        guard.grant_bridge_opt_in();
        guard.transition_to(NetworkTier::Bridge).unwrap();

        assert!(guard.evaluate("https://api.venice.ai/api/v1/chat/completions").is_ok());
        assert!(guard.evaluate("https://models.venice.ai/list").is_ok());
    }

    #[test]
    fn bridge_blocks_non_venice() {
        let mut guard = NetworkGuard::new();
        guard.grant_bridge_opt_in();
        guard.transition_to(NetworkTier::Bridge).unwrap();

        let blocked = [
            "https://api.openai.com/v1/chat",
            "https://google.com",
            "https://github.com",
            "192.168.1.10:9000",
        ];
        for dest in &blocked {
            assert!(
                matches!(guard.evaluate(dest), Err(NetworkError::BridgeHostNotAllowed { .. })),
                "BRIDGE should block: {dest}"
            );
        }
    }

    #[test]
    fn bridge_transition_requires_opt_in() {
        let mut guard = NetworkGuard::new();
        // No opt-in granted — must fail
        assert!(matches!(
            guard.transition_to(NetworkTier::Bridge),
            Err(NetworkError::BridgeOptInRequired)
        ));
        assert_eq!(guard.tier(), NetworkTier::Isolation);
    }

    // ── MESH tier ────────────────────────────────────────────────────────────

    #[test]
    fn mesh_allows_local_and_sovereign() {
        let mut guard = NetworkGuard::new();
        guard.transition_to(NetworkTier::Mesh).unwrap();

        let allowed = [
            "autarch://peer-abc123",
            "192.168.1.5:8080",
            "10.0.0.1:4321",
            "172.16.0.5:1234",
            "172.31.255.255:9000",
            "127.0.0.1:3000",
            "localhost:5432",
        ];
        for dest in &allowed {
            assert!(guard.evaluate(dest).is_ok(), "MESH should allow: {dest}");
        }
    }

    #[test]
    fn mesh_blocks_clearnet() {
        let mut guard = NetworkGuard::new();
        guard.transition_to(NetworkTier::Mesh).unwrap();

        let blocked = [
            "https://api.venice.ai/chat",
            "https://google.com",
            "8.8.8.8:53",
            "52.0.0.1:443",
        ];
        for dest in &blocked {
            assert!(
                matches!(guard.evaluate(dest), Err(NetworkError::MeshHostNotAllowed { .. })),
                "MESH should block: {dest}"
            );
        }
    }

    #[test]
    fn mesh_transition_no_opt_in_required() {
        let mut guard = NetworkGuard::new();
        // MESH is sovereign — no opt-in required
        assert!(guard.transition_to(NetworkTier::Mesh).is_ok());
        assert_eq!(guard.tier(), NetworkTier::Mesh);
    }

    // ── Tier transitions ──────────────────────────────────────────────────────

    #[test]
    fn downgrade_to_isolation_always_allowed() {
        let mut guard = NetworkGuard::new();
        guard.transition_to(NetworkTier::Mesh).unwrap();
        assert_eq!(guard.tier(), NetworkTier::Mesh);
        guard.transition_to(NetworkTier::Isolation).unwrap();
        assert_eq!(guard.tier(), NetworkTier::Isolation);
    }

    #[test]
    fn bridge_to_mesh_allowed() {
        let mut guard = NetworkGuard::new();
        guard.grant_bridge_opt_in();
        guard.transition_to(NetworkTier::Bridge).unwrap();
        guard.transition_to(NetworkTier::Mesh).unwrap();
        assert_eq!(guard.tier(), NetworkTier::Mesh);
    }

    // ── Audit log ────────────────────────────────────────────────────────────

    #[test]
    fn audit_log_never_stores_plaintext_destination() {
        let mut guard = NetworkGuard::new();
        let dest = "https://api.venice.ai/secret-path";
        let _ = guard.evaluate(dest);
        let record = &guard.audit_log()[0];
        // dest_hash must not contain the plaintext
        assert!(!record.dest_hash.contains("venice.ai"));
        assert!(!record.dest_hash.contains("secret-path"));
        assert_eq!(record.dest_hash.len(), 64); // SHA-3-256 hex = 64 chars
    }

    #[test]
    fn audit_log_counts_correctly() {
        let mut guard = NetworkGuard::new();
        guard.grant_bridge_opt_in();
        guard.transition_to(NetworkTier::Bridge).unwrap();

        let _ = guard.evaluate("https://api.venice.ai/ok");       // allow
        let _ = guard.evaluate("https://google.com");              // block
        let _ = guard.evaluate("https://api.venice.ai/ok2");      // allow

        assert_eq!(guard.allowed_count(), 2);
        assert_eq!(guard.blocked_count(), 1);
        assert_eq!(guard.audit_log().len(), 3);
    }
}
