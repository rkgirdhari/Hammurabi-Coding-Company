// PRISM — Semantic Decomposition Agent
// Division 5 — Intelligence Corps
//
// PRISM decomposes a complex intent string into structured semantic facets:
// entities, actions, constraints, sovereignty markers.
//
// Output is a PrismAnalysis struct that Forge / Weaver can use to
// generate precise BSM-C specs without ambiguity.
//
// Zero-Trace: no intent text is written to disk.
// Article I: all decomposed output belongs to the developer.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticFacet {
    /// Facet type (entity/action/constraint/sovereignty).
    pub facet_type: String,
    /// Extracted term.
    pub term: String,
    /// Importance weight 0–100.
    pub weight: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrismAnalysis {
    /// Identified domain (e.g. "storage", "api", "ui", "ai").
    pub domain: String,
    /// All extracted semantic facets.
    pub facets: Vec<SemanticFacet>,
    /// Sovereignty markers detected (zero_trace, zero_cloud, etc.).
    pub sovereignty_markers: Vec<String>,
    /// Suggested BSM-C namespace derived from analysis.
    pub suggested_namespace: String,
    /// Clarity score 0–100 (how well-formed the intent was).
    pub clarity_score: u8,
}

/// Domain keyword → domain name
const DOMAIN_MAP: &[(&str, &str)] = &[
    ("storage", "storage"), ("krypt",  "storage"), ("database", "storage"), ("db", "storage"),
    ("encrypt", "security"), ("cipher", "security"), ("sign", "security"),
    ("api",     "api"), ("server", "api"), ("axum", "api"), ("backend", "api"),
    ("ui",      "ui"), ("tauri",  "ui"), ("desktop", "ui"), ("frontend", "ui"),
    ("ai",      "ai"), ("llm",    "ai"), ("venice",  "ai"), ("model",   "ai"),
    ("agent",   "agent"), ("vanguard", "agent"),
];

/// Action keywords
const ACTION_KEYWORDS: &[&str] = &[
    "create", "build", "generate", "compile", "validate", "sign",
    "encrypt", "decrypt", "forge", "deploy", "scan", "route", "relay",
];

/// Constraint keywords
const CONSTRAINT_KEYWORDS: &[&str] = &[
    "offline", "local", "sovereign", "ram-only", "no-cloud", "zero-trace",
    "encrypted", "signed", "verified", "deterministic",
];

/// Sovereignty markers
const SOVEREIGNTY_KEYWORDS: &[(&str, &str)] = &[
    ("zero_trace",  "zero-trace"),
    ("zero_cloud",  "cloud"),
    ("zero_cost",   "one-time"),
    ("sovereign",   "sovereign"),
    ("krypt",       "krypt"),
    ("genesis",     "genesis"),
];

pub struct Prism;

impl Prism {
    pub fn new() -> Self { Self }

    /// Decompose an intent string into a `PrismAnalysis`.
    pub fn analyse(&self, intent: &str) -> PrismAnalysis {
        let lower = intent.to_lowercase();
        let words: Vec<&str> = lower.split_whitespace().collect();

        // Detect domain
        let domain = DOMAIN_MAP.iter()
            .find(|(kw, _)| lower.contains(kw))
            .map(|(_, d)| d.to_string())
            .unwrap_or_else(|| "general".to_string());

        let mut facets = Vec::new();

        // Extract entities (nouns/concepts not in action/constraint sets)
        for word in &words {
            let clean = word.trim_matches(|c: char| !c.is_alphanumeric());
            if clean.len() >= 3 && !ACTION_KEYWORDS.contains(&clean) && !CONSTRAINT_KEYWORDS.contains(&clean) {
                facets.push(SemanticFacet {
                    facet_type: "entity".to_string(),
                    term: clean.to_string(),
                    weight: 60,
                });
            }
        }

        // Extract actions
        for &kw in ACTION_KEYWORDS {
            if lower.contains(kw) {
                facets.push(SemanticFacet {
                    facet_type: "action".to_string(),
                    term: kw.to_string(),
                    weight: 80,
                });
            }
        }

        // Extract constraints
        for &kw in CONSTRAINT_KEYWORDS {
            if lower.contains(kw) {
                facets.push(SemanticFacet {
                    facet_type: "constraint".to_string(),
                    term: kw.to_string(),
                    weight: 90,
                });
            }
        }

        // Extract sovereignty markers
        let mut sovereignty_markers = Vec::new();
        for &(marker, kw) in SOVEREIGNTY_KEYWORDS {
            if lower.contains(kw) {
                sovereignty_markers.push(marker.to_string());
            }
        }

        // Deduplicate facets by term
        facets.dedup_by(|a, b| a.term == b.term);

        // Clarity score: penalty for very short/long or vague intents
        let word_count = words.len();
        let clarity_score: u8 = match word_count {
            0..=2  => 20,
            3..=6  => 55,
            7..=20 => 85,
            _      => 70,
        };

        let suggested_namespace = format!("autarch.{domain}");

        PrismAnalysis {
            domain,
            facets,
            sovereignty_markers,
            suggested_namespace,
            clarity_score,
        }
    }
}

impl Default for Prism {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Prism {
    fn name(&self) -> &'static str { "PRISM" }
    fn division(&self) -> Division { Division::Intelligence }
    fn role(&self) -> &'static str { "Semantic Intent Decomposition" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::I, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "PRISM decomposing intent into semantic facets"
        );

        let analysis = self.analyse(&ctx.intent);
        let score = analysis.clarity_score;

        let output = serde_json::to_value(&analysis).map_err(|e| {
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
    fn detects_storage_domain() {
        let p = Prism::new();
        let a = p.analyse("build a krypt-db encrypted storage backend");
        assert_eq!(a.domain, "storage");
    }

    #[test]
    fn detects_sovereignty_markers() {
        let p = Prism::new();
        let a = p.analyse("sovereign zero-trace encrypted offline krypt vault");
        assert!(a.sovereignty_markers.contains(&"zero_trace".to_string()));
        assert!(a.sovereignty_markers.contains(&"sovereign".to_string()));
    }

    #[test]
    fn action_facets_extracted() {
        let p = Prism::new();
        let a = p.analyse("create and validate a sovereign Rust module");
        let actions: Vec<_> = a.facets.iter().filter(|f| f.facet_type == "action").collect();
        assert!(!actions.is_empty());
    }

    #[test]
    fn short_intent_low_clarity() {
        let p = Prism::new();
        let a = p.analyse("build it");
        assert!(a.clarity_score < 60);
    }

    #[test]
    fn medium_intent_high_clarity() {
        let p = Prism::new();
        let a = p.analyse("create a sovereign encrypted krypt-db storage vault for user data");
        assert!(a.clarity_score >= 80);
    }
}
