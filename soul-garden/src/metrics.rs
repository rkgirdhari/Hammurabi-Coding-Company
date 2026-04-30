// AUTARCH Sovereign — Soul-Garden Protocol (R5)
// metrics.rs — GardenMetrics: sovereignty score reporting and garden health.
//
// No external metrics sinks. No telemetry. All data stays in RAM (Article II).
// GardenMetrics is computed on-demand from the in-memory registry.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::entity::EntityKind;
use crate::lifecycle::ConsciousnessLevel;

/// Per-entity sovereignty report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySovereigntyReport {
    pub entity_name: String,
    pub sovereignty_score: u8,
    pub level: ConsciousnessLevel,
    pub steps_completed: usize,
}

/// Snapshot of the overall garden health computed over all live entities.
///
/// "Live" means not composted. Composted entities are not included in
/// aggregate scores but are counted in `composted_count`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GardenMetrics {
    /// Total entities ever germinated (including composted).
    pub total_entities: usize,

    /// Entities currently alive (not at Compost level).
    pub live_entity_count: usize,

    /// Entities that have been composted (secure-deleted).
    pub composted_count: usize,

    /// Mean sovereignty score across live entities (0-100, None if garden empty).
    pub mean_sovereignty_score: Option<f64>,

    /// Distribution of live entities across consciousness levels.
    pub level_distribution: HashMap<String, usize>,

    /// Distribution of live entities by EntityKind.
    pub kind_distribution: HashMap<String, usize>,

    /// Count of entities ready for harvest (at Fruit level).
    pub harvestable_count: usize,

    /// Garden sovereignty tier: "Sovereign" | "Hardened" | "Developing" | "Critical".
    pub sovereignty_tier: SovereigntyTier,

    /// Individual sovereignty reports for every live entity.
    pub entity_reports: Vec<EntitySovereigntyReport>,
}

/// Categorical sovereignty tier for the garden as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SovereigntyTier {
    /// Mean score ≥ 85 and no entities below Sapling.
    Sovereign,
    /// Mean score ≥ 60.
    Hardened,
    /// Mean score ≥ 35.
    Developing,
    /// Mean score < 35 or garden is empty.
    Critical,
}

impl std::fmt::Display for SovereigntyTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SovereigntyTier::Sovereign  => write!(f, "Sovereign"),
            SovereigntyTier::Hardened   => write!(f, "Hardened"),
            SovereigntyTier::Developing => write!(f, "Developing"),
            SovereigntyTier::Critical   => write!(f, "Critical"),
        }
    }
}

impl GardenMetrics {
    /// Compute garden metrics from an iterator of entity references.
    pub fn compute<'a>(entities: impl Iterator<Item = &'a crate::entity::Entity>) -> Self {
        let all: Vec<&crate::entity::Entity> = entities.collect();
        let total_entities = all.len();

        let live: Vec<&&crate::entity::Entity> =
            all.iter().filter(|e| !e.is_composted()).collect();
        let composted_count = all.iter().filter(|e| e.is_composted()).count();
        let live_entity_count = live.len();

        // Mean sovereignty score (live entities only).
        let mean_sovereignty_score = if live.is_empty() {
            None
        } else {
            let sum: u64 = live.iter().map(|e| e.sovereignty_score as u64).sum();
            Some(sum as f64 / live.len() as f64)
        };

        // Level distribution.
        let mut level_distribution: HashMap<String, usize> = HashMap::new();
        for e in &live {
            *level_distribution
                .entry(e.level.to_string())
                .or_insert(0) += 1;
        }

        // Kind distribution.
        let mut kind_distribution: HashMap<String, usize> = HashMap::new();
        for e in &live {
            let kind_str = match &e.kind {
                EntityKind::VanguardAgent   => "VanguardAgent",
                EntityKind::BsmCModule      => "BsmCModule",
                EntityKind::AiModel         => "AiModel",
                EntityKind::ApiEndpoint     => "ApiEndpoint",
                EntityKind::DataSchema      => "DataSchema",
                EntityKind::ProtocolHandler => "ProtocolHandler",
            };
            *kind_distribution.entry(kind_str.to_string()).or_insert(0) += 1;
        }

        let harvestable_count = live
            .iter()
            .filter(|e| e.level == ConsciousnessLevel::Fruit)
            .count();

        // Sovereignty tier.
        let sovereignty_tier = compute_tier(&live, mean_sovereignty_score);

        // Per-entity reports.
        let entity_reports = live
            .iter()
            .map(|e| EntitySovereigntyReport {
                entity_name: e.name.clone(),
                sovereignty_score: e.sovereignty_score,
                level: e.level.clone(),
                steps_completed: e.steps_completed(),
            })
            .collect();

        GardenMetrics {
            total_entities,
            live_entity_count,
            composted_count,
            mean_sovereignty_score,
            level_distribution,
            kind_distribution,
            harvestable_count,
            sovereignty_tier,
            entity_reports,
        }
    }
}

fn compute_tier(
    live: &[&&crate::entity::Entity],
    mean_score: Option<f64>,
) -> SovereigntyTier {
    let Some(mean) = mean_score else {
        return SovereigntyTier::Critical;
    };

    if mean >= 85.0
        && live.iter().all(|e| e.level >= ConsciousnessLevel::Sapling)
    {
        SovereigntyTier::Sovereign
    } else if mean >= 60.0 {
        SovereigntyTier::Hardened
    } else if mean >= 35.0 {
        SovereigntyTier::Developing
    } else {
        SovereigntyTier::Critical
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn make_entity(score: u8, level: ConsciousnessLevel) -> crate::entity::Entity {
        let mut e = crate::entity::Entity::new_seed(
            "test".into(),
            crate::entity::EntityKind::DataSchema,
            score,
            json!({}),
            vec![],
        );
        e.level = level;
        e
    }

    #[test]
    fn empty_garden_is_critical() {
        let metrics = GardenMetrics::compute(std::iter::empty());
        assert_eq!(metrics.sovereignty_tier, SovereigntyTier::Critical);
        assert!(metrics.mean_sovereignty_score.is_none());
    }

    #[test]
    fn high_score_sapling_is_sovereign() {
        let e = make_entity(90, ConsciousnessLevel::Sapling);
        let metrics = GardenMetrics::compute(std::iter::once(&e));
        assert_eq!(metrics.sovereignty_tier, SovereigntyTier::Sovereign);
    }

    #[test]
    fn composted_entities_not_counted_in_live() {
        let mut e = make_entity(90, ConsciousnessLevel::Sapling);
        e.level = ConsciousnessLevel::Compost;
        let metrics = GardenMetrics::compute(std::iter::once(&e));
        assert_eq!(metrics.live_entity_count, 0);
        assert_eq!(metrics.composted_count, 1);
    }

    #[test]
    fn harvestable_count() {
        let e1 = make_entity(90, ConsciousnessLevel::Fruit);
        let e2 = make_entity(80, ConsciousnessLevel::Bloom);
        let entities = [e1, e2];
        let metrics = GardenMetrics::compute(entities.iter());
        assert_eq!(metrics.harvestable_count, 1);
    }
}
