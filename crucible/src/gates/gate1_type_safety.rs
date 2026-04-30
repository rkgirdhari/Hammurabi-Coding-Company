use super::{GateResult, Violation, Severity};
use anyhow::Result;
use walkdir::WalkDir;
use regex::Regex;

pub async fn run(project_path: String) -> Result<GateResult> {
    let mut violations = Vec::new();

    // Check for common type safety issues in Rust code
    let any_re = Regex::new(r"\bBox<dyn Any\b")?;
    let unwrap_re = Regex::new(r"\.unwrap\(\)")?;
    let expect_bare_re = Regex::new("\\.expect\\(\\s*\"\"\\s*\\)")?; // empty expect message

    for entry in WalkDir::new(&project_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "rs").unwrap_or(false))
        .filter(|e| !e.path().to_string_lossy().contains("target/"))
    {
        let path = entry.path();
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        for (line_num, line) in content.lines().enumerate() {
            if any_re.is_match(line) {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: Some(line_num + 1),
                    message: "Avoid Box<dyn Any> — use concrete types or enums".to_string(),
                    severity: Severity::Medium,
                });
            }
            if unwrap_re.is_match(line) && !line.trim_start().starts_with("//") {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: Some(line_num + 1),
                    message: "Replace .unwrap() with proper error handling (? operator or .expect(\"context\"))".to_string(),
                    severity: Severity::Low,
                });
            }
            if expect_bare_re.is_match(line) {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: Some(line_num + 1),
                    message: ".expect(\"\") — provide a descriptive message".to_string(),
                    severity: Severity::Low,
                });
            }
        }
    }

    if violations.is_empty() {
        Ok(GateResult::pass(1, "Type Safety"))
    } else {
        // Only fail on Medium+ severity
        let critical = violations.iter().any(|v| matches!(v.severity, Severity::Critical | Severity::High | Severity::Medium));
        if critical {
            Ok(GateResult::fail(1, "Type Safety", violations))
        } else {
            let mut result = GateResult::pass(1, "Type Safety");
            result.warnings = violations.iter().map(|v| v.message.clone()).collect();
            Ok(result)
        }
    }
}
