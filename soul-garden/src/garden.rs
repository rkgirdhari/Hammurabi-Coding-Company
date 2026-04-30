// AUTARCH Sovereign — Soul-Garden Protocol (R5)
// garden.rs — SoulGarden: the sovereign registry of all incubating entities.
//
// Zero-Trace: all entity state is in the HashMap — nothing is persisted to
// disk by this crate. Persistence, if needed, goes through krypt-db.
//
// Article V (Agent Governance): all lifecycle transitions are gated by
// validate_advancement() in lifecycle.rs.

use std::collections::HashMap;

use crate::compost::CompostProtocol;
use crate::entity::{Entity, EntityId};
use crate::error::SoulGardenError;
use crate::germination::GerminationSpec;
use crate::incubation::IncubationChamber;
use crate::lifecycle::ConsciousnessLevel;
use crate::metrics::GardenMetrics;

/// The sovereign registry of all incubating entities.
///
/// `SoulGarden` owns every [`IncubationChamber`] (and thus every [`Entity`])
/// in the system. It provides the primary API surface for:
/// - Germinating new entities from a [`GerminationSpec`].
/// - Advancing entities through consciousness levels.
/// - Harvesting `Fruit`-level entities for production use.
/// - Composting (securely destroying) entities.
/// - Querying entity status and garden-wide metrics.
///
/// ## Thread Safety
/// `SoulGarden` is intentionally `!Sync` and `!Send` by default (HashMap is
/// not `Sync`). Callers that need concurrent access should wrap it in
/// `Arc<Mutex<SoulGarden>>` or use the `tokio::sync::Mutex` variant.
#[derive(Debug, Default)]
pub struct SoulGarden {
    /// Live incubation chambers keyed by entity ID.
    chambers: HashMap<EntityId, IncubationChamber>,

    /// IDs of entities that have been composted (retained for audit).
    composted_ids: Vec<EntityId>,
}

impl SoulGarden {
    /// Create an empty garden.
    pub fn new() -> Self {
        tracing::info!("soul-garden: SoulGarden initialised — Zero-Trace mode active");
        Self {
            chambers: HashMap::new(),
            composted_ids: Vec::new(),
        }
    }

    // ── Primary API ───────────────────────────────────────────────────────────

    /// Germinate a new entity from a [`GerminationSpec`], placing it at
    /// [`ConsciousnessLevel::Seed`] in the garden.
    ///
    /// # Errors
    /// Propagates [`SoulGardenError::GerminationFailed`] if the spec is invalid.
    pub fn germinate(&mut self, spec: GerminationSpec) -> Result<Entity, SoulGardenError> {
        let entity = spec.germinate()?;
        let snapshot = entity.clone();
        let chamber = IncubationChamber::new(entity);
        self.chambers.insert(snapshot.id, chamber);

        tracing::info!(
            entity_id   = %snapshot.id,
            entity_name = %snapshot.name,
            kind        = %snapshot.kind,
            "soul-garden: new entity germinated at Seed level"
        );

        Ok(snapshot)
    }

    /// Advance the entity with `id` to the next consciousness level.
    ///
    /// Runs the constitutional validation gate for the target level. On
    /// success, returns the new [`ConsciousnessLevel`].
    ///
    /// # Errors
    /// - [`SoulGardenError::EntityNotFound`] if `id` is not in the garden.
    /// - [`SoulGardenError::EntityComposted`] if the entity is composted.
    /// - [`SoulGardenError::AlreadyAtMaxLevel`] if already at `Fruit`.
    /// - Gate-specific errors from [`crate::lifecycle::validate_advancement`].
    pub fn advance(&mut self, id: EntityId) -> Result<ConsciousnessLevel, SoulGardenError> {
        let chamber = self.get_chamber_mut(id)?;

        if chamber.is_composted() {
            return Err(SoulGardenError::EntityComposted(id));
        }

        chamber.advance()
    }

    /// Update the sovereignty score of an entity.
    ///
    /// Score is clamped to [0, 100]. Returns the new score.
    ///
    /// # Errors
    /// [`SoulGardenError::EntityNotFound`] if `id` is not in the garden.
    pub fn set_sovereignty_score(
        &mut self,
        id: EntityId,
        score: u8,
    ) -> Result<u8, SoulGardenError> {
        let chamber = self.get_chamber_mut(id)?;
        Ok(chamber.set_sovereignty_score(score))
    }

    /// Raise an entity's sovereignty score by `delta` (saturating at 100).
    ///
    /// # Errors
    /// [`SoulGardenError::EntityNotFound`] if `id` is not in the garden.
    pub fn raise_sovereignty(
        &mut self,
        id: EntityId,
        delta: u8,
    ) -> Result<u8, SoulGardenError> {
        let chamber = self.get_chamber_mut(id)?;
        Ok(chamber.raise_sovereignty(delta))
    }

    /// Harvest a `Fruit`-level entity, removing it from the garden and
    /// returning it for production use.
    ///
    /// The entity is removed from the registry. The caller owns it.
    ///
    /// # Errors
    /// - [`SoulGardenError::EntityNotFound`] if `id` is not in the garden.
    /// - [`SoulGardenError::NotRipe`] if the entity is not at `Fruit` level.
    pub fn harvest(&mut self, id: EntityId) -> Result<Entity, SoulGardenError> {
        let chamber = self.get_chamber_ref(id)?;

        if chamber.entity().level != ConsciousnessLevel::Fruit {
            return Err(SoulGardenError::NotRipe {
                id,
                actual: chamber.entity().level.clone(),
            });
        }

        let chamber = self.chambers.remove(&id).expect("chamber confirmed present");
        let entity = chamber.into_entity();

        tracing::info!(
            entity_id   = %entity.id,
            entity_name = %entity.name,
            "soul-garden: entity harvested for production use"
        );

        Ok(entity)
    }

    /// Securely destroy the entity with `id` using the CompostProtocol.
    ///
    /// Sensitive fields are zeroized in RAM. The entity's ID is added to
    /// `composted_ids` for audit purposes, and the chamber is removed.
    ///
    /// This method can compost an entity at *any* level, not just Fruit.
    ///
    /// # Errors
    /// - [`SoulGardenError::EntityNotFound`] if `id` is not in the garden.
    /// - [`SoulGardenError::EntityComposted`] if already composted.
    pub fn compost(&mut self, id: EntityId) -> Result<(), SoulGardenError> {
        let chamber = self.get_chamber_mut(id)?;
        CompostProtocol::execute(chamber.entity_mut())?;
        self.composted_ids.push(id);
        // Remove the chamber from the registry — the entity is destroyed.
        self.chambers.remove(&id);

        tracing::info!(
            entity_id = %id,
            "soul-garden: entity composted and removed from registry"
        );

        Ok(())
    }

    /// Return an immutable reference to the entity with `id`, if present.
    ///
    /// Returns `None` if the entity has been composted or never existed.
    pub fn status(&self, id: EntityId) -> Option<&Entity> {
        self.chambers.get(&id).map(|c| c.entity())
    }

    /// Compute and return overall garden metrics (RAM-only, no side effects).
    pub fn garden_metrics(&self) -> GardenMetrics {
        // Include all entities (live + still-in-chamber composted ones).
        // Post-compost, chambers are removed, so this naturally covers only live.
        GardenMetrics::compute(self.chambers.values().map(|c| c.entity()))
    }

    // ── Introspection ─────────────────────────────────────────────────────────

    /// Return a snapshot of all entity IDs that have been composted.
    pub fn composted_ids(&self) -> &[EntityId] {
        &self.composted_ids
    }

    /// Return the number of live entities (not composted).
    pub fn live_count(&self) -> usize {
        self.chambers.len()
    }

    /// Return all live entity IDs.
    pub fn live_ids(&self) -> Vec<EntityId> {
        self.chambers.keys().copied().collect()
    }

    /// Return all entities at a given consciousness level.
    pub fn entities_at_level(&self, level: ConsciousnessLevel) -> Vec<&Entity> {
        self.chambers
            .values()
            .filter(|c| c.entity().level == level)
            .map(|c| c.entity())
            .collect()
    }

    // ── Internal helpers ──────────────────────────────────────────────────────

    fn get_chamber_ref(&self, id: EntityId) -> Result<&IncubationChamber, SoulGardenError> {
        self.chambers
            .get(&id)
            .ok_or(SoulGardenError::EntityNotFound(id))
    }

    fn get_chamber_mut(
        &mut self,
        id: EntityId,
    ) -> Result<&mut IncubationChamber, SoulGardenError> {
        self.chambers
            .get_mut(&id)
            .ok_or(SoulGardenError::EntityNotFound(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::EntityKind;
    use serde_json::json;

    fn spec(name: &str, score: u8, spec: serde_json::Value) -> GerminationSpec {
        GerminationSpec::new(name, EntityKind::DataSchema)
            .with_sovereignty(score)
            .with_spec(spec)
    }

    #[test]
    fn germinate_and_status() {
        let mut garden = SoulGarden::new();
        let entity = garden
            .germinate(spec("alpha", 20, json!({ "key": "v" })))
            .unwrap();
        let s = garden.status(entity.id).unwrap();
        assert_eq!(s.name, "alpha");
        assert_eq!(s.level, ConsciousnessLevel::Seed);
    }

    #[test]
    fn advance_seed_to_sprout() {
        let mut garden = SoulGarden::new();
        let entity = garden
            .germinate(spec("alpha", 20, json!({ "key": "v" })))
            .unwrap();
        let level = garden.advance(entity.id).unwrap();
        assert_eq!(level, ConsciousnessLevel::Sprout);
    }

    #[test]
    fn advance_not_found() {
        let mut garden = SoulGarden::new();
        let fake_id = uuid::Uuid::new_v4();
        assert!(matches!(
            garden.advance(fake_id),
            Err(SoulGardenError::EntityNotFound(_))
        ));
    }

    #[test]
    fn harvest_requires_fruit_level() {
        let mut garden = SoulGarden::new();
        let entity = garden
            .germinate(spec("beta", 50, json!({ "version": "1" })))
            .unwrap();
        let err = garden.harvest(entity.id).unwrap_err();
        assert!(matches!(err, SoulGardenError::NotRipe { .. }));
    }

    #[test]
    fn compost_removes_from_garden() {
        let mut garden = SoulGarden::new();
        let entity = garden
            .germinate(spec("gamma", 20, json!({ "k": "v" })))
            .unwrap();
        let id = entity.id;
        garden.compost(id).unwrap();
        // No longer in registry.
        assert!(garden.status(id).is_none());
        // But tracked in composted_ids.
        assert!(garden.composted_ids().contains(&id));
    }

    #[test]
    fn garden_metrics_live_count() {
        let mut garden = SoulGarden::new();
        garden.germinate(spec("e1", 20, json!({}))).unwrap();
        garden.germinate(spec("e2", 20, json!({}))).unwrap();
        assert_eq!(garden.live_count(), 2);
        let metrics = garden.garden_metrics();
        assert_eq!(metrics.live_entity_count, 2);
    }
}
