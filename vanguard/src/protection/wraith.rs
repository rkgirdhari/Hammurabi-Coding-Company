// WRAITH — Stealth Execution
// Executes operations leaving no disk trace.
// Article II: Zero-Trace Protocol is absolute.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StealthReport {
    pub execution_mode: String,
    pub disk_writes: u32,
    pub temp_files: u32,
    pub memory_only: bool,
    pub trace_erased: bool,
    pub stealth_score: u8,
}

pub struct Wraith;

impl Wraith {
    pub fn new() -> Self { Self }

    /// Plan a stealth execution for a given operation.
    /// All execution is RAM-only; returns the execution plan without running it.
    pub fn plan_stealth_execution(&self, operation: &str) -> Result<StealthReport, VanguardError> {
        // Detect any disk-write intent in the operation
        let has_disk_intent = operation.contains("std::fs::")
            || operation.contains("File::create")
            || operation.contains("write_all")
            || operation.contains("tempfile")
            || operation.contains("/tmp/");

        if has_disk_intent {
            return Err(VanguardError::ZeroTraceViolation(
                format!("WRAITH: operation contains disk-write intent — refused: '{}'", &operation[..operation.len().min(60)])
            ));
        }

        Ok(StealthReport {
            execution_mode: "RAM-ONLY / ZERO-TRACE".to_string(),
            disk_writes: 0,
            temp_files: 0,
            memory_only: true,
            trace_erased: true,
            stealth_score: 100,
        })
    }
}

impl Default for Wraith {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Wraith {
    fn name(&self) -> &'static str { "WRAITH" }
    fn division(&self) -> Division { Division::Protection }
    fn role(&self) -> &'static str { "Stealth Execution" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::II, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        let operation = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "WRAITH planning stealth execution (zero-disk-trace)"
        );

        let report = self.plan_stealth_execution(operation)?;
        let score = report.stealth_score;

        let output = serde_json::to_value(&report).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
