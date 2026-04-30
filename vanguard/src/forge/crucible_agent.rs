// CRUCIBLE — Validation Chamber
// Runs Nine Gates validation on generated modules.
// Each gate maps to a Constitution Article check.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateResult {
    pub gate: u8,
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NineGatesReport {
    pub gates_passed: u8,
    pub gates_failed: u8,
    pub results: Vec<GateResult>,
    pub overall_passed: bool,
    pub validation_score: u8,
}

pub struct CrucibleAgent;

impl CrucibleAgent {
    pub fn new() -> Self { Self }

    /// Run all Nine Gates against the provided code/spec.
    pub fn run_nine_gates(&self, code: &str) -> NineGatesReport {
        let gates: Vec<(u8, &str, bool, &str)> = vec![
            (1, "Data Sovereignty",
             !code.contains("external_db") && !code.contains("cloud_sync"),
             "No external data routing"),
            (2, "Zero-Trace Protocol",
             !code.contains("localStorage") && !code.contains("sessionStorage") && !code.contains("tempfile"),
             "No persistent storage usage"),
            (3, "Dependency Sovereignty",
             !code.contains("npm") && !code.contains("pip install"),
             "No unauthorised package managers"),
            (4, "Compilation Integrity",
             !code.contains("panic!") || code.contains("// SAFE: panic"),
             "panic! absent or documented"),
            (5, "Hardware Key Sovereignty",
             !code.contains("AKIA") && !code.contains("sk-") && !code.contains("ghp_"),
             "No hardcoded credentials"),
            (6, "Interface Sovereignty",
             !code.contains("document.write") && !code.contains("innerHTML ="),
             "No raw DOM injection"),
            (7, "Process Sovereignty",
             !code.contains("sudo") && !code.contains("setuid"),
             "No privilege escalation"),
            (8, "Error Sovereignty",
             !code.contains(".unwrap()") && !code.contains("panic!("),
             "Proper error propagation"),
            (9, "Release Sovereignty",
             !code.contains("--skip-validation") && !code.contains("--allow-dirty"),
             "No release bypass flags"),
        ];

        let mut results = Vec::new();
        let mut gates_failed: u8 = 0;

        for (gate, name, passed, detail) in gates {
            if !passed { gates_failed += 1; }
            results.push(GateResult {
                gate,
                name: name.to_string(),
                passed,
                detail: detail.to_string(),
            });
        }

        let gates_passed = 9 - gates_failed;
        let validation_score = (gates_passed as u16 * 100 / 9) as u8;

        NineGatesReport {
            gates_passed,
            gates_failed,
            results,
            overall_passed: gates_failed == 0,
            validation_score,
        }
    }
}

impl Default for CrucibleAgent {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for CrucibleAgent {
    fn name(&self) -> &'static str { "CRUCIBLE" }
    fn division(&self) -> Division { Division::Forge }
    fn role(&self) -> &'static str { "Validation Chamber" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::IV, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        let code = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "CRUCIBLE running Nine Gates validation"
        );

        let report = self.run_nine_gates(code);

        if !report.overall_passed {
            warn!(
                trace_id = %ctx.trace_id,
                gates_failed = report.gates_failed,
                "CRUCIBLE: Nine Gates validation failed"
            );

            // Surface the first failed gate as a specific error
            if let Some(failed) = report.results.iter().find(|r| !r.passed) {
                return Err(VanguardError::NineGatesFailed {
                    gate: failed.gate,
                    message: failed.name.clone(),
                });
            }
        }

        let score = report.validation_score;
        let output = serde_json::to_value(&report).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
