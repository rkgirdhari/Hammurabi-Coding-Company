// AUTARCH Sovereign — Soul-Garden Protocol (R5)
// lifecycle.rs — ConsciousnessLevel, transition rules, validation gates.
//
// Article V (Agent Governance): every level transition must pass the
// validation gate for the target level. Gates are deterministic and
// reject advancement when sovereignty requirements are not met.

use serde::{Deserialize, Serialize};

use crate::entity::{Entity, EntityKind};
use crate::error::SoulGardenError;

/// The seven consciousness levels of the Soul-Garden lifecycle.
///
/// Ordering is meaningful: `Seed < Sprout < … < Fruit < Compost`.
/// `Compost` is terminal — an entity cannot advance past it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ConsciousnessLevel {
    /// Raw intent, unformed — the entity exists only as a GerminationSpec.
    Seed    = 0,
    /// Initial structure defined — name, kind, and spec fields are populated.
    Sprout  = 1,
    /// Core logic implemented — spec is non-trivial and passes structural check.
    Sapling = 2,
    /// Tested and validated — sovereignty score meets growth threshold (≥ 40).
    Growth  = 3,
    /// Production-ready — sovereignty score ≥ 70, lineage verified.
    Bloom   = 4,
    /// Actively contributing to the system — sovereignty score ≥ 85.
    Fruit   = 5,
    /// End-of-life, secure deletion — terminal state, memory zeroized.
    Compost = 6,
}

impl ConsciousnessLevel {
    /// Return the level that follows this one in the normal progression, or
    /// `None` if this is `Fruit` (the last active level before compost).
    ///
    /// Note: callers advance to `Compost` via `SoulGarden::compost()`, never
    /// through `advance()`.
    pub fn next_active(&self) -> Option<ConsciousnessLevel> {
        match self {
            ConsciousnessLevel::Seed    => Some(ConsciousnessLevel::Sprout),
            ConsciousnessLevel::Sprout  => Some(ConsciousnessLevel::Sapling),
            ConsciousnessLevel::Sapling => Some(ConsciousnessLevel::Growth),
            ConsciousnessLevel::Growth  => Some(ConsciousnessLevel::Bloom),
            ConsciousnessLevel::Bloom   => Some(ConsciousnessLevel::Fruit),
            ConsciousnessLevel::Fruit   => None, // harvest or compost
            ConsciousnessLevel::Compost => None,
        }
    }

    /// Minimum sovereignty score required to enter this level.
    pub fn min_sovereignty(&self) -> u8 {
        match self {
            ConsciousnessLevel::Seed    => 0,
            ConsciousnessLevel::Sprout  => 10,
            ConsciousnessLevel::Sapling => 25,
            ConsciousnessLevel::Growth  => 40,
            ConsciousnessLevel::Bloom   => 70,
            ConsciousnessLevel::Fruit   => 85,
            ConsciousnessLevel::Compost => 0,   // compost is unconditional
        }
    }

    /// Human-readable description of this consciousness level.
    pub fn description(&self) -> &'static str {
        match self {
            ConsciousnessLevel::Seed    => "raw intent, unformed",
            ConsciousnessLevel::Sprout  => "initial structure defined",
            ConsciousnessLevel::Sapling => "core logic implemented",
            ConsciousnessLevel::Growth  => "tested and validated",
            ConsciousnessLevel::Bloom   => "production-ready",
            ConsciousnessLevel::Fruit   => "actively contributing to the system",
            ConsciousnessLevel::Compost => "end-of-life, securely composted",
        }
    }
}

impl std::fmt::Display for ConsciousnessLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConsciousnessLevel::Seed    => write!(f, "Seed"),
            ConsciousnessLevel::Sprout  => write!(f, "Sprout"),
            ConsciousnessLevel::Sapling => write!(f, "Sapling"),
            ConsciousnessLevel::Growth  => write!(f, "Growth"),
            ConsciousnessLevel::Bloom   => write!(f, "Bloom"),
            ConsciousnessLevel::Fruit   => write!(f, "Fruit"),
            ConsciousnessLevel::Compost => write!(f, "Compost"),
        }
    }
}

// ── Validation Gates ──────────────────────────────────────────────────────────

/// Validates that `entity` may advance to `target` level.
///
/// This is the Article V enforcement point. Each gate checks:
/// 1. The entity is not already composted.
/// 2. Sovereignty score meets the target minimum.
/// 3. Level-specific structural requirements on the spec / lineage.
///
/// Returns `Ok(())` on pass, `Err(SoulGardenError::ValidationGateFailed)`
/// (or a sovereignty error) on failure.
pub fn validate_advancement(
    entity: &Entity,
    target: ConsciousnessLevel,
) -> Result<(), SoulGardenError> {
    // Gate 0 — composted entities are immutable.
    if entity.is_composted() {
        return Err(SoulGardenError::EntityComposted(entity.id));
    }

    // Gate 1 — sovereignty score floor.
    let min_score = target.min_sovereignty();
    if entity.sovereignty_score < min_score {
        return Err(SoulGardenError::InsufficientSovereignty {
            score: entity.sovereignty_score,
            minimum: min_score,
            level: target,
        });
    }

    // Gate 2 — level-specific structural checks.
    match target {
        ConsciousnessLevel::Seed => {
            // Seeds are created by germination, not advanced into.
            Err(SoulGardenError::ValidationGateFailed {
                id: entity.id,
                target,
                reason: "Seed is the initial state; use germinate()".into(),
            })
        }

        ConsciousnessLevel::Sprout => {
            // Spec must exist and name must be non-empty.
            if entity.name.trim().is_empty() {
                return Err(SoulGardenError::ValidationGateFailed {
                    id: entity.id,
                    target,
                    reason: "entity name must not be empty".into(),
                });
            }
            if entity.spec.is_null() {
                return Err(SoulGardenError::ValidationGateFailed {
                    id: entity.id,
                    target,
                    reason: "spec must be defined (non-null) to sprout".into(),
                });
            }
            Ok(())
        }

        ConsciousnessLevel::Sapling => {
            // Spec must be an object with at least one key.
            match &entity.spec {
                serde_json::Value::Object(map) if !map.is_empty() => Ok(()),
                _ => Err(SoulGardenError::ValidationGateFailed {
                    id: entity.id,
                    target,
                    reason: "spec must be a non-empty JSON object to reach Sapling".into(),
                }),
            }
        }

        ConsciousnessLevel::Growth => {
            // Spec must have a "version" field.
            spec_requires_field(entity, target, "version")?;
            Ok(())
        }

        ConsciousnessLevel::Bloom => {
            // Spec must have "version" and "entrypoint" fields.
            // VanguardAgents also need a "permissions" array.
            spec_requires_field(entity, target, "version")?;
            spec_requires_field(entity, target, "entrypoint")?;
            if entity.kind == EntityKind::VanguardAgent {
                spec_requires_field(entity, target, "permissions")?;
            }
            Ok(())
        }

        ConsciousnessLevel::Fruit => {
            // Must have lineage (provenance) or be a genesis entity with a
            // "genesis" flag in its spec.
            spec_requires_field(entity, target, "version")?;
            spec_requires_field(entity, target, "entrypoint")?;
            let has_lineage = !entity.lineage.is_empty();
            let is_genesis  = entity
                .spec
                .get("genesis")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if !has_lineage && !is_genesis {
                return Err(SoulGardenError::ValidationGateFailed {
                    id: entity.id,
                    target,
                    reason: "entity must have lineage or be marked genesis:true to reach Fruit"
                        .into(),
                });
            }
            Ok(())
        }

        ConsciousnessLevel::Compost => {
            // Compost is triggered via compost(), never via advance().
            Err(SoulGardenError::ValidationGateFailed {
                id: entity.id,
                target,
                reason: "use compost() to destroy an entity; do not advance to Compost".into(),
            })
        }
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn spec_requires_field(
    entity: &Entity,
    target: ConsciousnessLevel,
    field: &str,
) -> Result<(), SoulGardenError> {
    if entity.spec.get(field).is_none() {
        Err(SoulGardenError::ValidationGateFailed {
            id: entity.id,
            target,
            reason: format!("spec missing required field '{field}' for {target} level"),
        })
    } else {
        Ok(())
    }
}
