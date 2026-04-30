// AUTARCH Origami-FE — Pipeline Dispatch (Zero Tauri)
// BSM-C v7.0.0: direct Rust invocation — no IPC bridge, no JS, no serialisation overhead.
//
// Native: IdePipeline runs in background std::thread.
//         Results flow back via std::sync::mpsc::Sender<PipelineResponse>.
// WASM:   POST /api/generator/build → accordion-be → PipelineResponse JSON.
//         Dispatched with wasm_bindgen_futures::spawn_local + reqwest.

use serde::{Deserialize, Serialize};

// ── Shared types (native + WASM) ──────────────────────────────────────────────

/// L0 → pipeline input sent from the Build view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineRequest {
    pub intent:       String,
    pub project_name: String,
    pub write:        bool,
    pub validate:     bool,
    pub sign:         bool,
    pub passphrase:   String,
    pub dev_mode:     bool,
    /// Venice AI API key — RAM-only (Zero-Trace Article II).
    /// When Some and non-empty: AI-assisted L0→L1 parse fires.
    /// When None or empty: deterministic heuristic parse (offline mode).
    pub venice_key:   Option<String>,
}

/// Per-gate result forwarded from the crucible Nine Gates run.
/// Mirrors `autarch_ide::pipeline::GateResultRepr` without a crate dependency.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcGateResult {
    pub gate:       u8,
    pub name:       String,
    pub passed:     bool,
    pub violations: Vec<String>,
}

/// L4 pipeline output — mirrors accordion-be BuildResponse.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineResponse {
    pub project_name:      String,
    pub domain:            String,
    pub sovereignty_score: f64,
    pub zero_trace:        bool,
    pub bsm_markers:       Vec<String>,
    pub crystal_markers:   Vec<String>,
    /// Generated files as (filename, content) pairs.
    pub files:             Vec<(String, String)>,
    pub validation_note:   String,
    pub signing_note:      String,
    pub log:               Vec<String>,
    /// Per-gate breakdown from the crucible run (empty if validation deferred).
    pub gate_results:      Vec<IpcGateResult>,
    /// `None` = not attempted; `Some(true)` = ML-DSA-65 verified; `Some(false)` = FORGERY.
    pub sig_verified:      Option<bool>,
    /// Venice-classified compilation level label ("L0Intent", "L3Implementation", …).
    pub detected_level:    Option<String>,
}

// ── Native dispatch ───────────────────────────────────────────────────────────
// Runs the full L0→L4 IdePipeline in a background std::thread.
// Results are sent back through an mpsc channel so the egui frame loop can
// poll without blocking.

#[cfg(not(target_arch = "wasm32"))]
pub fn dispatch_pipeline(
    req: PipelineRequest,
    tx:  std::sync::mpsc::Sender<PipelineResponse>,
) {
    std::thread::spawn(move || {
        use autarch_ide::{dev_boot, IdePipeline};

        // Bootstrap a Tokio single-thread runtime for the async sovereignty boot.
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio rt");

        let session_result = rt.block_on(dev_boot(
            &req.passphrase,
            "LAT:0.0000_LON:0.0000_ALT:0M",
        ));

        let mut log = Vec::new();

        let session = match session_result {
            Ok(s)  => s,
            Err(e) => {
                log.push(format!("[BOOT] sovereignty::init() failed: {e}"));
                let _ = tx.send(err_response(req.project_name, log));
                return;
            }
        };
        log.push("[BOOT] sovereignty::init() — OK".to_string());

        let mut pipeline = IdePipeline::new(
            std::env::temp_dir().join("autarch-ide-out"),
            session.is_active(),
        );
        if req.validate { pipeline = pipeline.with_validation(); }
        if req.sign     { pipeline = pipeline.with_signing();    }
        if let Some(ref key) = req.venice_key {
            if !key.is_empty() {
                pipeline = pipeline.with_venice(key.clone());
                log.push("[L0] Venice AI: enabled (llama-3.3-70b + qwen-2.5-coder-32b)".to_string());
            }
        }

        match pipeline.run(&req.intent, &req.project_name, req.write) {
            Err(e) => {
                log.push(format!("[ERROR] Pipeline: {e}"));
                let _ = tx.send(err_response(req.project_name, log));
            }
            Ok(out) => {
                log.push(format!(
                    "[L4] Complete: sovereignty={:.0}% zero_trace={}",
                    out.sovereignty_score, out.zero_trace,
                ));
                let files = files_from_output(&out);
                // Map GateResultRepr → IpcGateResult
                let gate_results: Vec<IpcGateResult> = out.gate_results.iter()
                    .map(|g| IpcGateResult {
                        gate:       g.gate,
                        name:       g.name.clone(),
                        passed:     g.passed,
                        violations: g.violations.clone(),
                    })
                    .collect();
                let _ = tx.send(PipelineResponse {
                    project_name:      out.l1_schema.project_name.clone(),
                    domain:            out.l1_schema.domain.clone(),
                    sovereignty_score: out.sovereignty_score,
                    zero_trace:        out.zero_trace,
                    bsm_markers:       out.l1_schema.sovereignty_markers.clone(),
                    crystal_markers:   out.l2_crystal.markers.clone(),
                    files,
                    validation_note:   out.l4_status.validation_note.clone(),
                    signing_note:      out.l4_status.signing_note.clone(),
                    log,
                    gate_results,
                    sig_verified:      out.sig_verified,
                    detected_level:    out.detected_level.clone(),
                });
            }
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn err_response(project_name: String, log: Vec<String>) -> PipelineResponse {
    PipelineResponse {
        project_name,
        domain:            String::new(),
        sovereignty_score: 0.0,
        zero_trace:        false,
        bsm_markers:       vec![],
        crystal_markers:   vec![],
        files:             vec![],
        validation_note:   String::new(),
        signing_note:      String::new(),
        log,
        gate_results:      vec![],
        sig_verified:      None,
        detected_level:    None,
    }
}

/// Build (filename, content) pairs from the IdePipeline output (native).
#[cfg(not(target_arch = "wasm32"))]
fn files_from_output(out: &autarch_ide::PipelineOutput) -> Vec<(String, String)> {
    let mut files = out.generated_files.clone();
    if !out.bsm_source.is_empty() {
        files.push(("spec.bs".to_string(), out.bsm_source.clone()));
    }
    let markers = out.l2_crystal.markers.join("\n");
    if !markers.is_empty() {
        files.push(("bsm_markers.txt".to_string(), markers));
    }
    files
}

// ── WASM dispatch ─────────────────────────────────────────────────────────────
// POSTs the intent to accordion-be /api/generator/build via reqwest.
// Runs inside wasm_bindgen_futures::spawn_local — non-blocking for the egui loop.
// The `tx` is a std::sync::mpsc sender wrapped in an Arc so it can cross the
// spawn boundary; egui polls it via try_recv() in IdeApp::update().

#[cfg(target_arch = "wasm32")]
pub fn dispatch_pipeline(
    req:    PipelineRequest,
    tx:     std::sync::mpsc::Sender<PipelineResponse>,
    be_url: String,
) {
    wasm_bindgen_futures::spawn_local(async move {
        let url = format!("{be_url}/api/generator/build");

        // Accordion-BE BuildRequest matches our PipelineRequest fields.
        let body = serde_json::json!({
            "intent":       req.intent,
            "project_name": req.project_name,
            "validate":     req.validate,
            "sign":         req.sign,
            "venice_key":   req.venice_key,
        });

        let client = reqwest::Client::new();
        match client.post(&url).json(&body).send().await {
            Err(e) => {
                let _ = tx.send(PipelineResponse {
                    project_name:      req.project_name,
                    domain:            String::new(),
                    sovereignty_score: 0.0,
                    zero_trace:        false,
                    bsm_markers:       vec![],
                    crystal_markers:   vec![],
                    files:             vec![],
                    validation_note:   String::new(),
                    signing_note:      String::new(),
                    log:               vec![format!("[WASM] HTTP error: {e}")],
                    gate_results:      vec![],
                    sig_verified:      None,
                    detected_level:    None,
                });
            }
            Ok(resp) => {
                match resp.json::<serde_json::Value>().await {
                    Err(e) => {
                        let _ = tx.send(PipelineResponse {
                            project_name:      req.project_name,
                            domain:            String::new(),
                            sovereignty_score: 0.0,
                            zero_trace:        false,
                            bsm_markers:       vec![],
                            crystal_markers:   vec![],
                            files:             vec![],
                            validation_note:   String::new(),
                            signing_note:      String::new(),
                            log:               vec![format!("[WASM] JSON decode error: {e}")],
                            gate_results:      vec![],
                            sig_verified:      None,
                            detected_level:    None,
                        });
                    }
                    Ok(json) => {
                        // Map accordion-be BuildResponse → PipelineResponse.
                        // accordion-be returns files as [[name, content], ...]
                        let files: Vec<(String, String)> = json["files"]
                            .as_array()
                            .unwrap_or(&vec![])
                            .iter()
                            .filter_map(|f| {
                                let arr = f.as_array()?;
                                Some((
                                    arr.get(0)?.as_str()?.to_string(),
                                    arr.get(1)?.as_str()?.to_string(),
                                ))
                            })
                            .collect();

                        let log: Vec<String> = json["log"]
                            .as_array().unwrap_or(&vec![])
                            .iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect();

                        // Parse per-gate results from accordion-be JSON
                        let empty_arr = vec![];
                        let gate_results: Vec<IpcGateResult> = json["gate_results"]
                            .as_array()
                            .unwrap_or(&empty_arr)
                            .iter()
                            .map(|g| IpcGateResult {
                                gate:   g["gate"].as_u64().unwrap_or(0) as u8,
                                name:   g["name"].as_str().unwrap_or("").to_string(),
                                passed: g["passed"].as_bool().unwrap_or(false),
                                violations: g["violations"].as_array()
                                    .unwrap_or(&empty_arr).iter()
                                    .filter_map(|v| v.as_str().map(str::to_string))
                                    .collect(),
                            })
                            .collect();

                        let sig_verified: Option<bool> = json["sig_verified"].as_bool();
                        let detected_level: Option<String> =
                            json["detected_level"].as_str().map(str::to_string);

                        let _ = tx.send(PipelineResponse {
                            project_name:      json["project_name"].as_str().unwrap_or("").to_string(),
                            domain:            json["domain"].as_str().unwrap_or("").to_string(),
                            sovereignty_score: json["sovereignty_score"].as_f64().unwrap_or(0.0),
                            zero_trace:        json["zero_trace"].as_bool().unwrap_or(false),
                            bsm_markers:       json["bsm_markers"].as_array()
                                .unwrap_or(&empty_arr).iter()
                                .filter_map(|v| v.as_str().map(str::to_string)).collect(),
                            crystal_markers:   json["crystal_markers"].as_array()
                                .unwrap_or(&empty_arr).iter()
                                .filter_map(|v| v.as_str().map(str::to_string)).collect(),
                            files,
                            validation_note:   json["validation_note"].as_str().unwrap_or("").to_string(),
                            signing_note:      json["signing_note"].as_str().unwrap_or("").to_string(),
                            log,
                            gate_results,
                            sig_verified,
                            detected_level,
                        });
                    }
                }
            }
        }
    });
}
