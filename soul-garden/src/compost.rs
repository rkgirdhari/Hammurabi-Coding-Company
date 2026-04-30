// AUTARCH Sovereign — Soul-Garden Protocol (R5)
// compost.rs — CompostProtocol: secure entity destruction with zeroization.
//
// Article II (Zero-Trace): entity memory must be overwritten before release.
// Article V  (Agent Governance): composted entities are logged then forgotten.
//
// CompostProtocol is a ZST — it carries no state and all methods are
// associated functions. This guarantees no accidental retention of entity data.
//
// All zeroization is performed through safe Rust using zeroize::Zeroize on
// Vec<u8> buffers. No unsafe blocks are required.

use zeroize::Zeroize;

use crate::entity::{Entity, EntityId};
use crate::error::SoulGardenError;
use crate::lifecycle::ConsciousnessLevel;

/// Performs the secure destruction of an [`Entity`].
///
/// The protocol runs in three phases:
/// 1. **Mark** — set the entity's level to `Compost`.
/// 2. **Zeroize** — overwrite sensitive data fields in RAM.
/// 3. **Audit** — emit a structured tracing event for the audit log.
///
/// After `execute()` returns `Ok(())` the entity struct still exists in the
/// caller's memory but all sensitive fields are zeroed. The caller (garden.rs)
/// is responsible for dropping it from the registry.
pub struct CompostProtocol;

impl CompostProtocol {
    /// Execute the compost protocol on `entity` in-place.
    ///
    /// # Errors
    /// Returns [`SoulGardenError::EntityComposted`] if the entity is already
    /// composted (idempotent guard — prevents double-zeroize).
    pub fn execute(entity: &mut Entity) -> Result<(), SoulGardenError> {
        if entity.is_composted() {
            return Err(SoulGardenError::EntityComposted(entity.id));
        }

        let id: EntityId = entity.id;
        let name = entity.name.clone();
        let previous_level = entity.level.clone();

        // ── Phase 1: Mark ──────────────────────────────────────────────────
        entity.record_transition(
            previous_level.clone(),
            ConsciousnessLevel::Compost,
            "CompostProtocol::execute",
        );
        entity.level = ConsciousnessLevel::Compost;

        // ── Phase 2: Zeroize sensitive fields ─────────────────────────────
        // Wipe the raw spec bytes (zeroes the actual spec content).
        entity.zeroize_spec();

        // Zeroize the name: replace with sentinel, then zeroize the old bytes
        // by swapping through a temporary Vec<u8>.
        {
            // Convert the name string into its raw bytes, zeroize them, then
            // reassign the field to the sentinel value. This approach is fully
            // safe — we work with an intermediate owned Vec<u8>.
            let mut name_bytes: Vec<u8> = std::mem::replace(
                &mut entity.name,
                String::from("<composted>"),
            )
            .into_bytes();
            name_bytes.zeroize();
            // name_bytes drops here, zeroed.
        }

        // Wipe lineage UUIDs. Convert each UUID to a byte array, zeroize,
        // then replace. UUIDs are fixed-size [u8; 16].
        for parent_id in entity.lineage.iter_mut() {
            let mut bytes: Vec<u8> = parent_id.as_bytes().to_vec();
            bytes.zeroize();
            // We cannot create a zeroed Uuid from a zeroed array directly,
            // so replace with the nil UUID (all zeros) as the zeroized form.
            *parent_id = uuid::Uuid::nil();
        }
        entity.lineage.clear();

        // ── Phase 3: Audit ────────────────────────────────────────────────
        tracing::info!(
            entity_id   = %id,
            entity_name = %name,
            from_level  = %previous_level,
            "soul-garden: entity composted — memory zeroized (Article II)"
        );

        Ok(())
    }

    /// Returns `true` if `entity` has been composted.
    pub fn is_composted(entity: &Entity) -> bool {
        entity.is_composted()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn seed_entity() -> Entity {
        Entity::new_seed(
            "test-entity".into(),
            crate::entity::EntityKind::VanguardAgent,
            50,
            json!({ "secret": "sensitive-data", "version": "1.0" }),
            vec![],
        )
    }

    #[test]
    fn compost_marks_entity() {
        let mut e = seed_entity();
        assert!(!e.is_composted());
        CompostProtocol::execute(&mut e).unwrap();
        assert!(e.is_composted());
    }

    #[test]
    fn compost_zeroizes_spec() {
        let mut e = seed_entity();
        CompostProtocol::execute(&mut e).unwrap();
        // spec should be null after compost
        assert!(e.spec.is_null());
        // spec_raw should be all zeros
        assert!(e.spec_raw.iter().all(|&b| b == 0));
    }

    #[test]
    fn compost_zeroizes_name() {
        let mut e = seed_entity();
        CompostProtocol::execute(&mut e).unwrap();
        assert_eq!(e.name, "<composted>");
    }

    #[test]
    fn double_compost_is_error() {
        let mut e = seed_entity();
        CompostProtocol::execute(&mut e).unwrap();
        let result = CompostProtocol::execute(&mut e);
        assert!(matches!(result, Err(SoulGardenError::EntityComposted(_))));
    }

    #[test]
    fn compost_records_transition() {
        let mut e = seed_entity();
        CompostProtocol::execute(&mut e).unwrap();
        let last = e.transition_log.last().unwrap();
        assert_eq!(last.to, ConsciousnessLevel::Compost);
    }
}
