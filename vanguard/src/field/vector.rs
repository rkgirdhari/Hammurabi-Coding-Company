// VECTOR — Sovereign Routing Direction
// Division 6 — Field Operators
//
// VECTOR computes directional routing vectors for intent streams.
// Given an intent, it emits a prioritised list of (agent, weight)
// pairs that form an execution path through the Vanguard.
//
// This differs from NEXUS (which picks one route) — VECTOR provides
// a full weighted execution plan for multi-step tasks.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorStep {
    pub step: u8,
    pub agent: String,
    pub division: String,
    pub weight: u8,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionVector {
    pub intent_summary: String,
    pub steps: Vec<VectorStep>,
    pub total_weight: u16,
    pub sovereign: bool,
    pub bsm_marker: String,
}

/// Pipeline templates: (trigger, [(agent, division, weight, rationale)])
const PIPELINE_TEMPLATES: &[(&str, &[(&str, &str, u8, &str)])] = &[
    ("full build", &[
        ("PRISM",    "Intelligence", 90, "Decompose intent"),
        ("NEXUS",    "Intelligence", 85, "Route to primary agent"),
        ("FORGE",    "Forge",        90, "Generate workspace"),
        ("CRUCIBLE", "Forge",        95, "Nine Gates validation"),
        ("ANVIL",    "Forge",        80, "Harden artifact"),
    ]),
    ("validate", &[
        ("RECON",    "Field",        85, "Scan for violations"),
        ("CRUCIBLE", "Forge",        95, "Nine Gates validation"),
        ("BEACON",   "Field",        75, "Health check post-validation"),
    ]),
    ("encrypt", &[
        ("CIPHER",   "Intelligence", 95, "Encrypt sensitive payload"),
        ("AEGIS",    "Protection",   80, "API-level protection"),
    ]),
    ("deploy", &[
        ("ANVIL",    "Forge",        90, "Harden for deployment"),
        ("CRUCIBLE", "Forge",        95, "Nine Gates pre-deploy"),
        ("HERALD",   "Field",        70, "Notify deployment event"),
    ]),
];

pub struct Vector;

impl Vector {
    pub fn new() -> Self { Self }

    pub fn compute(&self, intent: &str) -> ExecutionVector {
        let lower = intent.to_lowercase();

        // Find matching template
        let steps: Vec<VectorStep> = PIPELINE_TEMPLATES
            .iter()
            .find(|(trigger, _)| lower.contains(trigger))
            .map(|(_, steps)| {
                steps.iter().enumerate().map(|(i, (agent, div, weight, rationale))| VectorStep {
                    step: i as u8 + 1,
                    agent: agent.to_string(),
                    division: div.to_string(),
                    weight: *weight,
                    rationale: rationale.to_string(),
                }).collect()
            })
            .unwrap_or_else(|| {
                // Default minimal vector
                vec![
                    VectorStep { step: 1, agent: "ORACLE".to_string(), division: "Intelligence".to_string(), weight: 50, rationale: "Intent prediction default".to_string() },
                    VectorStep { step: 2, agent: "NEXUS".to_string(),  division: "Intelligence".to_string(), weight: 60, rationale: "Route to correct agent".to_string() },
                ]
            });

        let total_weight: u16 = steps.iter().map(|s| s.weight as u16).sum();
        let intent_summary = intent.chars().take(60).collect::<String>();
        let bsm_marker = format!("BSM-CODE:vector:compute:{}", steps.len());

        ExecutionVector { intent_summary, steps, total_weight, sovereign: true, bsm_marker }
    }
}

impl Default for Vector { fn default() -> Self { Self::new() } }

#[async_trait]
impl VanguardAgent for Vector {
    fn name(&self) -> &'static str { "VECTOR" }
    fn division(&self) -> Division { Division::Field }
    fn role(&self) -> &'static str { "Sovereign Routing Direction" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::IV, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(trace_id = %ctx.trace_id, agent = self.name(), "VECTOR computing execution vector");

        let vec = self.compute(&ctx.intent);
        let score = (vec.total_weight / vec.steps.len().max(1) as u16).min(100) as u8;

        let output = serde_json::to_value(&vec).map_err(|e| VanguardError::SerializationError(e.to_string()))?;
        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_build_vector_has_five_steps() {
        let v = Vector::new();
        let ev = v.compute("full build sovereign workspace");
        assert_eq!(ev.steps.len(), 5);
    }

    #[test]
    fn validate_vector_has_crucible() {
        let v = Vector::new();
        let ev = v.compute("validate this workspace");
        assert!(ev.steps.iter().any(|s| s.agent == "CRUCIBLE"));
    }

    #[test]
    fn unknown_intent_gets_default() {
        let v = Vector::new();
        let ev = v.compute("xyz unknown abc");
        assert!(ev.steps.len() >= 2);
    }
}
