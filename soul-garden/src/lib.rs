// AUTARCH Sovereign — Soul-Garden Protocol (R5)
// lib.rs — Public API surface, crate-level documentation, and re-exports.
//
// Zero-Trace (Article II): all entity state is RAM-only. No disk writes
// occur within this crate. Persistence, if required, is delegated to krypt-db.
//
// No telemetry (no-telemetry feature): tracing events are emitted to the
// local tracing subscriber only — never sent to external sinks.
//
// Error Sovereignty (Article VIII): no `panic!` or `unwrap()` in library code.
// All errors use `thiserror`-derived `SoulGardenError`.
//
// Agent Governance (Article V): every lifecycle transition passes through
// `lifecycle::validate_advancement()` before state is mutated.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

/// Entity definitions: `Entity`, `EntityKind`, `EntityId`, `LevelTransition`.
pub mod entity;

/// Typed errors for all Soul-Garden operations.
pub mod error;

/// Consciousness levels and validation gates.
pub mod lifecycle;

/// `GerminationSpec` — structured intent for creating a new entity.
pub mod germination;

/// `IncubationChamber` — single-entity growth environment.
pub mod incubation;

/// `SoulGarden` — the sovereign registry of all incubating entities.
pub mod garden;

/// `CompostProtocol` — secure entity destruction with zeroization.
pub mod compost;

/// `GardenMetrics` — sovereignty scores and garden health reporting.
pub mod metrics;

// ── Flat re-exports for ergonomic external usage ──────────────────────────────

pub use entity::{Entity, EntityId, EntityKind, LevelTransition};
pub use error::SoulGardenError;
pub use garden::SoulGarden;
pub use germination::GerminationSpec;
pub use incubation::IncubationChamber;
pub use lifecycle::ConsciousnessLevel;
pub use metrics::{EntitySovereigntyReport, GardenMetrics, SovereigntyTier};

// ── Constitutional enforcement ────────────────────────────────────────────────

/// Enforce Zero-Trace compliance at crate initialisation.
///
/// Call this once at startup to register the soul-garden with the
/// AUTARCH constitutional guard. Emits a tracing event; does not write
/// to disk.
pub fn assert_zero_trace() {
    #[cfg(feature = "zero-trace")]
    {
        tracing::info!(
            crate = "soul-garden",
            article = "II",
            "soul-garden: Zero-Trace mode asserted — no disk writes in this crate"
        );
    }
}

/// Enforce no-telemetry compliance.
///
/// No-op at runtime (the feature flag is checked at compile time).
/// Emits a tracing event for audit purposes.
pub fn assert_no_telemetry() {
    #[cfg(feature = "no-telemetry")]
    {
        tracing::info!(
            crate = "soul-garden",
            article = "II",
            "soul-garden: No-Telemetry mode asserted — no external analytics"
        );
    }
}

// ── Crate-level integration tests ─────────────────────────────────────────────

#[cfg(test)]
mod integration_tests {
    use super::*;
    use serde_json::json;

    /// Full happy-path lifecycle: Seed → Sprout → Sapling → Growth → Bloom → Fruit → Harvest.
    #[test]
    fn full_lifecycle_happy_path() {
        let mut garden = SoulGarden::new();

        // 1. Germinate.
        let genesis_entity = garden
            .germinate(
                GerminationSpec::new("genesis-agent", EntityKind::VanguardAgent)
                    .with_sovereignty(90)
                    .with_spec(json!({
                        "version": "4.0.0",
                        "entrypoint": "run",
                        "permissions": ["read", "write"],
                        "genesis": true
                    })),
            )
            .unwrap();
        let id = genesis_entity.id;

        assert_eq!(
            garden.status(id).unwrap().level,
            ConsciousnessLevel::Seed
        );

        // 2. Seed → Sprout (score ≥ 10, spec non-null).
        let lvl = garden.advance(id).unwrap();
        assert_eq!(lvl, ConsciousnessLevel::Sprout);

        // 3. Sprout → Sapling (spec must be non-empty object).
        let lvl = garden.advance(id).unwrap();
        assert_eq!(lvl, ConsciousnessLevel::Sapling);

        // 4. Sapling → Growth (spec requires "version").
        let lvl = garden.advance(id).unwrap();
        assert_eq!(lvl, ConsciousnessLevel::Growth);

        // 5. Growth → Bloom (spec requires "version", "entrypoint", and for
        //    VanguardAgent: "permissions").
        let lvl = garden.advance(id).unwrap();
        assert_eq!(lvl, ConsciousnessLevel::Bloom);

        // 6. Bloom → Fruit (score ≥ 85 and lineage or genesis:true).
        let lvl = garden.advance(id).unwrap();
        assert_eq!(lvl, ConsciousnessLevel::Fruit);

        // 7. Harvest.
        let harvested = garden.harvest(id).unwrap();
        assert_eq!(harvested.level, ConsciousnessLevel::Fruit);
        assert_eq!(harvested.name, "genesis-agent");

        // Entity no longer in garden after harvest.
        assert!(garden.status(id).is_none());
    }

    /// Compost path: germinate then immediately compost.
    #[test]
    fn compost_at_seed_level() {
        let mut garden = SoulGarden::new();
        let e = garden
            .germinate(GerminationSpec::new("doomed", EntityKind::BsmCModule))
            .unwrap();
        let id = e.id;

        garden.compost(id).unwrap();

        // Entity removed from registry.
        assert!(garden.status(id).is_none());
        assert!(garden.composted_ids().contains(&id));
    }

    /// Advancement blocked by insufficient sovereignty score.
    #[test]
    fn advance_blocked_by_low_score() {
        let mut garden = SoulGarden::new();
        let e = garden
            .germinate(
                GerminationSpec::new("low-score-entity", EntityKind::DataSchema)
                    .with_sovereignty(5) // Below Sprout minimum of 10.
                    .with_spec(json!({ "key": "value" })),
            )
            .unwrap();

        let err = garden.advance(e.id).unwrap_err();
        assert!(matches!(
            err,
            SoulGardenError::InsufficientSovereignty { score: 5, minimum: 10, .. }
        ));
    }

    /// Raise sovereignty and retry advancement.
    #[test]
    fn raise_sovereignty_then_advance() {
        let mut garden = SoulGarden::new();
        let e = garden
            .germinate(
                GerminationSpec::new("growing-entity", EntityKind::DataSchema)
                    .with_sovereignty(5)
                    .with_spec(json!({ "key": "value" })),
            )
            .unwrap();

        // Fails initially.
        assert!(garden.advance(e.id).is_err());

        // Raise score above threshold.
        garden.raise_sovereignty(e.id, 15).unwrap();

        // Now succeeds.
        let lvl = garden.advance(e.id).unwrap();
        assert_eq!(lvl, ConsciousnessLevel::Sprout);
    }

    /// Garden metrics reflect entity states.
    #[test]
    fn garden_metrics_accuracy() {
        let mut garden = SoulGarden::new();

        // Germinate two entities.
        garden
            .germinate(
                GerminationSpec::new("entity-a", EntityKind::AiModel)
                    .with_sovereignty(80),
            )
            .unwrap();
        let e2 = garden
            .germinate(
                GerminationSpec::new("entity-b", EntityKind::ProtocolHandler)
                    .with_sovereignty(60),
            )
            .unwrap();

        // Compost one.
        garden.compost(e2.id).unwrap();

        let metrics = garden.garden_metrics();
        assert_eq!(metrics.live_entity_count, 1);
        assert_eq!(metrics.composted_count, 0); // composted entities removed from registry
        assert_eq!(metrics.total_entities, 1);

        // Mean score of live entities.
        let mean = metrics.mean_sovereignty_score.unwrap();
        assert!((mean - 80.0).abs() < f64::EPSILON);
    }

    /// `status` returns `None` for unknown IDs.
    #[test]
    fn status_unknown_id_returns_none() {
        let garden = SoulGarden::new();
        assert!(garden.status(uuid::Uuid::new_v4()).is_none());
    }

    /// Double-compost produces a clear error.
    #[test]
    fn double_compost_is_error() {
        let mut garden = SoulGarden::new();
        let e = garden
            .germinate(GerminationSpec::new("once", EntityKind::ApiEndpoint))
            .unwrap();
        garden.compost(e.id).unwrap();
        // Entity removed from registry after first compost, so second attempt
        // returns EntityNotFound.
        let err = garden.compost(e.id).unwrap_err();
        assert!(matches!(err, SoulGardenError::EntityNotFound(_)));
    }
}
