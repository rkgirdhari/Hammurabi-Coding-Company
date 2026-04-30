// LOOM — Pattern Weaving Engine
// Identifies and applies code patterns from a RAM-resident pattern library.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub id: &'static str,
    pub name: &'static str,
    pub trigger: &'static str,
    pub template: &'static str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternMatch {
    pub pattern_id: String,
    pub pattern_name: String,
    pub applied_template: String,
    pub confidence: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoomResult {
    pub matches: Vec<PatternMatch>,
    pub woven_output: String,
}

/// Built-in sovereign code patterns.
const PATTERNS: &[Pattern] = &[
    Pattern {
        id: "REPO-001",
        name: "Repository Pattern",
        trigger: "repository",
        template: "pub trait Repository<T> { async fn find_by_id(&self, id: Uuid) -> Result<Option<T>, Error>; }",
    },
    Pattern {
        id: "CQRS-001",
        name: "CQRS Command",
        trigger: "command",
        template: "#[derive(Debug, Serialize, Deserialize)] pub struct Command { pub id: Uuid, pub payload: serde_json::Value, }",
    },
    Pattern {
        id: "ERR-001",
        name: "Sovereign Error",
        trigger: "error",
        template: "#[derive(thiserror::Error, Debug)] pub enum DomainError { #[error(\"{0}\")] Domain(String), }",
    },
    Pattern {
        id: "AGENT-001",
        name: "Sovereign Agent Pattern",
        trigger: "agent",
        template: "pub struct MyAgent; #[async_trait] impl VanguardAgent for MyAgent { fn name(&self) -> &'static str { \"MY_AGENT\" } }",
    },
    Pattern {
        id: "RAM-001",
        name: "RAM-Only Store",
        trigger: "store",
        template: "pub struct RamStore<T>(std::sync::RwLock<std::collections::HashMap<Uuid, T>>);",
    },
];

pub struct Loom;

impl Loom {
    pub fn new() -> Self { Self }

    /// Identify patterns in the intent and apply templates.
    pub fn weave_patterns(&self, intent: &str) -> LoomResult {
        let intent_lower = intent.to_lowercase();
        let mut matches = Vec::new();

        for pattern in PATTERNS {
            if intent_lower.contains(pattern.trigger) {
                matches.push(PatternMatch {
                    pattern_id: pattern.id.to_string(),
                    pattern_name: pattern.name.to_string(),
                    applied_template: pattern.template.to_string(),
                    confidence: 85,
                });
            }
        }

        let woven_output = if matches.is_empty() {
            "// LOOM: No matching patterns found. Intent requires manual specification.".to_string()
        } else {
            matches.iter()
                .map(|m| format!("// Pattern: {}\n{}", m.pattern_name, m.applied_template))
                .collect::<Vec<_>>()
                .join("\n\n")
        };

        LoomResult { matches, woven_output }
    }
}

impl Default for Loom {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Loom {
    fn name(&self) -> &'static str { "LOOM" }
    fn division(&self) -> Division { Division::Capability }
    fn role(&self) -> &'static str { "Pattern Weaving Engine" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::III, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "LOOM weaving code patterns"
        );

        let result = self.weave_patterns(&ctx.intent);
        let score = if result.matches.is_empty() { 70u8 } else { 95u8 };

        let output = serde_json::to_value(&result).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
