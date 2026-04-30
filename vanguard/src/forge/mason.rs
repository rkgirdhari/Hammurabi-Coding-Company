// MASON — Structural Assembly
// Assembles generated modules into workspace structure.
// Produces an assembly plan in RAM; no actual disk I/O in this agent.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyPlan {
    pub crate_name: String,
    pub modules: Vec<ModulePlacement>,
    pub cargo_toml_additions: Vec<String>,
    pub estimated_loc: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModulePlacement {
    pub module_name: String,
    pub path: String,
    pub public: bool,
    pub re_exported: bool,
}

pub struct Mason;

impl Mason {
    pub fn new() -> Self { Self }

    /// Build a structural assembly plan from a list of module names.
    pub fn assemble(&self, crate_name: &str, module_names: &[&str]) -> AssemblyPlan {
        let modules = module_names
            .iter()
            .map(|name| ModulePlacement {
                module_name: name.to_string(),
                path: format!("src/{}.rs", name),
                public: true,
                re_exported: true,
            })
            .collect::<Vec<_>>();

        let cargo_toml_additions = vec![
            format!("[package]"),
            format!("name = \"{}\"", crate_name),
            format!("version = \"4.0.0\""),
            format!("edition = \"2021\""),
        ];

        let estimated_loc = modules.len() * 120; // rough per-module estimate

        AssemblyPlan {
            crate_name: crate_name.to_string(),
            modules,
            cargo_toml_additions,
            estimated_loc,
        }
    }
}

impl Default for Mason {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Mason {
    fn name(&self) -> &'static str { "MASON" }
    fn division(&self) -> Division { Division::Forge }
    fn role(&self) -> &'static str { "Structural Assembly" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::IV, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "MASON assembling workspace structure"
        );

        // Parse intent: "crate_name: module1, module2, ..."
        let (crate_name, modules) = parse_assembly_intent(&ctx.intent);
        let module_refs: Vec<&str> = modules.iter().map(|s| s.as_str()).collect();

        let plan = self.assemble(&crate_name, &module_refs);

        let output = serde_json::to_value(&plan).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}

fn parse_assembly_intent(intent: &str) -> (String, Vec<String>) {
    let mut parts = intent.splitn(2, ':');
    let crate_name = parts.next().unwrap_or("unnamed_crate").trim().to_string();
    let modules = parts
        .next()
        .unwrap_or("")
        .split(',')
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty())
        .collect();
    (crate_name, modules)
}
