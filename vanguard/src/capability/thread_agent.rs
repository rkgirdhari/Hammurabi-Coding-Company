// THREAD — Intent-to-Spec Translator
// Translates raw developer intent into structured BSM-C specifications.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BsmCSpec {
    pub version: &'static str,
    pub module_name: String,
    pub intent_summary: String,
    pub domain: String,
    pub operations: Vec<String>,
    pub dependencies: Vec<String>,
    pub sovereignty_constraints: Vec<String>,
    pub raw_intent: String,
}

pub struct ThreadAgent;

impl ThreadAgent {
    pub fn new() -> Self { Self }

    /// Translate raw intent text into a BSM-C spec structure.
    pub fn translate(&self, intent: &str) -> BsmCSpec {
        let words: Vec<&str> = intent.split_whitespace().collect();

        // Infer module name: first noun-like capitalised word or fallback
        let module_name = words.iter()
            .find(|w| w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false))
            .map(|w| w.to_lowercase().replace(|c: char| !c.is_alphanumeric(), "_"))
            .unwrap_or_else(|| "sovereign_module".to_string());

        // Infer domain from keywords
        let domain = if intent.contains("database") || intent.contains("storage") {
            "persistence"
        } else if intent.contains("api") || intent.contains("http") {
            "interface"
        } else if intent.contains("auth") || intent.contains("key") {
            "security"
        } else if intent.contains("forge") || intent.contains("generat") {
            "fabrication"
        } else {
            "general"
        }.to_string();

        // Extract verb-like operations
        let op_verbs = ["create", "update", "delete", "fetch", "validate", "generate", "scan", "route"];
        let operations: Vec<String> = op_verbs.iter()
            .filter(|v| intent.to_lowercase().contains(**v))
            .map(|v| v.to_string())
            .collect();

        let sovereignty_constraints = vec![
            "RAM-only: no disk writes".to_string(),
            "Zero-Trace: no telemetry or logging of user data".to_string(),
            "Article I: all data remains sovereign".to_string(),
            "Article VIII: all errors propagated as Result<T, E>".to_string(),
        ];

        BsmCSpec {
            version: "BSM-C/4.0",
            module_name,
            intent_summary: intent.chars().take(100).collect(),
            domain,
            operations: if operations.is_empty() {
                vec!["invoke".to_string()]
            } else {
                operations
            },
            dependencies: vec!["serde".to_string(), "thiserror".to_string()],
            sovereignty_constraints,
            raw_intent: intent.to_string(),
        }
    }
}

impl Default for ThreadAgent {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for ThreadAgent {
    fn name(&self) -> &'static str { "THREAD" }
    fn division(&self) -> Division { Division::Capability }
    fn role(&self) -> &'static str { "Intent-to-Spec Translator" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::I, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "THREAD translating intent to BSM-C spec"
        );

        let spec = self.translate(&ctx.intent);

        let output = serde_json::to_value(&spec).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
