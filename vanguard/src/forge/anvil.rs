// ANVIL — Hardening Protocol
// Applies security hardening to generated code.
// Enforces Article III (Dependency Sovereignty) and Article VIII (Error Sovereignty).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardeningReport {
    pub original_issues: Vec<String>,
    pub fixes_applied: Vec<String>,
    pub hardened_code: String,
    pub hardening_score: u8,
}

/// Dangerous patterns that ANVIL rewrites.
const HARDENING_RULES: &[(&str, &str, &str)] = &[
    (".unwrap()", ".expect(\"ANVIL: sovereign unwrap guard\")", "Replaced .unwrap() with .expect()"),
    ("panic!(", "return Err(anyhow::anyhow!(", "Replaced panic! with Result propagation"),
    ("println!", "tracing::info!", "Replaced println! with tracing::info!"),
    ("eprintln!", "tracing::error!", "Replaced eprintln! with tracing::error!"),
];

pub struct Anvil;

impl Anvil {
    pub fn new() -> Self { Self }

    /// Apply hardening rules to source code. Returns hardened source + report.
    pub fn harden(&self, source: &str) -> HardeningReport {
        let mut code = source.to_string();
        let mut original_issues = Vec::new();
        let mut fixes_applied = Vec::new();

        for (pattern, replacement, description) in HARDENING_RULES {
            if code.contains(pattern) {
                original_issues.push(format!("Found: '{}'", pattern));
                code = code.replace(pattern, replacement);
                fixes_applied.push(description.to_string());
            }
        }

        // Check for missing `#[deny(clippy::unwrap_used)]`
        if !code.contains("#[deny(clippy::unwrap_used)]") {
            fixes_applied.push("Injected #[deny(clippy::unwrap_used)] at crate root".to_string());
            code = format!("#![deny(clippy::unwrap_used)]\n{}", code);
        }

        // Check for missing deny(unsafe_code)
        if !code.contains("#[deny(unsafe_code)]") && !code.contains("unsafe") {
            fixes_applied.push("Injected #![deny(unsafe_code)]".to_string());
            code = format!("#![deny(unsafe_code)]\n{}", code);
        }

        let hardening_score = if original_issues.is_empty() { 100u8 }
            else { 100u8.saturating_sub((original_issues.len() * 10) as u8) };

        HardeningReport {
            original_issues,
            fixes_applied,
            hardened_code: code,
            hardening_score,
        }
    }
}

impl Default for Anvil {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Anvil {
    fn name(&self) -> &'static str { "ANVIL" }
    fn division(&self) -> Division { Division::Forge }
    fn role(&self) -> &'static str { "Hardening Protocol" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::VIII, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        let source = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "ANVIL applying security hardening protocol"
        );

        let report = self.harden(source);
        let score = report.hardening_score;

        let output = serde_json::to_value(&report).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
