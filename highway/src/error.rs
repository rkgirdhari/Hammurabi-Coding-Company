// AUTARCH Sovereign — A.I. Highway Error Types
// Zero-Trace Protocol: no panic!, thiserror only

use thiserror::Error;

use crate::levels::IntelligenceLevel;

/// All errors that can occur within the A.I. Highway.
#[derive(Debug, Error)]
pub enum HighwayError {
    // ── Toll Gate Errors ─────────────────────────────────────────────────────
    #[error("Sovereignty violation: score {score} is below threshold {threshold} for packet {packet_id}")]
    SovereigntyViolation {
        packet_id: uuid::Uuid,
        score: u8,
        threshold: u8,
    },

    #[error("Invalid namespace '{namespace}': {reason}")]
    InvalidNamespace { namespace: String, reason: String },

    #[error(
        "Rate limit exceeded for namespace '{namespace}': {current} packets/sec (max {limit})"
    )]
    RateLimitExceeded {
        namespace: String,
        current: u64,
        limit: u64,
    },

    // ── Interchange / Level Errors ────────────────────────────────────────────
    #[error(
        "Illegal level jump: cannot route from {from:?} directly to {to:?} — must traverse interchanges"
    )]
    IllegalLevelJump {
        from: IntelligenceLevel,
        to: IntelligenceLevel,
    },

    #[error("Interchange validation failed for transition {from:?} → {to:?}: {reason}")]
    InterchangeValidationFailed {
        from: IntelligenceLevel,
        to: IntelligenceLevel,
        reason: String,
    },

    #[error(
        "Cannot lower intelligence level: packet is at {current:?}, target {target:?} is lower"
    )]
    CannotLowerLevel {
        current: IntelligenceLevel,
        target: IntelligenceLevel,
    },

    // ── Lane Errors ───────────────────────────────────────────────────────────
    #[error("No available lane for level {0:?}")]
    NoAvailableLane(IntelligenceLevel),

    #[error("Lane '{lane_id}' is at capacity ({capacity} packets)")]
    LaneAtCapacity { lane_id: String, capacity: usize },

    #[error("Lane pool is empty — no lanes registered")]
    EmptyLanePool,

    // ── Load Balancer Errors ──────────────────────────────────────────────────
    #[error("Load balancer has no eligible nodes for packet {packet_id}")]
    NoEligibleNodes { packet_id: uuid::Uuid },

    #[error("All processing nodes are saturated")]
    AllNodesSaturated,

    // ── Signal Bus Errors ─────────────────────────────────────────────────────
    #[error("Signal bus is shut down — cannot broadcast signal '{signal_kind}'")]
    SignalBusShutdown { signal_kind: String },

    #[error("Signal delivery failed for signal '{signal_id}': {reason}")]
    SignalDeliveryFailed {
        signal_id: uuid::Uuid,
        reason: String,
    },

    // ── Packet Errors ─────────────────────────────────────────────────────────
    #[error("Packet {packet_id} has an empty payload")]
    EmptyPayload { packet_id: uuid::Uuid },

    #[error("Packet {packet_id} payload is not valid for level {level:?}: {reason}")]
    InvalidPayload {
        packet_id: uuid::Uuid,
        level: IntelligenceLevel,
        reason: String,
    },

    // ── Router Errors ─────────────────────────────────────────────────────────
    #[error("Highway router is not initialised")]
    RouterNotInitialised,

    #[error("Routing timed out for packet {packet_id} after {elapsed_ms}ms")]
    RoutingTimeout {
        packet_id: uuid::Uuid,
        elapsed_ms: u64,
    },

    // ── Internal / Unexpected ─────────────────────────────────────────────────
    #[error("Internal highway error: {0}")]
    Internal(String),

    // ── Sovereignty Gate Errors (BSM-C v7.0.0 FM gates) ──────────────────────
    #[error("kernel not ready: FM-2 boot gate has not been cleared")]
    KernelNotReady,

    #[error("audit log corrupt: Merkle chain verification failed")]
    AuditLogCorrupt,

    #[error(
        "packet seal missing: L4 artifact requires SHA-3 integrity seal for packet {packet_id}"
    )]
    PacketSealMissing { packet_id: uuid::Uuid },
}
