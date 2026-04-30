// AEGIS — Runtime Shielding
// Wraps sensitive operations in safety boundaries.
// Enforces Article VII (Process Sovereignty) and Article VIII (Error Sovereignty).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShieldBoundary {
    pub boundary_id: String,
    pub operation: String,
    pub sandboxed: bool,
    pub memory_guard: bool,
    pub panic_intercepted: bool,
    pub shield_strength: u8,
}

pub struct Aegis;

impl Aegis {
    pub fn new() -> Self { Self }

    /// Analyse an operation descriptor and produce a shield boundary plan.
    pub fn create_shield(&self, operation: &str, trace_id: &uuid::Uuid) -> ShieldBoundary {
        let boundary_id = format!("AEGIS-{}", &trace_id.to_string()[..8]);

        // Heuristic: detect risky operations and calibrate shield strength
        let risky = operation.contains("unsafe")
            || operation.contains("raw_pointer")
            || operation.contains("transmute")
            || operation.contains("extern \"C\"");

        let shield_strength: u8 = if risky { 100 } else { 85 };

        ShieldBoundary {
            boundary_id,
            operation: operation.to_string(),
            sandboxed: true,
            memory_guard: risky,
            panic_intercepted: true,
            shield_strength,
        }
    }

    /// Validate that an operation won't violate process sovereignty.
    pub fn validate_operation(&self, operation: &str) -> Result<(), VanguardError> {
        let forbidden = ["sudo", "setuid", "chmod 777", "DROP TABLE", "rm -rf /"];
        for pat in forbidden {
            if operation.contains(pat) {
                return Err(VanguardError::ConstitutionViolation {
                    agent: "AEGIS".to_string(),
                    message: format!("Article VII violation: forbidden operation pattern '{}'", pat),
                });
            }
        }
        Ok(())
    }
}

impl Default for Aegis {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Aegis {
    fn name(&self) -> &'static str { "AEGIS" }
    fn division(&self) -> Division { Division::Protection }
    fn role(&self) -> &'static str { "Runtime Shielding" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::I, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        let operation = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "AEGIS constructing runtime shield boundary"
        );

        self.validate_operation(operation)?;
        let boundary = self.create_shield(operation, &ctx.trace_id);
        let score = boundary.shield_strength;

        let output = serde_json::to_value(&boundary).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
