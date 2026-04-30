// accordion-be/src/api/nine_gates.rs
// POST /api/v1/validate — Nine Gates sovereign validation via crucible subprocess.
//
// P0-FIX: Eradicates hardcoded gates_passed/gates_failed stubs.
// Parses real crucible JSON output into a strictly-typed CrucibleReport.
// Article III.1 — all code must pass Nine Gates before deployment.

use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

// ── Request / Response types ──────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ValidateRequest {
    pub path: String,
}

/// Per-gate result returned by crucible --format json.
/// Mirrors crucible::report::GateResult + crucible::gates::Violation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateStatus {
    pub gate:       u8,
    pub name:       String,
    pub passed:     bool,
    pub violations: Vec<GateViolation>,
    pub warnings:   Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateViolation {
    pub file:     String,
    pub line:     Option<usize>,
    pub message:  String,
    pub severity: String,   // "Critical" | "High" | "Medium" | "Low"
}

/// Full response with per-gate breakdown and aggregate score.
#[derive(Debug, Serialize)]
pub struct ValidateResponse {
    pub sovereignty_score:   f64,
    pub zero_trace_compliant: bool,
    pub gates_passed:        u8,
    pub gates_failed:        u8,
    pub total_violations:    usize,
    pub total_warnings:      usize,
    pub gates:               Vec<GateStatus>,
    pub violations:          Vec<String>,   // flat list for legacy consumers
}

// ── Internal crucible JSON schema (mirrors crucible::report structs) ──────────

#[derive(Debug, Deserialize)]
struct CrucibleReport {
    sovereignty_score:    f64,
    zero_trace_compliant: bool,
    total_violations:     usize,
    total_warnings:       usize,
    results:              Vec<CrucibleGateResult>,
}

#[derive(Debug, Deserialize)]
struct CrucibleGateResult {
    gate:       u8,
    name:       String,
    passed:     bool,
    violations: Vec<CrucibleViolation>,
    warnings:   Vec<String>,
}

#[derive(Debug, Deserialize)]
struct CrucibleViolation {
    file:     String,
    line:     Option<usize>,
    message:  String,
    severity: String,
}

// ── Router ────────────────────────────────────────────────────────────────────

pub fn router() -> Router {
    Router::new().route("/api/v1/validate", post(validate_handler))
}

// ── Handler ───────────────────────────────────────────────────────────────────

/// POST /api/v1/validate — Runs the crucible CLI as a secure subprocess,
/// parses its JSON output, and returns a deterministic per-gate pass/fail
/// report. No results are ever hardcoded.
async fn validate_handler(Json(req): Json<ValidateRequest>) -> Json<ValidateResponse> {
    tracing::info!(
        bsm_code = "nine_gates.validate.start",
        path     = %req.path,
        "Nine Gates validation requested"
    );

    let output = std::process::Command::new("crucible")
        .args(["validate", &req.path, "--format", "json"])
        .output();

    match output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            parse_crucible_output(&stdout, out.status.success())
        }
        Err(e) => {
            tracing::error!(
                bsm_code = "nine_gates.validate.crucible_missing",
                error    = %e,
                "crucible binary not found — install with `cargo install --path crucible`"
            );
            Json(gate_error_response(
                format!("crucible binary not found: {e}. \
                         Build with `cargo build --bin crucible` and add to PATH."),
            ))
        }
    }
}

// ── Parsing ───────────────────────────────────────────────────────────────────

fn parse_crucible_output(stdout: &str, process_succeeded: bool) -> Json<ValidateResponse> {
    // Attempt typed parse of crucible JSON report.
    match serde_json::from_str::<CrucibleReport>(stdout) {
        Ok(report) => {
            let gates: Vec<GateStatus> = report.results.iter().map(|r| GateStatus {
                gate:   r.gate,
                name:   r.name.clone(),
                passed: r.passed,
                violations: r.violations.iter().map(|v| GateViolation {
                    file:     v.file.clone(),
                    line:     v.line,
                    message:  v.message.clone(),
                    severity: v.severity.clone(),
                }).collect(),
                warnings: r.warnings.clone(),
            }).collect();

            let gates_passed = gates.iter().filter(|g| g.passed).count() as u8;
            let gates_failed = gates.iter().filter(|g| !g.passed).count() as u8;

            // Flat violation list for legacy consumers.
            let violations: Vec<String> = gates.iter()
                .flat_map(|g| g.violations.iter().map(|v| {
                    let loc = v.line.map(|l| format!(":{l}")).unwrap_or_default();
                    format!("[Gate {}] {}{} — {} ({})", g.gate, v.file, loc, v.message, v.severity)
                }))
                .collect();

            tracing::info!(
                bsm_code      = "nine_gates.validate.complete",
                gates_passed  = gates_passed,
                gates_failed  = gates_failed,
                sov_score     = report.sovereignty_score,
                zero_trace    = report.zero_trace_compliant,
                "Nine Gates validation complete"
            );

            Json(ValidateResponse {
                sovereignty_score:    report.sovereignty_score,
                zero_trace_compliant: report.zero_trace_compliant,
                gates_passed,
                gates_failed,
                total_violations:     report.total_violations,
                total_warnings:       report.total_warnings,
                gates,
                violations,
            })
        }

        Err(parse_err) => {
            // crucible ran but emitted non-JSON (e.g. text mode, crash, or missing --format)
            tracing::warn!(
                bsm_code    = "nine_gates.validate.parse_fail",
                parse_error = %parse_err,
                process_ok  = process_succeeded,
                raw_stdout  = %stdout.chars().take(512).collect::<String>(),
                "Failed to parse crucible JSON — check crucible version supports --format json"
            );

            let msg = if !process_succeeded {
                format!("crucible exited with error. stdout: {}",
                    stdout.chars().take(200).collect::<String>())
            } else {
                format!("crucible output is not valid JSON (parse error: {parse_err}). \
                         Ensure crucible version ≥ v7.0.0 with --format json support.")
            };

            Json(gate_error_response(msg))
        }
    }
}

fn gate_error_response(violation: String) -> ValidateResponse {
    // Build a synthetic 9-gate failure report so the UI always receives
    // a complete gates array rather than an empty list.
    let gate_names = [
        "Type Safety",
        "Security Scan",
        "Dependency Integrity",
        "Compliance Check",
        "Performance Bounds",
        "Memory Safety",
        "API Contract",
        "Schema Conformance",
        "Philosophy / Zero-Trace",
    ];
    let gates: Vec<GateStatus> = gate_names.iter().enumerate().map(|(i, name)| GateStatus {
        gate:   (i + 1) as u8,
        name:   name.to_string(),
        passed: false,
        violations: vec![GateViolation {
            file:     "crucible".to_string(),
            line:     None,
            message:  violation.clone(),
            severity: "Critical".to_string(),
        }],
        warnings: vec![],
    }).collect();

    ValidateResponse {
        sovereignty_score:    0.0,
        zero_trace_compliant: false,
        gates_passed:         0,
        gates_failed:         9,
        total_violations:     9,
        total_warnings:       0,
        gates,
        violations: vec![violation],
    }
}
