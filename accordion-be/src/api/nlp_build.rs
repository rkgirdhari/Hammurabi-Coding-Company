// AUTARCH Accordion-BE — NLP Build Endpoint
// BSM-C v7.0.0: POST /api/generator/build
//
// This endpoint is the WASM origami-fe's pipeline target.
// Runs L0 → L1 → L2 → L3 using ramgenie + autarch-core::CrystalEngine + forge.
// Returns PipelineResponse JSON — identical schema to the native IPC response.
//
// Zero-Trace: no persistent writes. Temp dir created for Nine Gates analysis is
// wiped immediately after crucible returns (Article II). All other processing
// is RAM-resident throughout.

use axum::{http::StatusCode, routing::post, Json, Router};
use serde::{Deserialize, Serialize};

use autarch_core::venice::parse_level;
use autarch_core::bsm_c::crystal::{CrystalEngine, L1Descriptor, FeatureDescriptor, InfraDescriptor};
use genesis_lib::GenesisSealer;
use ramgenie::IntentParser;
use forge_lib::{Compiler as ForgeCompiler, WorkspaceSpec};
use crucible::{GateResult, GateRunner};

// ── Request / Response types (mirror origami-fe ipc::commands) ───────────────

#[derive(Debug, Deserialize)]
pub struct BuildRequest {
    pub intent:       String,
    pub project_name: String,
    pub validate:     Option<bool>,
    pub sign:         Option<bool>,
    pub venice_key:   Option<String>,
}

/// Per-gate result — mirrors autarch-ide GateResultRepr / ipc::commands::IpcGateResult.
#[derive(Debug, Serialize)]
pub struct GateResultJson {
    pub gate:       u8,
    pub name:       String,
    pub passed:     bool,
    pub violations: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct BuildResponse {
    pub project_name:      String,
    pub domain:            String,
    pub sovereignty_score: f64,
    pub zero_trace:        bool,
    pub bsm_markers:       Vec<String>,
    pub crystal_markers:   Vec<String>,
    /// Generated files: [[filename, content], ...]
    pub files:             Vec<[String; 2]>,
    pub validation_note:   String,
    pub signing_note:      String,
    pub log:               Vec<String>,
    /// Per-gate Nine Gates results. Empty when validate=false.
    pub gate_results:      Vec<GateResultJson>,
    /// None = signing not attempted (WASM path defers to local genesis seal).
    pub sig_verified:      Option<bool>,
    /// Venice-classified compilation level ("L0Intent", "L1Schema", …).
    pub detected_level:    Option<String>,
}

// ── Router ───────────────────────────────────────────────────────────────────

pub fn router() -> Router {
    Router::new().route("/api/generator/build", post(build_handler))
}

// ── Handler ───────────────────────────────────────────────────────────────────

async fn build_handler(
    Json(req): Json<BuildRequest>,
) -> Result<Json<BuildResponse>, (StatusCode, String)> {
    if req.intent.len() < 10 {
        return Err((StatusCode::BAD_REQUEST, "Intent too short (min 10 chars)".into()));
    }
    if req.intent.len() > 10_000 {
        return Err((StatusCode::BAD_REQUEST, "Intent too long (max 10,000 chars)".into()));
    }

    let mut log = Vec::new();
    log.push(format!("[L0] RamGenie: parsing intent ({} chars)…", req.intent.len()));

    // ── L0 → L1: ramgenie.intent.parse() ─────────────────────────────────────
    let mut parser = IntentParser::new();
    let l1 = match req.venice_key.as_deref().filter(|key| !key.is_empty()) {
        Some(key) => {
            log.push("[L0] Venice AI: enabled (llama-3.3-70b + qwen-2.5-coder-32b)".to_string());
            parser
                .parse_with_venice_key(&req.intent, key, &[])
                .await
                .map_err(|e| {
                    (StatusCode::UNPROCESSABLE_ENTITY, format!("L0→L1 parse failed: {e}"))
                })?
        }
        None => parser.parse(&req.intent).map_err(|e| {
            (StatusCode::UNPROCESSABLE_ENTITY, format!("L0→L1 parse failed: {e}"))
        })?,
    };
    log.push(format!("[L1] Schema: project='{}' domain='{}'", l1.project_name, l1.domain));

    // ── L1 → L2: bsm_c.crystallize() ─────────────────────────────────────────
    let l1_desc = l1_to_descriptor(&l1);
    let crystal = CrystalEngine::crystallize_from_schema(&l1_desc);
    log.push(format!(
        "[L2] Crystal: {} markers, sovereignty={:.0}%",
        crystal.markers.len(), crystal.sovereignty_score
    ));

    // ── L2 → L3: forge.compile() ─────────────────────────────────────────────
    // A unique temp base dir is reserved so concurrent requests don't collide.
    // Nothing touches disk here — forge::compile() is RAM-only until write() is called.
    let tmp_id = uuid::Uuid::new_v4();
    let tmp_base = std::env::temp_dir().join(format!("autarch-{tmp_id}"));
    let forge_compiler = ForgeCompiler::new(&tmp_base);

    let (workspace_spec, files) = match forge_compiler.compile(&crystal, &req.project_name) {
        Ok(ws) => {
            let f = workspace_spec_to_response_files(&ws);
            (Some(ws), f)
        }
        Err(e) => {
            tracing::warn!(
                bsm_code = "accordion.forge.fallback",
                error = %e,
                "Forge compile failed — falling back to basic scaffold"
            );
            (None, synthesize_basic_files(&req.project_name, &l1, &crystal))
        }
    };
    log.push(format!("[L3] Forge: {} files generated", files.len()));

    let validate = req.validate.unwrap_or(false);
    let sign = req.sign.unwrap_or(false);

    // ── L3 → L4 preparation: materialize temp workspace when validation/signing requires it.
    let materialized_path_opt: Option<String> = if validate || sign {
        match workspace_spec.as_ref() {
            Some(ws) => match forge_compiler.write(ws) {
                Ok(()) => Some(ws.root_path.to_string_lossy().to_string()),
                Err(e) => {
                    tracing::warn!(bsm_code = "accordion.pipeline.write_error", error = %e);
                    None
                }
            },
            None => None,
        }
    } else {
        None
    };
    // Async phase: run validation/signing against the materialized workspace, then wipe tmp dir.
    let (validation_note, gate_results) = if validate {
        if let Some(gate_path) = materialized_path_opt.as_deref() {
        log.push(format!("[L4] Crucible: Nine Gates running on {}…", req.project_name));
        let gate_result = GateRunner::new(gate_path, false).run_all().await;
        match gate_result {
            Ok(report) => {
                let passed = report.results.iter().filter(|r| r.passed).count();
                let note = format!(
                    "Nine Gates: {passed}/9 PASS | score={:.0}% | {}",
                    report.sovereignty_score,
                    if passed == 9 { "TERMINUS CLEAR" } else { "violations present — see gate_results" }
                );
                let mapped = report.results.iter().map(map_gate_result).collect();
                (note, mapped)
            }
            Err(e) => {
                tracing::warn!(bsm_code = "accordion.crucible.run_error", error = %e);
                (format!("Nine Gates: crucible error — {e} (run locally)"), nine_gates_deferred())
            }
        }
        } else {
            (
                "Nine Gates: validation deferred — run crucible locally (Article IV)".to_string(),
                nine_gates_deferred(),
            )
        }
    } else {
        ("Validation skipped (pass validate=true to enable)".to_string(), vec![])
    };

    let (signing_note, sig_verified) = if sign {
        if let Some(workspace_path) = materialized_path_opt.as_deref() {
            let sealer = GenesisSealer::new("7.0.0", tmp_base.join("genesis-log.json"));
            match sealer.seal_workspace(workspace_path, &crystal.crystal_hash, None) {
                Ok(sealed) => (
                    format!(
                        "Genesis: ML-DSA-65+SHA3 seal applied — merkle_root={}… (Article IX)",
                        &sealed.merkle_root[..sealed.merkle_root.len().min(16)]
                    ),
                    Some(true),
                ),
                Err(e) => (
                    format!(
                        "Genesis signing FAILED: {e}. Re-sign with a valid SovereignIdentity (Article IX.1)."
                    ),
                    Some(false),
                ),
            }
        } else {
            (
                "Genesis signing deferred — materialized workspace unavailable (Article IX)".to_string(),
                None,
            )
        }
    } else {
        ("Signing skipped (pass sign=true to enable)".to_string(), None)
    };

    let _ = std::fs::remove_dir_all(&tmp_base);

    let detected_level = if !l1.intent_level.trim().is_empty() {
        Some(l1.intent_level.clone())
    } else {
        Some(compilation_level_label(parse_level(&req.intent)).to_string())
    };

    log.push("[L4] Pipeline complete.".to_string());

    tracing::info!(
        bsm_code = "accordion.generator.build",
        project  = %req.project_name,
        sovereignty = crystal.sovereignty_score,
        markers  = crystal.markers.len(),
        level    = ?detected_level,
        "nlp_build: L0→L3 pipeline complete"
    );

    Ok(Json(BuildResponse {
        project_name:      l1.project_name.clone(),
        domain:            l1.domain.clone(),
        sovereignty_score: crystal.sovereignty_score,
        zero_trace:        crystal.zero_trace,
        bsm_markers:       l1.sovereignty_markers.clone(),
        crystal_markers:   crystal.markers.iter().map(|m| m.notation_full()).collect(),
        files,
        validation_note,
        signing_note,
        log,
        gate_results,
        sig_verified,
        detected_level,
    }))
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Convert ramgenie L1Schema → autarch-core L1Descriptor.
fn l1_to_descriptor(l1: &ramgenie::L1Schema) -> L1Descriptor {
    L1Descriptor {
        project_name:        l1.project_name.clone(),
        domain:              l1.domain.clone(),
        sovereignty_markers: l1.sovereignty_markers.clone(),
        features: l1.features.iter().map(|f| FeatureDescriptor {
            name:         f.name.clone(),
            feature_type: f.feature_type.clone(),
            sandbox:      f.sandbox,
        }).collect(),
        infra: InfraDescriptor {
            frontend: l1.infrastructure.frontend.clone(),
            backend:  l1.infrastructure.backend.clone(),
            database: l1.infrastructure.database.clone(),
            llm:      l1.infrastructure.llm.clone(),
            genesis:  l1.infrastructure.genesis,
        },
        zero_trace: l1.zero_trace,
    }
}

/// Map a forge WorkspaceSpec to the [filename, content] pairs sent to the client.
fn workspace_spec_to_response_files(spec: &WorkspaceSpec) -> Vec<[String; 2]> {
    spec.response_files()
        .into_iter()
        .map(|(path, content)| [path, content])
        .collect()
}

/// Map a crucible GateResult to the JSON wire type.
fn map_gate_result(r: &GateResult) -> GateResultJson {
    let violations = r.violations.iter().map(|v| {
        let loc = if let Some(line) = v.line {
            format!("{}:{line}", v.file)
        } else {
            v.file.clone()
        };
        format!("[{:?}] {loc}: {}", v.severity, v.message)
    }).collect();
    GateResultJson {
        gate:       r.gate,
        name:       r.name.clone(),
        passed:     r.passed,
        violations,
    }
}

/// Detect the BSM-C compilation level from intent text without Venice AI.
fn compilation_level_label(level: autarch_core::bsm_c::ast::CompilationLevel) -> &'static str {
    match level {
        autarch_core::bsm_c::ast::CompilationLevel::L0Intent => "L0Intent",
        autarch_core::bsm_c::ast::CompilationLevel::L1Structure => "L1Schema",
        autarch_core::bsm_c::ast::CompilationLevel::L2Logic => "L2BsmTokens",
        autarch_core::bsm_c::ast::CompilationLevel::L3Implementation => "L3Implementation",
        autarch_core::bsm_c::ast::CompilationLevel::L4Binary => "L4Binary",
    }
}

/// Return Nine Gates deferred stubs — used when crucible is unavailable.
fn nine_gates_deferred() -> Vec<GateResultJson> {
    const GATES: [(u8, &str); 9] = [
        (1, "Type Safety"),
        (2, "Security Scan"),
        (3, "Dependency Integrity"),
        (4, "Compliance Check"),
        (5, "Performance Bounds"),
        (6, "Memory Safety"),
        (7, "API Contract"),
        (8, "Schema Conformance"),
        (9, "Zero-Trace Philosophy"),
    ];
    GATES.iter().map(|&(gate, name)| GateResultJson {
        gate,
        name:       name.to_string(),
        passed:     false,
        violations: vec![
            "Deferred: Nine Gates validation requires local crucible run (Article IV)".to_string(),
        ],
    }).collect()
}

/// Basic file scaffold — fallback when forge compile returns EmptyMarkers.
fn synthesize_basic_files(
    project_name: &str,
    l1: &ramgenie::L1Schema,
    crystal: &autarch_core::bsm_c::crystal::CrystalOutput,
) -> Vec<[String; 2]> {
    let mut files = Vec::new();

    if !crystal.bsm_source.is_empty() {
        files.push(["spec.bs".to_string(), crystal.bsm_source.clone()]);
    }

    let cargo_toml = format!(
r#"[package]
name = "{project_name}"
version = "1.0.0"
edition = "2021"
description = "{desc}"
# BSM-C v7.0.0 — Zero-Trace | Nine Gates | Article IX Genesis

[dependencies]
tokio     = {{ version = "1", features = ["full"] }}
axum      = "0.7"
serde     = {{ version = "1", features = ["derive"] }}
serde_json = "1"
thiserror = "1"
tracing   = "0.1"
"#,
        project_name = project_name,
        desc = l1.description.chars().take(80).collect::<String>(),
    );
    files.push([format!("{project_name}/Cargo.toml"), cargo_toml]);

    let main_rs = format!(
r#"// {project_name} — AUTARCH Sovereign App (basic scaffold)
// Domain: {domain}  |  Zero-Trace: true  |  BSM-C v7.0.0

use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {{
    tracing_subscriber::fmt().init();
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, router()).await?;
    Ok(())
}}

fn router() -> axum::Router {{
    axum::Router::new()
        .route("/health", axum::routing::get(|| async {{ "sovereign" }}))
}}
"#,
        project_name = project_name,
        domain       = l1.domain,
    );
    files.push([format!("{project_name}/src/main.rs"), main_rs]);

    let markers_txt = crystal.markers.iter()
        .map(|m| m.notation_full())
        .collect::<Vec<_>>()
        .join("\n");
    if !markers_txt.is_empty() {
        files.push(["bsm_markers.txt".to_string(), markers_txt]);
    }

    files
}
