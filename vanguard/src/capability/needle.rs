// NEEDLE — Precision Injection
// Injects specific code modifications with surgical precision.
// Operates on in-memory source representations only.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InjectionSpec {
    /// The anchor line — injection occurs immediately after this.
    pub anchor: String,
    /// Code fragment to inject.
    pub fragment: String,
    /// Inject before or after the anchor.
    pub position: InjectionPosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InjectionPosition {
    Before,
    After,
    Replace,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InjectionResult {
    pub injections_applied: usize,
    pub modified_source: String,
    pub anchors_found: Vec<String>,
}

pub struct Needle;

impl Needle {
    pub fn new() -> Self { Self }

    /// Perform surgical injection on source code.
    pub fn inject(&self, source: &str, specs: &[InjectionSpec]) -> InjectionResult {
        let mut result = source.to_string();
        let mut injections_applied = 0;
        let mut anchors_found = Vec::new();

        for spec in specs {
            if result.contains(&spec.anchor) {
                anchors_found.push(spec.anchor.clone());
                result = match spec.position {
                    InjectionPosition::Before => {
                        result.replace(
                            &spec.anchor,
                            &format!("{}\n{}", spec.fragment, spec.anchor),
                        )
                    }
                    InjectionPosition::After => {
                        result.replace(
                            &spec.anchor,
                            &format!("{}\n{}", spec.anchor, spec.fragment),
                        )
                    }
                    InjectionPosition::Replace => {
                        result.replace(&spec.anchor, &spec.fragment)
                    }
                };
                injections_applied += 1;
            }
        }

        InjectionResult {
            injections_applied,
            modified_source: result,
            anchors_found,
        }
    }
}

impl Default for Needle {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Needle {
    fn name(&self) -> &'static str { "NEEDLE" }
    fn division(&self) -> Division { Division::Capability }
    fn role(&self) -> &'static str { "Precision Injection" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::IV, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "NEEDLE performing precision code injection"
        );

        let source = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);

        // Parse injection spec from metadata or use a sovereignty annotation injection
        let default_spec = InjectionSpec {
            anchor: "pub fn".to_string(),
            fragment: "// NEEDLE: sovereign injection point".to_string(),
            position: InjectionPosition::Before,
        };

        let specs: Vec<InjectionSpec> = ctx.metadata.get("injection_specs")
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_else(|| vec![default_spec]);

        let result = self.inject(source, &specs);
        let score = if result.injections_applied > 0 { 95u8 } else { 70u8 };

        let output = serde_json::to_value(&result).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
