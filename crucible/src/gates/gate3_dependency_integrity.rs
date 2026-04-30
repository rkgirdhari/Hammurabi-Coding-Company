use super::{GateResult, Violation, Severity};
use anyhow::Result;
use std::path::Path;

// Known problematic crates (telemetry, tracking, deprecated, unsafe)
const FORBIDDEN_CRATES: &[(&str, &str)] = &[
    ("sentry", "Third-party error tracking — violates Zero-Trace"),
    ("datadog", "Third-party analytics — violates Zero-Trace"),
    ("segment", "User analytics SDK — violates Zero-Trace"),
    ("mixpanel", "Analytics — violates Zero-Trace"),
    ("firebase", "Firebase SDK — violates Zero-Trace"),
    ("amplitude", "Analytics — violates Zero-Trace"),
    ("opentelemetry-jaeger", "External telemetry exporter — Zero-Trace violation"),
];

pub async fn run(project_path: String) -> Result<GateResult> {
    let mut violations = Vec::new();

    // Walk all Cargo.toml files
    for entry in walkdir::WalkDir::new(&project_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name() == "Cargo.toml")
        .filter(|e| !e.path().to_string_lossy().contains("target/"))
    {
        let path = entry.path();
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        for (crate_name, reason) in FORBIDDEN_CRATES {
            if content.contains(crate_name) {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: None,
                    message: format!("Forbidden dependency '{crate_name}': {reason}"),
                    severity: Severity::Critical,
                });
            }
        }
    }

    // Check that Cargo.lock exists (supply chain integrity)
    if !Path::new(&format!("{project_path}/Cargo.lock")).exists() {
        violations.push(Violation {
            file: "Cargo.lock".to_string(),
            line: None,
            message: "Cargo.lock missing — required for dependency integrity verification".to_string(),
            severity: Severity::High,
        });
    }

    if violations.is_empty() {
        Ok(GateResult::pass(3, "Dependency Integrity"))
    } else {
        Ok(GateResult::fail(3, "Dependency Integrity", violations))
    }
}
