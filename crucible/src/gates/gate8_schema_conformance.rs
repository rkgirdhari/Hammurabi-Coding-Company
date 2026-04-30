use super::{GateResult, Violation, Severity};
use anyhow::Result;
use walkdir::WalkDir;

/// Gate 8: Schema Conformance
///
/// Validates data structure and schema integrity:
/// - `.autarch.yaml` fields if present (namespace, version, sovereignty)
/// - API structs in models/schemas dirs derive Serialize + Deserialize
/// - `spec.bs` present with non-empty `crystal_hash:` — tamper-evident
///   provenance assertion from the L2 CrystalEngine (BSM-C v7.0.0)
pub async fn run(project_path: String) -> Result<GateResult> {
    let mut violations = Vec::new();

    // ── .autarch.yaml schema ───────────────────────────────────────────────
    let autarch_yaml = format!("{project_path}/.autarch.yaml");
    if std::path::Path::new(&autarch_yaml).exists() {
        let content = std::fs::read_to_string(&autarch_yaml)?;
        let required_fields = ["namespace", "version", "sovereignty"];
        for field in required_fields {
            if !content.contains(field) {
                violations.push(Violation {
                    file: ".autarch.yaml".to_string(),
                    line: None,
                    message: format!("Missing required field '{field}' in .autarch.yaml"),
                    severity: Severity::Medium,
                });
            }
        }
    }

    // ── API struct derive check ────────────────────────────────────────────
    for entry in WalkDir::new(&project_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "rs").unwrap_or(false))
        .filter(|e| !e.path().to_string_lossy().contains("target/"))
        .filter(|e| {
            let s = e.path().to_string_lossy();
            s.contains("models") || s.contains("schemas")
        })
    {
        let path = entry.path();
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let lines: Vec<&str> = content.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if line.trim_start().starts_with("pub struct") {
                let prev = if i > 0 { lines[i - 1] } else { "" };
                if !prev.contains("derive") || (!prev.contains("Serialize") && !prev.contains("Deserialize")) {
                    violations.push(Violation {
                        file: path.to_string_lossy().to_string(),
                        line: Some(i + 1),
                        message: format!(
                            "API struct missing #[derive(Serialize, Deserialize)]: {}",
                            line.trim()
                        ),
                        severity: Severity::Medium,
                    });
                }
            }
        }
    }

    // ── spec.bs provenance check ───────────────────────────────────────────
    // Forge embeds the CrystalEngine crystal_hash into spec.bs. If the file
    // exists, it MUST contain a non-empty crystal_hash: entry and the
    // zero_trace: true assertion. Missing or empty hash = tamper suspected.
    let spec_bs_path = format!("{project_path}/spec.bs");
    if std::path::Path::new(&spec_bs_path).exists() {
        let content = std::fs::read_to_string(&spec_bs_path)?;

        // crystal_hash must be present and non-empty
        let has_hash = content
            .lines()
            .any(|l| l.trim_start().starts_with("crystal_hash:") && l.contains('"') && {
                let val = l.splitn(2, ':').nth(1).unwrap_or("").trim().trim_matches('"');
                !val.is_empty() && val != "\"\"" && val.len() >= 8
            });

        if !has_hash {
            violations.push(Violation {
                file: "spec.bs".to_string(),
                line: None,
                message: "spec.bs missing or empty crystal_hash — L2 provenance assertion absent (tamper risk)".to_string(),
                severity: Severity::High,
            });
        }

        if !content.contains("zero_trace: true") {
            violations.push(Violation {
                file: "spec.bs".to_string(),
                line: None,
                message: "spec.bs missing 'zero_trace: true' — Zero-Trace assertion required (Article II)".to_string(),
                severity: Severity::High,
            });
        }
    }

    let has_medium_plus = violations.iter().any(|v| {
        matches!(v.severity, Severity::Critical | Severity::High | Severity::Medium)
    });
    if has_medium_plus {
        Ok(GateResult::fail(8, "Schema Conformance", violations))
    } else if violations.is_empty() {
        Ok(GateResult::pass(8, "Schema Conformance"))
    } else {
        let mut result = GateResult::pass(8, "Schema Conformance");
        result.warnings = violations.iter().map(|v| v.message.clone()).collect();
        Ok(result)
    }
}
