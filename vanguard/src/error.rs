// AUTARCH Sovereign — Vanguard Error Types
// Article VIII: All violations return Result<T, VanguardError>. No panic!.
// BSM-C v7.0.0 — added kernel/identity/intent/audit variants.

use thiserror::Error;

#[derive(Error, Debug, Clone)]
pub enum VanguardError {
    #[error("Constitution violation in agent '{agent}': {message}")]
    ConstitutionViolation { agent: String, message: String },

    #[error("Sovereignty compromised in agent '{agent}': {reason}")]
    SovereigntyCompromised { agent: String, reason: String },

    #[error("Agent '{name}' not found in registry")]
    AgentNotFound { name: String },

    #[error("Invocation failed in agent '{agent}': {message}")]
    InvocationFailed { agent: String, message: String },

    #[error("Extractive pattern detected: {pattern}")]
    ExtractivePatternDetected { pattern: String },

    #[error("Zero-trace violation: {0}")]
    ZeroTraceViolation(String),

    #[error("BSM-C spec invalid: {0}")]
    InvalidSpec(String),

    #[error("Cross-agent routing failed: from='{from}' to='{to}': {reason}")]
    RoutingFailed { from: String, to: String, reason: String },

    #[error("Semantic encryption error: {0}")]
    EncryptionError(String),

    #[error("Environmental scan error: {0}")]
    ScanError(String),

    #[error("Quarantine enforced on agent '{agent}': {reason}")]
    AgentQuarantined { agent: String, reason: String },

    #[error("Nine Gates validation failed at gate {gate}: {message}")]
    NineGatesFailed { gate: u8, message: String },

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Context thread broken: {0}")]
    ContextThreadBroken(String),

    // ── BSM-C v7.0.0 additions ────────────────────────────────────────────────

    /// FM-2: SCOS kernel is not ready — agent cannot spawn without sovereign runtime.
    #[error("Kernel not ready — FM-2 gate blocked agent '{agent}'")]
    KernelNotReady { agent: String },

    /// FM-1: Agent has not been bound to a SovereignIdentity (AgentPersonhood not sealed).
    #[error("Identity not bound for agent '{agent}' — FM-1 gate requires SovereignToken")]
    IdentityNotBound { agent: String },

    /// Intent pipeline could not resolve a valid IntentVector from raw input.
    #[error("Intent unresolvable: '{raw}' — {reason}")]
    IntentUnresolvable { raw: String, reason: String },

    /// Merkle audit log is corrupt or unreadable.
    #[error("Audit log corrupt for agent '{agent}': {detail}")]
    AuditLogCorrupt { agent: String, detail: String },

    /// Required ML-DSA-65 signature is missing from the invocation seal.
    #[error("Signature missing on agent invocation '{agent}'")]
    SignatureMissing { agent: String },

    /// Generic internal error (e.g. from embedded subsystems like EscrowWrapper).
    #[error("Internal error: {0}")]
    InternalError(String),
}

