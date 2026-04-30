// AUTARCH Sovereign — Soul-Garden Protocol (R5)
// entity.rs — Entity struct, EntityKind, EntityId
//
// Zero-Trace: entities live exclusively in RAM. No disk persistence outside
// of krypt-db (Article II). Zeroize is applied at compost time (compost.rs).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroize;

use crate::lifecycle::ConsciousnessLevel;

/// Opaque identifier for a garden entity — UUID v4, RAM-only.
pub type EntityId = Uuid;

/// The fundamental category of a digital construct being incubated.
///
/// Each kind carries distinct validation rules during lifecycle advancement
/// (see `lifecycle.rs`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntityKind {
    /// A Vanguard autonomous agent capable of executing tasks.
    VanguardAgent,
    /// A BSM-C compiled module (byte-code sovereign module).
    BsmCModule,
    /// An AI model or inference endpoint hosted within AUTARCH.
    AiModel,
    /// An API endpoint served through the Nine Gates framework.
    ApiEndpoint,
    /// A data schema definition used across Accordion-BE.
    DataSchema,
    /// A protocol handler binding external or internal communication.
    ProtocolHandler,
}

impl std::fmt::Display for EntityKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EntityKind::VanguardAgent  => write!(f, "VanguardAgent"),
            EntityKind::BsmCModule     => write!(f, "BsmCModule"),
            EntityKind::AiModel        => write!(f, "AiModel"),
            EntityKind::ApiEndpoint    => write!(f, "ApiEndpoint"),
            EntityKind::DataSchema     => write!(f, "DataSchema"),
            EntityKind::ProtocolHandler => write!(f, "ProtocolHandler"),
        }
    }
}

/// A digital construct incubating inside the Soul-Garden.
///
/// # Memory Safety
/// `spec_raw` holds the entity's configuration as a raw JSON byte vector so
/// that it can be zeroized on compost. The `spec` field is the parsed view.
/// Cloning does NOT reset `spec_raw`; zeroization is the responsibility of
/// [`crate::compost::CompostProtocol`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    /// Unique stable identifier (UUID v4).
    pub id: EntityId,

    /// Human-readable name for this entity.
    pub name: String,

    /// Category of digital construct.
    pub kind: EntityKind,

    /// Current consciousness level in the incubation lifecycle.
    pub level: ConsciousnessLevel,

    /// Sovereignty score 0-100. Drives advancement gate requirements.
    /// 100 = fully sovereign (zero external deps, no telemetry, signed).
    pub sovereignty_score: u8,

    /// UTC timestamp of first germination.
    pub genesis_timestamp: DateTime<Utc>,

    /// BSM-C spec, agent config, or arbitrary structured metadata.
    pub spec: serde_json::Value,

    /// Raw spec bytes kept for secure zeroization at compost time.
    #[serde(skip)]
    pub(crate) spec_raw: Vec<u8>,

    /// Parent entities this entity was derived from (lineage chain).
    pub lineage: Vec<EntityId>,

    /// Audit log of level transitions: (from, to, timestamp).
    pub transition_log: Vec<LevelTransition>,
}

/// A single recorded lifecycle transition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelTransition {
    pub from: ConsciousnessLevel,
    pub to: ConsciousnessLevel,
    pub timestamp: DateTime<Utc>,
    pub triggered_by: String,
}

impl Entity {
    /// Create a new entity at the SEED level.
    pub(crate) fn new_seed(
        name: String,
        kind: EntityKind,
        sovereignty_score: u8,
        spec: serde_json::Value,
        lineage: Vec<EntityId>,
    ) -> Self {
        let spec_raw = spec.to_string().into_bytes();
        Self {
            id: Uuid::new_v4(),
            name,
            kind,
            level: ConsciousnessLevel::Seed,
            sovereignty_score: sovereignty_score.min(100),
            genesis_timestamp: Utc::now(),
            spec,
            spec_raw,
            lineage,
            transition_log: Vec::new(),
        }
    }

    /// Record a level transition into the entity's audit log.
    pub(crate) fn record_transition(
        &mut self,
        from: ConsciousnessLevel,
        to: ConsciousnessLevel,
        triggered_by: impl Into<String>,
    ) {
        self.transition_log.push(LevelTransition {
            from,
            to,
            timestamp: Utc::now(),
            triggered_by: triggered_by.into(),
        });
    }

    /// Whether this entity has been fully composted.
    pub fn is_composted(&self) -> bool {
        self.level == ConsciousnessLevel::Compost
    }

    /// Returns the number of lifecycle steps this entity has completed.
    pub fn steps_completed(&self) -> usize {
        self.transition_log.len()
    }
}

/// Zeroize the sensitive raw spec bytes. Called by CompostProtocol.
/// Does NOT implement the full `Zeroize` trait on Entity because we want
/// targeted zeroization, not a blanket impl that would wipe the struct
/// before we can log it.
impl Entity {
    pub(crate) fn zeroize_spec(&mut self) {
        self.spec_raw.zeroize();
        // Overwrite the parsed JSON value with a sentinel so any accidental
        // reference after compost returns clearly invalid data.
        self.spec = serde_json::Value::Null;
    }
}
