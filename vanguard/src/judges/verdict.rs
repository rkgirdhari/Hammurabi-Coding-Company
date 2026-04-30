// VERDICT — #3 Judge of Constitutional Compliance
// Validates against all 9 Constitution Articles.
// Returns a per-article compliance report.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleResult {
    pub article: String,
    pub compliant: bool,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstitutionalReport {
    pub fully_compliant: bool,
    pub articles_checked: usize,
    pub violations: usize,
    pub results: Vec<ArticleResult>,
    pub overall_score: u8,
}

pub struct Verdict;

impl Verdict {
    pub fn new() -> Self { Self }

    /// Validate a code/spec fragment against all 9 Articles.
    pub fn validate(&self, payload: &str) -> ConstitutionalReport {
        let checks: Vec<(&str, bool, &str)> = vec![
            (
                "I (Data Sovereignty)",
                !payload.contains("external_db") && !payload.contains("cloud_upload"),
                "No external data routing detected",
            ),
            (
                "II (Zero-Trace Protocol)",
                !payload.contains("localStorage") && !payload.contains("sessionStorage"),
                "No persistent browser/disk storage API usage",
            ),
            (
                "III (Dependency Sovereignty)",
                !payload.contains("npm install") && !payload.contains("pip install"),
                "No unauthorised package manager invocations",
            ),
            (
                "IV (Compilation Integrity)",
                !payload.contains("unsafe {") || payload.contains("// SAFE:"),
                "Unsafe blocks require documented justification",
            ),
            (
                "V (Hardware Key Sovereignty)",
                !payload.contains("AKIA") && !payload.contains("sk-") && !payload.contains("ghp_"),
                "No hardcoded secrets detected",
            ),
            (
                "VI (Interface Sovereignty)",
                !payload.contains("document.write") && !payload.contains("innerHTML"),
                "No raw DOM injection patterns",
            ),
            (
                "VII (Process Sovereignty)",
                !payload.contains("sudo ") && !payload.contains("chmod 777"),
                "No privilege escalation patterns",
            ),
            (
                "VIII (Error Sovereignty)",
                !payload.contains("panic!(") && !payload.contains("unwrap()"),
                "No panic!/unwrap() in production paths",
            ),
            (
                "IX (Release Sovereignty)",
                !payload.contains("--allow-dirty") && !payload.contains("--skip-validation"),
                "No release bypass flags detected",
            ),
        ];

        let mut results = Vec::new();
        let mut violations = 0usize;

        for (article, compliant, note) in checks {
            if !compliant { violations += 1; }
            results.push(ArticleResult {
                article: article.to_string(),
                compliant,
                note: note.to_string(),
            });
        }

        let articles_checked = results.len();
        let overall_score = (((articles_checked - violations) * 100) / articles_checked) as u8;

        ConstitutionalReport {
            fully_compliant: violations == 0,
            articles_checked,
            violations,
            results,
            overall_score,
        }
    }
}

impl Default for Verdict {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Verdict {
    fn name(&self) -> &'static str { "VERDICT" }
    fn division(&self) -> Division { Division::Judges }
    fn role(&self) -> &'static str { "Judge of Constitutional Compliance" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        // Enforce Article I before any processing
        enforce(Article::I, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        let payload = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "VERDICT running full constitutional validation"
        );

        let report = self.validate(payload);
        let score = report.overall_score;

        let output = serde_json::to_value(&report).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
