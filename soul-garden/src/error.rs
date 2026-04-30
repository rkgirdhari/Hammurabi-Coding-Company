// AUTARCH Sovereign — Soul-Garden Protocol (R5)
// Article VIII: Error Sovereignty — all errors typed, no panics in library code.

use thiserror::Error;
use crate::entity::EntityId;
use crate::lifecycle::ConsciousnessLevel;

/// All errors emitted by the Soul-Garden Protocol.
#[derive(Debug, Error)]
pub enum SoulGardenError {
    // ── Entity lifecycle errors ────────────────────────────────────────────────
    #[error("entity {0} not found in garden")]
    EntityNotFound(EntityId),

    #[error("entity {id} cannot advance: already at maximum level {level:?}")]
    AlreadyAtMaxLevel {
        id: EntityId,
        level: ConsciousnessLevel,
    },

    #[error("entity {0} is composted and no longer accessible")]
    EntityComposted(EntityId),

    #[error(
        "entity {id} failed validation gate for level {target:?}: {reason}"
    )]
    ValidationGateFailed {
        id: EntityId,
        target: ConsciousnessLevel,
        reason: String,
    },

    #[error(
        "harvest requires entity at Fruit level; entity {id} is at {actual:?}"
    )]
    NotRipe {
        id: EntityId,
        actual: ConsciousnessLevel,
    },

    #[error("germination failed for '{name}': {reason}")]
    GerminationFailed { name: String, reason: String },

    // ── Constitutional violations ──────────────────────────────────────────────
    #[error("Article V violated — agent governance: {0}")]
    ArticleVViolation(String),

    #[error("Article II violated — zero-trace: {0}")]
    ArticleIIViolation(String),

    // ── Sovereignty score ──────────────────────────────────────────────────────
    #[error(
        "sovereignty score {score} below minimum {minimum} required for level {level:?}"
    )]
    InsufficientSovereignty {
        score: u8,
        minimum: u8,
        level: ConsciousnessLevel,
    },

    // ── Compost / zeroize ─────────────────────────────────────────────────────
    #[error("secure compost failed for entity {0}: memory could not be zeroized")]
    CompostFailed(EntityId),

    // ── Serialization / internal ──────────────────────────────────────────────
    #[error("spec serialization error: {0}")]
    SpecError(#[from] serde_json::Error),

    #[error("internal garden error: {0}")]
    Internal(String),
}
