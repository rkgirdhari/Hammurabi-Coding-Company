use autarch_core::{CrystalEngine};
use axum::{routing::post, Json, Router};
use ramgenie::IntentParser;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CompileRequest {
    pub intent: String,
    pub namespace: Option<String>,
    pub target: Option<String>, // "rust" | "typescript"
}

#[derive(Debug, Serialize)]
pub struct CompileResponse {
    pub success: bool,
    pub output: Option<String>,
    pub bsm_code_marker: Option<String>,
    pub error: Option<String>,
}

pub fn router() -> Router {
    Router::new().route("/api/v1/compile", post(compile_handler))
}

/// POST /api/v1/compile — Invoke the BSM-C compiler pipeline.
///
/// Pipeline: L0 (raw intent) → L1 (IntentParser) → L2 (CrystalEngine) → BSM markers
/// Zero-Trace: all processing is RAM-only (Article II).
/// Article VIII: no panics — all errors return CompileResponse { success: false }.
async fn compile_handler(Json(req): Json<CompileRequest>) -> Json<CompileResponse> {
    let namespace = req.namespace.unwrap_or_else(|| "default".to_string());

    // L0 → L1: Parse raw intent into structured schema via RAMGenie.
    let mut parser = IntentParser::new();
    let l1_schema = match parser.parse(&req.intent) {
        Ok(schema) => schema,
        Err(e) => {
            return Json(CompileResponse {
                success: false,
                output: None,
                bsm_code_marker: None,
                error: Some(format!("L0→L1 parse failed: {e}")),
            });
        }
    };

    // L1 → L2: Crystallize schema into ordered BSM-CODE markers.
    let schema_repr = serde_json::to_string(&l1_schema).unwrap_or_else(|_| req.intent.clone());
    let crystal = CrystalEngine::crystallize(&schema_repr);

    tracing::info!(
        namespace = %namespace,
        sovereignty_score = %crystal.sovereignty_score,
        marker_count = %crystal.markers.len(),
        "BSM-C compile pipeline complete (L0→L2)"
    );

    Json(CompileResponse {
        success: true,
        output: Some(crystal.bsm_source),
        bsm_code_marker: Some(format!(
            "BSM-CODE:{}:{:.0}",
            namespace, crystal.sovereignty_score
        )),
        error: None,
    })
}
