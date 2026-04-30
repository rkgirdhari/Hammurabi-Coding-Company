// FORGE — Module Fabrication
// BSM-C Marker: forge.fabricate()
//
// Generates new sovereign Rust modules from BSM-C specs.
//
// Venice AI path (qwen-2.5-coder-32b):
//   - Routes through autarch_core::venice::VeniceClient (BridgeTierGate + TERMINUS scan)
//   - Falls back to structural template on Venice unavailability — no error propagated
//
// Disk write path (WRITE: true + OUTPUT_DIR: <path> in spec):
//   - Writes <module_name>.rs to disk
//   - Computes SHA-3-256 of content at write time
//   - Returns ForgeManifest (tamper-evident provenance record)
//
// RAM-only path (no WRITE directive):
//   - Returns FabricatedModule — no disk I/O (Zero-Trace, Article II)
//
// Spec hash: SHA-3-256(spec UTF-8 bytes) — BSM-C v7.0.0, NIST FIPS 202.
// Article IV.4 — BSM-C output must include provenance marker.
// Article VIII  — no panics; all errors return VanguardError.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use tracing::{info, warn};

use autarch_core::venice::VeniceClient;
use forge_lib::{ForgeManifest, ManifestEntry};

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

const FORGE_SYSTEM_PROMPT: &str = "\
You are FORGE, a sovereign Rust code synthesizer for AUTARCH OS (BSM-C v7.0.0). \
Generate a complete, compilable Rust module from the given BSM-C spec. \
Rules: no `unsafe`, no `std::process::exit`, no network calls in the generated module, \
include serde derives, implement Zero-Trace protocol (RAM-only state), \
add `#[allow(dead_code)]` on all structs. \
Output ONLY the raw Rust source code with no markdown fences.";

// ── Output types ──────────────────────────────────────────────────────────────

/// RAM-resident fabrication result — returned when no WRITE directive is set.
/// Zero-Trace: nothing has been written to disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FabricatedModule {
    pub module_name: String,
    pub source_code: String,
    pub dependencies: Vec<String>,
    pub sovereignty_annotations: Vec<String>,
    /// SHA-3-256(spec UTF-8 bytes) — provenance assertion (NIST FIPS 202).
    pub bsm_c_spec_hash: String,
}

// ── ForgeAgent ────────────────────────────────────────────────────────────────

pub struct ForgeAgent;

impl ForgeAgent {
    pub fn new() -> Self { Self }

    // ── Spec directive parsers ────────────────────────────────────────────────

    /// "MODULE: <name>" → lowercase underscore module name.
    fn extract_module_name(spec: &str) -> String {
        spec.lines()
            .find(|l| l.trim_start().starts_with("MODULE:"))
            .and_then(|l| l.split(':').nth(1))
            .map(|s| s.trim().to_lowercase().replace(' ', "_"))
            .unwrap_or_else(|| "generated_module".to_string())
    }

    /// "DEP: <crate_name>" lines → list of dependency names.
    fn extract_deps(spec: &str) -> Vec<String> {
        spec.lines()
            .filter(|l| l.trim_start().starts_with("DEP:"))
            .filter_map(|l| l.split(':').nth(1).map(|s| s.trim().to_string()))
            .collect()
    }

    /// "FEATURE: <name>" lines → lowercase_underscore feature identifiers.
    fn extract_features(spec: &str) -> Vec<String> {
        spec.lines()
            .filter(|l| l.trim_start().starts_with("FEATURE:"))
            .filter_map(|l| l.split(':').nth(1)
                .map(|s| s.trim().to_lowercase().replace([' ', '-'], "_")))
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// "ENTITY: <name>" lines → PascalCase entity struct names.
    fn extract_entities(spec: &str) -> Vec<String> {
        spec.lines()
            .filter(|l| l.trim_start().starts_with("ENTITY:"))
            .filter_map(|l| l.split(':').nth(1).map(|s| {
                // Convert to PascalCase: "my entity" → "MyEntity"
                s.trim().split_whitespace()
                    .map(|w| {
                        let mut c = w.chars();
                        match c.next() {
                            None => String::new(),
                            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                        }
                    })
                    .collect::<String>()
            }))
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// "WRITE: true" → write the fabricated module to disk.
    fn extract_write_to_disk(spec: &str) -> bool {
        spec.lines()
            .find(|l| l.trim_start().starts_with("WRITE:"))
            .and_then(|l| l.split(':').nth(1).map(|s| s.trim().to_lowercase()))
            .map(|v| v == "true" || v == "yes" || v == "1")
            .unwrap_or(false)
    }

    /// "OUTPUT_DIR: /path/to/dir" → output directory for WRITE mode.
    fn extract_output_dir(spec: &str) -> Option<String> {
        spec.lines()
            .find(|l| l.trim_start().starts_with("OUTPUT_DIR:"))
            .and_then(|l| l.splitn(2, ':').nth(1).map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
    }

    // ── Venice AI synthesis (BridgeTierGate compliant) ────────────────────────

    /// Attempt Venice AI code synthesis via `VeniceClient` (BridgeTierGate + TERMINUS).
    /// Returns empty string on any failure — caller falls back to structural template.
    /// All Venice traffic passes through `BridgeTierGate::evaluate()` per BSM-C §6.1.
    async fn synthesize(&self, spec: &str) -> String {
        let client = match VeniceClient::from_env() {
            Ok(c) => c,
            Err(e) => {
                warn!(agent = "FORGE", "Venice client unavailable: {} — using template", e);
                return String::new();
            }
        };

        match client.synthesize_code(spec, FORGE_SYSTEM_PROMPT).await {
            Ok(code) if !code.is_empty() => code,
            Ok(_) => {
                warn!(agent = "FORGE", "Venice returned empty code — using template");
                String::new()
            }
            Err(e) => {
                warn!(agent = "FORGE", "Venice synthesis failed: {} — using template", e);
                String::new()
            }
        }
    }

    // ── Structural template fabrication ───────────────────────────────────────

    /// Generate a sovereign Rust module from a BSM-C spec (no Venice AI).
    /// Used as fallback when Venice is unavailable and as the base for RAM-only mode.
    ///
    /// The template is driven by directives parsed from the spec:
    /// - `FEATURE: <name>` → one stub function per feature, wired into `invoke()`
    /// - `ENTITY: <Name>`  → one `#[derive(Debug, Clone, Serialize, Deserialize)]` struct per entity
    /// - `DEP: <crate>`    → `use <crate>;` at the top of the module
    pub fn fabricate(&self, spec: &str) -> FabricatedModule {
        let module_name = Self::extract_module_name(spec);
        let dependencies = Self::extract_deps(spec);
        let features    = Self::extract_features(spec);
        let entities    = Self::extract_entities(spec);

        // SHA-3-256 of spec bytes — sovereign provenance (NIST FIPS 202).
        let bsm_c_spec_hash = hex::encode(Sha3_256::digest(spec.as_bytes()));

        let sovereignty_annotations = vec![
            "// AUTARCH Sovereign Module — RAM-only, Zero-Trace".to_string(),
            "// Generated by FORGE agent from BSM-C spec".to_string(),
            format!("// Spec hash (SHA-3-256): {}", bsm_c_spec_hash),
        ];

        let dep_uses: String = dependencies
            .iter()
            .map(|d| format!("use {d};\n"))
            .collect();

        // Entity structs — one per ENTITY: directive.
        let entity_structs: String = entities.iter().map(|e| format!(
r#"
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {e} {{
    pub id:        String,
    pub namespace: String,
    pub active:    bool,
}}

impl {e} {{
    pub fn new(id: impl Into<String>, namespace: impl Into<String>) -> Self {{
        Self {{ id: id.into(), namespace: namespace.into(), active: true }}
    }}
}}
"#)).collect();

        // Feature handler stubs — one per FEATURE: directive.
        let feature_fns: String = if features.is_empty() {
            // No FEATURE directives — emit a single sovereign_run stub.
            format!(
r#"
fn sovereign_run(config: &{module_name}Config) -> Result<(), anyhow::Error> {{
    tracing::info!(namespace = %config.namespace, module = "{module_name}", "sovereign_run");
    Ok(())
}}
"#)
        } else {
            features.iter().map(|f| format!(
r#"
fn handle_{f}(config: &{module_name}Config) -> Result<(), anyhow::Error> {{
    tracing::debug!(namespace = %config.namespace, feature = "{f}", "executing feature handler");
    Ok(())
}}
"#)).collect()
        };

        // invoke() body — calls each feature handler in sequence.
        let invoke_calls: String = if features.is_empty() {
            "    sovereign_run(config)?;\n".to_string()
        } else {
            features.iter()
                .map(|f| format!("    handle_{f}(config)?;\n"))
                .collect()
        };

        let source_code = format!(
r#"// {ann0}
// {ann1}
// {ann2}
// Article II: Zero-Trace Protocol active — no state written to disk.

{dep_uses}use serde::{{Serialize, Deserialize}};

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {module_name}Config {{
    pub enabled:   bool,
    pub namespace: String,
}}

impl Default for {module_name}Config {{
    fn default() -> Self {{
        Self {{
            enabled:   true,
            namespace: "autarch.generated".to_string(),
        }}
    }}
}}
{entity_structs}
/// Invoke the {module_name} module.  Runs each feature handler in declaration order.
/// Returns early if `config.enabled` is false — no-op, not an error.
pub fn invoke(config: &{module_name}Config) -> Result<(), anyhow::Error> {{
    if !config.enabled {{
        return Ok(());
    }}
{invoke_calls}    Ok(())
}}
{feature_fns}"#,
            ann0 = sovereignty_annotations[0],
            ann1 = sovereignty_annotations[1],
            ann2 = sovereignty_annotations[2],
            dep_uses = dep_uses,
            module_name = module_name,
            entity_structs = entity_structs,
            invoke_calls = invoke_calls,
            feature_fns = feature_fns,
        );

        FabricatedModule {
            module_name,
            source_code,
            dependencies,
            sovereignty_annotations,
            bsm_c_spec_hash,
        }
    }
}

impl Default for ForgeAgent {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for ForgeAgent {
    fn name(&self) -> &'static str { "FORGE" }
    fn division(&self) -> Division { Division::Forge }
    fn role(&self) -> &'static str { "Module Fabrication" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::IV, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        let spec = ctx.bsm_c_spec.as_deref().ok_or_else(|| VanguardError::InvalidSpec(
            "FORGE requires a BSM-C spec in bsm_c_spec field".to_string(),
        ))?;

        let write_to_disk = Self::extract_write_to_disk(spec);
        let output_dir_opt = Self::extract_output_dir(spec);

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            write_to_disk,
            "FORGE fabricating module from BSM-C spec"
        );

        // Venice AI synthesis (BridgeTierGate compliant) — overlay on template.
        let venice_source = self.synthesize(spec).await;
        let mut module = self.fabricate(spec);
        if !venice_source.is_empty() {
            info!(agent = self.name(), "Venice AI synthesis successful — using AI-generated source");
            module.source_code = venice_source;
        }

        // ── WRITE path: disk write + ForgeManifest ────────────────────────────
        if write_to_disk {
            if let Some(ref dir) = output_dir_opt {
                let out_path = std::path::Path::new(dir);
                std::fs::create_dir_all(out_path).map_err(|e| VanguardError::InvocationFailed {
                    agent: self.name().to_string(),
                    message: format!("Failed to create output dir '{}': {e}", dir),
                })?;

                let file_name = format!("{}.rs", module.module_name);
                let file_path = out_path.join(&file_name);
                std::fs::write(&file_path, &module.source_code).map_err(|e| {
                    VanguardError::InvocationFailed {
                        agent: self.name().to_string(),
                        message: format!("Disk write failed for '{}': {e}", file_path.display()),
                    }
                })?;

                // Compute SHA-3-256 of the content that was written (tamper-evident record).
                let entry = ManifestEntry::from_content(&file_name, &module.source_code);
                let manifest = ForgeManifest::new(
                    &module.module_name,
                    dir.as_str(),
                    &module.bsm_c_spec_hash,
                    vec![entry],
                );

                info!(
                    trace_id = %ctx.trace_id,
                    agent = self.name(),
                    path = %file_path.display(),
                    manifest_hash = %manifest.manifest_hash,
                    "FORGE module written to disk — manifest sealed"
                );

                let output = serde_json::to_value(&manifest).map_err(|e| {
                    VanguardError::SerializationError(e.to_string())
                })?;
                return Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id));
            } else {
                warn!(
                    agent = self.name(),
                    "WRITE: true but no OUTPUT_DIR specified — returning RAM-only FabricatedModule"
                );
            }
        }

        // ── RAM-only path: return FabricatedModule (Zero-Trace, no disk I/O) ──
        let output = serde_json::to_value(&module).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
