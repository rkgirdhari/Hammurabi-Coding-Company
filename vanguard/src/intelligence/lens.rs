// LENS — Context Focus Filter
// Division 5 — Intelligence Corps
//
// LENS sharpens the effective context by filtering out noise from a raw
// intent string. It narrows a broad developer request to the sovereign
// "focal namespace" — the most specific AUTARCH module / domain that
// should own this task.
//
// Output: a `LensFocus` struct naming the focal module + a cleaned intent.
// Zero-Trace: no state persisted. RAM-only (Article II).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LensFocus {
    /// The focal AUTARCH crate / module (e.g. "krypt-db", "origami-fe").
    pub focal_module: String,
    /// The narrowed intent string — stop-words and noise removed.
    pub focused_intent: String,
    /// Key terms extracted from the intent (at most 5).
    pub key_terms: Vec<String>,
    /// Focus clarity: how well the intent maps to one focal point (0–100).
    pub focus_score: u8,
    /// Whether this intent spans multiple modules (requires multi-agent dispatch).
    pub multi_module: bool,
}

/// Module keyword table: (keyword, canonical module name, score bonus)
const MODULE_KEYWORDS: &[(&str, &str, u8)] = &[
    ("krypt",       "krypt-db",      25),
    ("encrypt",     "krypt-db",      20),
    ("decrypt",     "krypt-db",      20),
    ("storage",     "krypt-db",      15),
    ("database",    "krypt-db",      15),
    ("tauri",       "origami-fe",    25),
    ("frontend",    "origami-fe",    20),
    ("desktop",     "origami-fe",    20),
    ("ui",          "origami-fe",    15),
    ("axum",        "accordion-be",  25),
    ("backend",     "accordion-be",  20),
    ("api",         "accordion-be",  15),
    ("server",      "accordion-be",  15),
    ("crucible",    "crucible",      25),
    ("nine gates",  "crucible",      25),
    ("validate",    "crucible",      15),
    ("genesis",     "genesis",       25),
    ("sign",        "genesis",       20),
    ("merkle",      "genesis",       20),
    ("venice",      "ramgenie",      25),
    ("intent",      "ramgenie",      20),
    ("llm",         "ramgenie",      20),
    ("ai",          "ramgenie",      15),
    ("highway",     "highway",       25),
    ("route",       "highway",       15),
    ("vanguard",    "vanguard",      20),
    ("agent",       "vanguard",      15),
    ("sdbp",        "sdbp",          25),
    ("settlement",  "sdbp",          20),
    ("monitor",     "monitor",       20),
    ("trace",       "monitor",       15),
    ("forge",       "forge",         25),
    ("compile",     "forge",         20),
    ("adhdai",      "adhdai",        25),
    ("burst",       "adhdai",        20),
    ("soul",        "soul-garden",   25),
    ("garden",      "soul-garden",   20),
    ("child model", "soul-garden",   25),
];

/// Common noise words to strip from intent
const NOISE_WORDS: &[&str] = &[
    "a", "an", "the", "and", "or", "for", "in", "on", "at", "to",
    "of", "is", "that", "this", "with", "from", "by", "be", "it",
    "me", "we", "please", "can", "you", "i", "my",
];

pub struct Lens;

impl Lens {
    pub fn new() -> Self { Self }

    /// Focus the context onto the most relevant AUTARCH module.
    pub fn focus(&self, intent: &str) -> LensFocus {
        let lower = intent.to_lowercase();

        // Score each module
        let mut scores: std::collections::HashMap<&str, u8> = std::collections::HashMap::new();
        for (kw, module, bonus) in MODULE_KEYWORDS {
            if lower.contains(kw) {
                *scores.entry(module).or_insert(0) += bonus;
            }
        }

        // Find the top module
        let focal_module = scores.iter()
            .max_by_key(|(_, &score)| score)
            .map(|(&m, _)| m.to_string())
            .unwrap_or_else(|| "autarch-core".to_string());

        let multi_module = scores.len() > 1
            && scores.values().filter(|&&s| s >= 15).count() >= 2;

        let focus_score: u8 = scores.get(focal_module.as_str())
            .copied()
            .unwrap_or(20)
            .min(100);

        // Build focused intent (remove noise words)
        let focused_intent = lower
            .split_whitespace()
            .filter(|w| !NOISE_WORDS.contains(w))
            .collect::<Vec<_>>()
            .join(" ");

        // Key terms = non-noise words from focused intent, max 5
        let key_terms: Vec<String> = focused_intent
            .split_whitespace()
            .filter(|w| w.len() >= 4)
            .take(5)
            .map(|w| w.to_string())
            .collect();

        LensFocus {
            focal_module,
            focused_intent,
            key_terms,
            focus_score,
            multi_module,
        }
    }
}

impl Default for Lens {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Lens {
    fn name(&self) -> &'static str { "LENS" }
    fn division(&self) -> Division { Division::Intelligence }
    fn role(&self) -> &'static str { "Context Focus Filter" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::I, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "LENS focusing context"
        );

        let focus = self.focus(&ctx.intent);
        let score = focus.focus_score;

        let output = serde_json::to_value(&focus).map_err(|e| {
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
    fn focuses_krypt_intent() {
        let lens = Lens::new();
        let f = lens.focus("build an encrypted krypt-db vault for user secrets");
        assert_eq!(f.focal_module, "krypt-db");
        assert!(f.focus_score > 0);
    }

    #[test]
    fn multi_module_detected() {
        let lens = Lens::new();
        let f = lens.focus("create a tauri frontend with axum backend and krypt-db storage");
        assert!(f.multi_module);
    }

    #[test]
    fn noise_removed() {
        let lens = Lens::new();
        let f = lens.focus("please build me a krypt database");
        assert!(!f.focused_intent.contains(" me "));
    }

    #[test]
    fn key_terms_max_five() {
        let lens = Lens::new();
        let f = lens.focus("create validate sign forge compile generate translate encrypt decrypt sovereign");
        assert!(f.key_terms.len() <= 5);
    }
}
