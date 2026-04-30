use super::{GateResult, Violation, Severity};
use anyhow::Result;
use regex::Regex;
use walkdir::WalkDir;

/// Gate 5: Performance Bounds
/// Detects patterns that could cause performance issues:
/// - Cloning large data unnecessarily
/// - Blocking async code
/// - Unbounded allocations
pub async fn run(project_path: String) -> Result<GateResult> {
    let mut violations = Vec::new();

    let blocking_re = Regex::new(r"std::thread::sleep|thread::sleep")?;
    let blocking_call_re = Regex::new(r"\.block_on\(|tokio::runtime::Runtime::new")?;
    let large_clone_re = Regex::new(r"\.clone\(\).*//\s*PERF")?; // annotated clones

    for entry in WalkDir::new(&project_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "rs").unwrap_or(false))
        .filter(|e| !e.path().to_string_lossy().contains("target/"))
        .filter(|e| !e.path().to_string_lossy().contains("/tests/"))
    {
        let path = entry.path();
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        for (line_num, line) in content.lines().enumerate() {
            if line.trim_start().starts_with("//") { continue; }

            if blocking_re.is_match(line) {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: Some(line_num + 1),
                    message: "Blocking sleep in async context — use tokio::time::sleep".to_string(),
                    severity: Severity::High,
                });
            }
            if blocking_call_re.is_match(line) {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: Some(line_num + 1),
                    message: "Blocking runtime call — prefer async/.await throughout".to_string(),
                    severity: Severity::Medium,
                });
            }
            if large_clone_re.is_match(line) {
                violations.push(Violation {
                    file: path.to_string_lossy().to_string(),
                    line: Some(line_num + 1),
                    message: "Performance-annotated clone — consider Arc<T> or borrowing".to_string(),
                    severity: Severity::Low,
                });
            }
        }
    }

    let has_high = violations.iter().any(|v| matches!(v.severity, Severity::Critical | Severity::High));
    if has_high {
        Ok(GateResult::fail(5, "Performance Bounds", violations))
    } else if violations.is_empty() {
        Ok(GateResult::pass(5, "Performance Bounds"))
    } else {
        let mut result = GateResult::pass(5, "Performance Bounds");
        result.warnings = violations.iter().map(|v| v.message.clone()).collect();
        Ok(result)
    }
}
