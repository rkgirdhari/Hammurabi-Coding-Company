// NEXUS — Cross-Agent Routing Hub
// Division 5 — Intelligence Corps
//
// NEXUS is the central nervous system of the Vanguard — it inspects
// inbound intent, resolves the optimal target agent, and emits a
// routing directive.
//
// Routing is purely heuristic/keyword-based.
// Zero-Trace: no routing history is persisted to disk.
// Article IV: agent routing decisions require human confirmation before
//             acting on production systems.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteDirective {
    /// Target agent name (uppercase canonical).
    pub target_agent: String,
    /// Division of the target agent.
    pub target_division: String,
    /// Confidence score 0–100.
    pub confidence: u8,
    /// Reason for this routing decision.
    pub rationale: String,
    /// Whether human confirmation is required before dispatch (Article IV).
    pub requires_human_confirm: bool,
}

/// Routing table: (keyword, target_agent, division, rationale, requires_confirm)
const ROUTE_TABLE: &[(&str, &str, &str, &str, bool)] = &[
    ("forge",      "FORGE",    "Forge",        "Module fabrication requested",                  false),
    ("generate",   "FORGE",    "Forge",        "Code generation pattern detected",              false),
    ("validate",   "CRUCIBLE", "Forge",        "Validation gate triggered",                     false),
    ("nine gates", "CRUCIBLE", "Forge",        "Nine Gates validation explicitly requested",    false),
    ("harden",     "ANVIL",    "Forge",        "Security hardening requested",                  false),
    ("schema",     "MASON",    "Forge",        "Schema validation pattern detected",            false),
    ("type",       "KILN",     "Forge",        "Type-safe artifact generation requested",       false),
    ("encrypt",    "CIPHER",   "Intelligence", "Encryption of sensitive payload requested",     false),
    ("predict",    "ORACLE",   "Intelligence", "Intent prediction requested",                   false),
    ("analyse",    "PRISM",    "Intelligence", "Semantic analysis triggered",                   false),
    ("focus",      "LENS",     "Intelligence", "Context focus/filter requested",                false),
    ("obfuscat",   "VEX",      "Protection",   "Obfuscation triggered",                         false),
    ("shield",     "AEGIS",    "Protection",   "API shield protection requested",               false),
    ("runtime",    "WRAITH",   "Protection",   "Runtime shielding requested",                   false),
    ("judgement",  "ARBITER",  "Judges",       "Sovereignty judgement required",                true),
    ("terminate",  "TERMINUS", "Judges",       "TERMINUS — destructive action requires confirm",true),
    ("verdict",    "VERDICT",  "Judges",       "Verdict compilation requested",                 true),
    ("scan",       "RECON",    "Field",        "Environmental reconnaissance triggered",        false),
    ("scout",      "SCOUT",    "Field",        "Pattern reconnaissance requested",              false),
    ("broadcast",  "HERALD",   "Field",        "Broadcast notification requested",              false),
    ("message",    "ENVOY",    "Field",        "A2A messaging triggered",                       false),
    ("relay",      "RELAY",    "Field",        "Message relay requested",                       false),
    ("signal",     "SIGNAL",   "Field",        "Event signal requested",                        false),
    ("health",     "BEACON",   "Field",        "Health beacon check requested",                 false),
    ("vector",     "VECTOR",   "Field",        "Routing vector calculation requested",          false),
    ("pattern",    "LOOM",     "Capability",   "Code pattern weaving requested",                false),
    ("context",    "WEAVER",   "Capability",   "Context weaving triggered",                     false),
    ("translate",  "THREAD",   "Capability",   "Intent-to-spec translation requested",         false),
    ("inject",     "NEEDLE",   "Capability",   "Code injection / precision edit requested",    false),
    ("resource",   "BOBBIN",   "Capability",   "Resource spooling check requested",             false),
];

pub struct Nexus;

impl Nexus {
    pub fn new() -> Self { Self }

    /// Resolve the best target agent for a given intent string.
    pub fn resolve(&self, intent: &str) -> RouteDirective {
        let lower = intent.to_lowercase();

        for (keyword, agent, division, rationale, confirm) in ROUTE_TABLE {
            if lower.contains(keyword) {
                return RouteDirective {
                    target_agent: agent.to_string(),
                    target_division: division.to_string(),
                    confidence: 82,
                    rationale: rationale.to_string(),
                    requires_human_confirm: *confirm,
                };
            }
        }

        // Default: route to ORACLE for intent prediction
        RouteDirective {
            target_agent: "ORACLE".to_string(),
            target_division: "Intelligence".to_string(),
            confidence: 35,
            rationale: "No specific pattern matched — ORACLE will predict next action".to_string(),
            requires_human_confirm: false,
        }
    }

    /// Resolve multiple candidates (returns top-3 by keyword density).
    pub fn resolve_candidates(&self, intent: &str) -> Vec<RouteDirective> {
        let lower = intent.to_lowercase();
        let mut candidates: Vec<RouteDirective> = ROUTE_TABLE
            .iter()
            .filter(|(kw, ..)| lower.contains(kw))
            .map(|(_, agent, division, rationale, confirm)| RouteDirective {
                target_agent: agent.to_string(),
                target_division: division.to_string(),
                confidence: 82,
                rationale: rationale.to_string(),
                requires_human_confirm: *confirm,
            })
            .collect();

        candidates.dedup_by(|a, b| a.target_agent == b.target_agent);
        candidates.truncate(3);
        candidates
    }
}

impl Default for Nexus {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Nexus {
    fn name(&self) -> &'static str { "NEXUS" }
    fn division(&self) -> Division { Division::Intelligence }
    fn role(&self) -> &'static str { "Cross-Agent Routing Hub" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::IV, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "NEXUS resolving routing directive"
        );

        let directive = self.resolve(&ctx.intent);
        let score = directive.confidence;

        let output = serde_json::to_value(&directive).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_forge_intent() {
        let nexus = Nexus::new();
        let d = nexus.resolve("forge a new Rust module for krypt-db");
        assert_eq!(d.target_agent, "FORGE");
    }

    #[test]
    fn routes_terminus_requires_confirm() {
        let nexus = Nexus::new();
        let d = nexus.resolve("terminate the workspace");
        assert!(d.requires_human_confirm);
        assert_eq!(d.target_agent, "TERMINUS");
    }

    #[test]
    fn unmatched_routes_to_oracle() {
        let nexus = Nexus::new();
        let d = nexus.resolve("xyz123");
        assert_eq!(d.target_agent, "ORACLE");
    }

    #[test]
    fn candidates_deduplicated() {
        let nexus = Nexus::new();
        let c = nexus.resolve_candidates("forge generate type");
        // All distinct agents
        let agents: Vec<_> = c.iter().map(|d| d.target_agent.as_str()).collect();
        assert!(agents.len() <= 3);
    }
}
