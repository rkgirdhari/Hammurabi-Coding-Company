#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// AUTARCH Sovereign — The Thirty Vanguard Agents
// Zero-Trace Protocol active. RAM-only. No telemetry. No disk writes.
// Constitutional enforcement via constitution::enforce() on every agent invoke.

pub mod error;
pub mod registry;

pub mod identity;
pub mod core;
pub mod intent;

pub mod judges;
pub mod protection;
pub mod forge;
pub mod capability;
pub mod intelligence;
pub mod field;

pub use error::VanguardError;
pub use registry::AgentRegistry;
pub use identity::{AgentId, AgentPersonhood};
pub use core::{AgentRuntime, AgentRuntimeTable, AgentState};
pub use intent::{IntentPriority, IntentQueue, IntentResolver, IntentVector};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ---------------------------------------------------------------------------
// Core Types
// ---------------------------------------------------------------------------

/// The six operational divisions of the Vanguard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Division {
    /// Judges — code sovereignty judgement
    Judges,
    /// Protection Ring — runtime shielding
    Protection,
    /// Forge Division — module fabrication
    Forge,
    /// Capability Cluster — context & pattern weaving
    Capability,
    /// Intelligence Corps — predictive & semantic
    Intelligence,
    /// Field Operators — execution & communication
    Field,
}

impl std::fmt::Display for Division {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Division::Judges => write!(f, "Judges"),
            Division::Protection => write!(f, "Protection"),
            Division::Forge => write!(f, "Forge"),
            Division::Capability => write!(f, "Capability"),
            Division::Intelligence => write!(f, "Intelligence"),
            Division::Field => write!(f, "Field"),
        }
    }
}

/// Sovereignty status returned by every agent's `sovereignty_check()`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SovereigntyStatus {
    /// Agent is fully sovereign and constitutionally compliant.
    Sovereign,
    /// Agent has detected a compromise condition; inner string names the cause.
    Compromised(String),
    /// Agent is quarantined and must not process requests.
    Quarantined,
}

/// Inbound context passed to every agent invocation.
/// Carried in RAM only — never persisted to disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentContext {
    /// Unique trace ID for this invocation chain (RAM-only, ephemeral).
    pub trace_id: Uuid,
    /// Sovereign namespace (e.g. "autarch.forge", "autarch.field").
    pub namespace: String,
    /// Raw developer intent as a string.
    pub intent: String,
    /// Optional BSM-C specification payload.
    pub bsm_c_spec: Option<String>,
    /// Identifier of the calling agent or subsystem.
    pub caller_id: String,
    /// Arbitrary key-value metadata (RAM-only).
    pub metadata: std::collections::HashMap<String, String>,
}

impl AgentContext {
    pub fn new(namespace: impl Into<String>, intent: impl Into<String>, caller_id: impl Into<String>) -> Self {
        Self {
            trace_id: Uuid::new_v4(),
            namespace: namespace.into(),
            intent: intent.into(),
            bsm_c_spec: None,
            caller_id: caller_id.into(),
            metadata: std::collections::HashMap::new(),
        }
    }

    pub fn with_spec(mut self, spec: impl Into<String>) -> Self {
        self.bsm_c_spec = Some(spec.into());
        self
    }

    pub fn with_meta(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
}

/// Output produced by a Vanguard agent invocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    /// Name of the responding agent.
    pub agent_name: String,
    /// Structured output payload.
    pub output: serde_json::Value,
    /// Sovereignty score 0-100 (100 = fully sovereign).
    pub sovereignty_score: u8,
    /// Echo of the inbound trace ID.
    pub trace_id: Uuid,
    /// ISO-8601 timestamp of response (in-memory only).
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl AgentResponse {
    pub fn new(
        agent_name: impl Into<String>,
        output: serde_json::Value,
        sovereignty_score: u8,
        trace_id: Uuid,
    ) -> Self {
        Self {
            agent_name: agent_name.into(),
            output,
            sovereignty_score,
            trace_id,
            timestamp: chrono::Utc::now(),
        }
    }

    /// Convenience: sovereign response with score 100.
    pub fn sovereign(agent_name: impl Into<String>, output: serde_json::Value, trace_id: Uuid) -> Self {
        Self::new(agent_name, output, 100, trace_id)
    }
}

// ---------------------------------------------------------------------------
// VanguardAgent Trait
// ---------------------------------------------------------------------------

#[async_trait]
pub trait VanguardAgent: Send + Sync {
    /// Canonical uppercase name (e.g. "ARBITER", "NEXUS").
    fn name(&self) -> &'static str;

    /// Division this agent belongs to.
    fn division(&self) -> Division;

    /// Human-readable role description.
    fn role(&self) -> &'static str;

    /// Invoke the agent with a given context. Returns structured response.
    /// Must never panic — propagate all errors as VanguardError.
    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError>;

    /// Check agent's own sovereignty status. Called before every invoke.
    fn sovereignty_check(&self) -> SovereigntyStatus;
}

// ---------------------------------------------------------------------------
// Re-exports for downstream crates
// ---------------------------------------------------------------------------
pub use constitution::Article;
pub use constitution::enforce;
