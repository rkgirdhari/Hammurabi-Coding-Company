// AUTARCH Sovereign — Soul-Garden Protocol (R5)
// germination.rs — GerminationSpec: structured intent for creating a new entity.
//
// A GerminationSpec is the "seed packet" — it carries enough information to
// instantiate an Entity at the SEED level. The spec itself is validated
// before the Entity is created, so no malformed intent enters the garden.

use serde::{Deserialize, Serialize};

use crate::entity::{Entity, EntityId, EntityKind};
use crate::error::SoulGardenError;

/// The structured intent required to germinate (create) a new entity.
///
/// Builders should use [`GerminationSpec::builder`] for a fluent API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GerminationSpec {
    /// Human-readable name for the entity (must be non-empty, ≤ 128 chars).
    pub name: String,

    /// Category of digital construct being incubated.
    pub kind: EntityKind,

    /// Initial sovereignty score for this entity (0-100).
    /// Defaults to 0 if not supplied; must be set before advancing past Sprout.
    pub initial_sovereignty_score: u8,

    /// BSM-C spec, agent configuration, or structured metadata.
    /// May be `serde_json::Value::Null` at Seed; must be populated to advance.
    pub spec: serde_json::Value,

    /// Parent entities this entity derives from (empty for genesis entities).
    pub lineage: Vec<EntityId>,

    /// Optional human-readable description of the germination intent.
    pub description: Option<String>,
}

impl GerminationSpec {
    /// Create a minimal GerminationSpec.
    pub fn new(name: impl Into<String>, kind: EntityKind) -> Self {
        Self {
            name: name.into(),
            kind,
            initial_sovereignty_score: 0,
            spec: serde_json::Value::Null,
            lineage: Vec::new(),
            description: None,
        }
    }

    /// Fluent builder: set the initial sovereignty score.
    pub fn with_sovereignty(mut self, score: u8) -> Self {
        self.initial_sovereignty_score = score.min(100);
        self
    }

    /// Fluent builder: attach a structured spec.
    pub fn with_spec(mut self, spec: serde_json::Value) -> Self {
        self.spec = spec;
        self
    }

    /// Fluent builder: attach parent lineage.
    pub fn with_lineage(mut self, lineage: Vec<EntityId>) -> Self {
        self.lineage = lineage;
        self
    }

    /// Fluent builder: attach a human description.
    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Validate the spec and produce an [`Entity`] at [`ConsciousnessLevel::Seed`].
    ///
    /// Validation rules enforced here:
    /// - `name` must be non-empty and ≤ 128 characters.
    /// - `initial_sovereignty_score` must be ≤ 100.
    /// - The spec, if provided, must be serialisable (already guaranteed by type).
    pub(crate) fn germinate(self) -> Result<Entity, SoulGardenError> {
        // Validate name.
        let name = self.name.trim().to_owned();
        if name.is_empty() {
            return Err(SoulGardenError::GerminationFailed {
                name: self.name,
                reason: "entity name must not be empty".into(),
            });
        }
        if name.len() > 128 {
            return Err(SoulGardenError::GerminationFailed {
                name: self.name,
                reason: format!(
                    "entity name exceeds 128 characters (got {})",
                    name.len()
                ),
            });
        }

        // Score bounds — already clamped by with_sovereignty(), but double-check
        // in case the struct was built manually.
        if self.initial_sovereignty_score > 100 {
            return Err(SoulGardenError::GerminationFailed {
                name,
                reason: format!(
                    "sovereignty score {} exceeds maximum of 100",
                    self.initial_sovereignty_score
                ),
            });
        }

        // Build the seed entity.
        let entity = Entity::new_seed(
            name,
            self.kind,
            self.initial_sovereignty_score,
            self.spec,
            self.lineage,
        );

        tracing::info!(
            entity_id = %entity.id,
            entity_name = %entity.name,
            kind = %entity.kind,
            "soul-garden: germinated new Seed entity"
        );

        Ok(entity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn germinate_minimal() {
        let spec = GerminationSpec::new("test-agent", EntityKind::VanguardAgent);
        let entity = spec.germinate().unwrap();
        assert_eq!(entity.name, "test-agent");
        assert_eq!(entity.sovereignty_score, 0);
    }

    #[test]
    fn germinate_empty_name_fails() {
        let spec = GerminationSpec::new("   ", EntityKind::BsmCModule);
        assert!(spec.germinate().is_err());
    }

    #[test]
    fn germinate_name_too_long_fails() {
        let long_name = "x".repeat(129);
        let spec = GerminationSpec::new(long_name, EntityKind::DataSchema);
        assert!(spec.germinate().is_err());
    }

    #[test]
    fn germinate_with_spec_and_lineage() {
        let parent_id = uuid::Uuid::new_v4();
        let spec = GerminationSpec::new("child-module", EntityKind::BsmCModule)
            .with_sovereignty(60)
            .with_spec(json!({ "version": "1.0", "entrypoint": "main" }))
            .with_lineage(vec![parent_id])
            .with_description("BSM-C child module");
        let entity = spec.germinate().unwrap();
        assert_eq!(entity.sovereignty_score, 60);
        assert_eq!(entity.lineage.len(), 1);
        assert_eq!(entity.lineage[0], parent_id);
    }
}
