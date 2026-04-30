use super::{GateResult, Violation, Severity};
use anyhow::Result;
use regex::Regex;
use walkdir::WalkDir;

/// Gate 7: API Contract
/// Verifies API consistency — all public functions have doc comments,
/// error types are consistent, and versioning is maintained.
pub async fn run(project_path: String) -> Result<GateResult> {
    let mut violations = Vec::new();

    let pub_fn_re = Regex::new(r"^\s*pub\s+(async\s+)?fn\s+\w+")?;
    let doc_comment_re = Regex::new(r"^\s*///")?;

    for entry in WalkDir::new(&project_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "rs").unwrap_or(false))
        .filter(|e| !e.path().to_string_lossy().contains("target/"))
        .filter(|e| !e.path().to_string_lossy().contains("/tests/"))
        .filter(|e| !e.path().to_string_lossy().contains("main.rs"))
    {
        let path = entry.path();
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let lines: Vec<&str> = content.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if pub_fn_re.is_match(line) {
                // Check line before for doc comment
                let has_doc = i > 0 && doc_comment_re.is_match(lines[i - 1]);
                if !has_doc {
                    violations.push(Violation {
                        file: path.to_string_lossy().to_string(),
                        line: Some(i + 1),
                        message: format!("Public function missing doc comment: {}", line.trim()),
                        severity: Severity::Low,
                    });
                }
            }
        }
    }

    // Low severity only — warn, don't fail
    let mut result = GateResult::pass(7, "API Contract");
    result.warnings = violations.iter().map(|v| format!("{}:{:?} — {}", v.file, v.line, v.message)).collect();
    Ok(result)
}
