use super::{GateResult, Violation, Severity};
use anyhow::Result;

/// Gate 4: Compliance Check
///
/// Verifies regulatory and organisational compliance:
/// - License headers present in every crate manifest
/// - No GPL dependencies in commercial crates
/// - BSM-C v7.0.0 sovereignty feature flags present:
///   `zero-trace`, `no-telemetry`, `hardware-keys` must be declared in
///   [features]; `zero-trace` and `no-telemetry` must be in `default`.
pub async fn run(project_path: String) -> Result<GateResult> {
    let mut violations = Vec::new();

    let gpl_crates = ["gpl", "GPL"];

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

        // Only validate crate manifests (not workspace root)
        let is_crate = content.contains("[package]");
        if !is_crate { continue; }

        // ── License field ──────────────────────────────────────────────────
        if !content.contains("license") {
            violations.push(Violation {
                file: path.to_string_lossy().to_string(),
                line: None,
                message: "Missing 'license' field in [package] — required for compliance".to_string(),
                severity: Severity::Medium,
            });
        }

        for gpl in gpl_crates {
            if content.to_lowercase().contains(&format!("license = \"{}", gpl.to_lowercase())) {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: None,
                    message: "GPL license detected — incompatible with AUTARCH commercial distribution".to_string(),
                    severity: Severity::High,
                });
            }
        }

        // ── BSM-C v7.0.0 sovereignty feature flags ─────────────────────────
        // Every crate must declare and default-enable zero-trace + no-telemetry.
        // hardware-keys must be declared but must NOT be in default (opt-in only).
        let required_features = ["zero-trace", "no-telemetry", "hardware-keys"];
        for feat in required_features {
            if !content.contains(&format!("{feat} = []")) {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: None,
                    message: format!(
                        "Missing BSM-C sovereignty feature '{feat}' in [features] (Article I)"
                    ),
                    severity: Severity::Medium,
                });
            }
        }

        // zero-trace and no-telemetry must appear in the default feature list
        let default_features = ["zero-trace", "no-telemetry"];
        for feat in default_features {
            if content.contains("[features]") && !content.contains(&format!("\"{feat}\"")) {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: None,
                    message: format!(
                        "BSM-C feature '{feat}' must be in default = [...] (Article II)"
                    ),
                    severity: Severity::Medium,
                });
            }
        }

        // hardware-keys must NOT appear in default (software-only mandate)
        if content.contains("\"hardware-keys\"") {
            violations.push(Violation {
                file: path.to_string_lossy().to_string(),
                line: None,
                message: "hardware-keys must not be in default features — opt-in only (Three Absolutes: Zero Hardware)".to_string(),
                severity: Severity::High,
            });
        }
    }

    if violations.iter().any(|v| matches!(v.severity, Severity::Critical | Severity::High)) {
        Ok(GateResult::fail(4, "Compliance Check", violations))
    } else if violations.is_empty() {
        Ok(GateResult::pass(4, "Compliance Check"))
    } else {
        let mut result = GateResult::pass(4, "Compliance Check");
        result.warnings = violations.iter().map(|v| v.message.clone()).collect();
        Ok(result)
    }
}
