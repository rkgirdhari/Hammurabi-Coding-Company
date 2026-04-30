// AUTARCH Sovereign — Soul-Garden Protocol (R5)
// incubation.rs — IncubationChamber: manages active growth of a single entity.
//
// The IncubationChamber wraps one entity and provides the focused environment
// for lifecycle advancement. It is the per-entity analog of the SoulGarden
// (which manages the registry of all entities).
//
// Zero-Trace: the chamber holds the entity in RAM only.

use crate::compost::CompostProtocol;
use crate::entity::{Entity, EntityId};
use crate::error::SoulGardenError;
use crate::lifecycle::{validate_advancement, ConsciousnessLevel};

/// An active incubation context for a single entity.
///
/// The chamber holds ownership of the entity during its growth period.
/// Once the entity reaches `Fruit` or is composted it can be extracted
/// from the chamber.
#[derive(Debug)]
pub struct IncubationChamber {
    entity: Entity,
}

impl IncubationChamber {
    /// Wrap an existing entity in a new chamber.
    pub(crate) fn new(entity: Entity) -> Self {
        Self { entity }
    }

    /// Borrow the entity immutably.
    pub fn entity(&self) -> &Entity {
        &self.entity
    }

    /// Borrow the entity mutably (used by SoulGarden to update score, etc.).
    pub(crate) fn entity_mut(&mut self) -> &mut Entity {
        &mut self.entity
    }

    /// The entity's unique ID.
    pub fn id(&self) -> EntityId {
        self.entity.id
    }

    /// Attempt to advance the entity to the next consciousness level.
    ///
    /// Internally runs the validation gate for the target level. If the gate
    /// passes, the entity's level is updated and a transition is logged.
    ///
    /// # Returns
    /// The new [`ConsciousnessLevel`] after advancement.
    ///
    /// # Errors
    /// - [`SoulGardenError::AlreadyAtMaxLevel`] if entity is at `Fruit`.
    /// - [`SoulGardenError::EntityComposted`] if entity is already composted.
    /// - [`SoulGardenError::ValidationGateFailed`] / [`SoulGardenError::InsufficientSovereignty`]
    ///   if the gate rejects advancement.
    pub fn advance(&mut self) -> Result<ConsciousnessLevel, SoulGardenError> {
        let current = self.entity.level.clone();

        // Determine target level.
        let target = current.next_active().ok_or_else(|| {
            if self.entity.is_composted() {
                SoulGardenError::EntityComposted(self.entity.id)
            } else {
                SoulGardenError::AlreadyAtMaxLevel {
                    id: self.entity.id,
                    level: current.clone(),
                }
            }
        })?;

        // Run the constitutional validation gate.
        validate_advancement(&self.entity, target.clone())?;

        // Gate passed — transition the entity.
        self.entity
            .record_transition(current, target.clone(), "IncubationChamber::advance");
        self.entity.level = target.clone();

        tracing::debug!(
            entity_id = %self.entity.id,
            entity_name = %self.entity.name,
            level = %target,
            "soul-garden: entity advanced to new consciousness level"
        );

        Ok(target)
    }

    /// Update the sovereignty score of the incubating entity.
    ///
    /// Clamps to [0, 100]. Returns the new score.
    pub fn set_sovereignty_score(&mut self, score: u8) -> u8 {
        self.entity.sovereignty_score = score.min(100);
        self.entity.sovereignty_score
    }

    /// Increase the sovereignty score by `delta` (saturating at 100).
    pub fn raise_sovereignty(&mut self, delta: u8) -> u8 {
        self.entity.sovereignty_score =
            self.entity.sovereignty_score.saturating_add(delta).min(100);
        self.entity.sovereignty_score
    }

    /// Decrease the sovereignty score by `delta` (saturating at 0).
    pub fn lower_sovereignty(&mut self, delta: u8) -> u8 {
        self.entity.sovereignty_score =
            self.entity.sovereignty_score.saturating_sub(delta);
        self.entity.sovereignty_score
    }

    /// Apply the compost protocol to the entity in this chamber.
    ///
    /// After this call the entity is marked as composted and its sensitive
    /// fields are zeroized. The chamber can then be dropped.
    pub fn compost(&mut self) -> Result<(), SoulGardenError> {
        CompostProtocol::execute(&mut self.entity)
    }

    /// Consume the chamber, returning the entity.
    ///
    /// Used by `SoulGarden::harvest` to extract a `Fruit`-level entity.
    pub(crate) fn into_entity(self) -> Entity {
        self.entity
    }

    /// Returns `true` if the entity has been composted.
    pub fn is_composted(&self) -> bool {
        self.entity.is_composted()
    }

    /// Returns `true` if the entity is ready for harvest (at `Fruit` level).
    pub fn is_harvestable(&self) -> bool {
        self.entity.level == ConsciousnessLevel::Fruit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn make_chamber(score: u8, spec: serde_json::Value) -> IncubationChamber {
        let entity = Entity::new_seed(
            "test-entity".into(),
            crate::entity::EntityKind::DataSchema,
            score,
            spec,
            vec![],
        );
        IncubationChamber::new(entity)
    }

    #[test]
    fn advance_seed_to_sprout() {
        // Score ≥ 10 and spec non-null required for Sprout.
        let mut chamber = make_chamber(15, json!({ "key": "value" }));
        let level = chamber.advance().unwrap();
        assert_eq!(level, ConsciousnessLevel::Sprout);
    }

    #[test]
    fn advance_fails_with_low_score() {
        let mut chamber = make_chamber(5, json!({ "key": "value" }));
        // Score < 10 → should fail at Sprout gate.
        let err = chamber.advance().unwrap_err();
        assert!(matches!(err, SoulGardenError::InsufficientSovereignty { .. }));
    }

    #[test]
    fn advance_fruit_returns_already_at_max() {
        let entity = Entity::new_seed(
            "ripe".into(),
            crate::entity::EntityKind::DataSchema,
            90,
            json!({}),
            vec![],
        );
        let mut chamber = IncubationChamber::new(entity);
        chamber.entity_mut().level = ConsciousnessLevel::Fruit;
        let err = chamber.advance().unwrap_err();
        assert!(matches!(err, SoulGardenError::AlreadyAtMaxLevel { .. }));
    }

    #[test]
    fn sovereignty_score_clamped() {
        let mut chamber = make_chamber(50, json!({}));
        chamber.set_sovereignty_score(200);
        assert_eq!(chamber.entity().sovereignty_score, 100);
    }

    #[test]
    fn raise_and_lower_sovereignty() {
        let mut chamber = make_chamber(50, json!({}));
        chamber.raise_sovereignty(60); // → 100
        assert_eq!(chamber.entity().sovereignty_score, 100);
        chamber.lower_sovereignty(30);
        assert_eq!(chamber.entity().sovereignty_score, 70);
    }

    #[test]
    fn compost_chamber_entity() {
        let mut chamber = make_chamber(50, json!({ "data": "secret" }));
        chamber.compost().unwrap();
        assert!(chamber.is_composted());
        // double compost → error
        assert!(chamber.compost().is_err());
    }
}
