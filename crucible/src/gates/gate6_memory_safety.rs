use super::{GateResult, Violation, Severity};
use anyhow::Result;
use regex::Regex;
use walkdir::WalkDir;

/// Gate 6: Memory Safety
/// Enforces that `unsafe` blocks are justified and documented.
/// All unsafe must have a SAFETY comment.
pub async fn run(project_path: String) -> Result<GateResult> {
    let mut violations = Vec::new();

    let unsafe_re = Regex::new(r"\bunsafe\s*\{")?;
    let safety_comment_re = Regex::new(r"//\s*SAFETY:")?;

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

        let lines: Vec<&str> = content.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if unsafe_re.is_match(line) && !line.trim_start().starts_with("//") {
                // Check previous 1-3 lines for SAFETY comment
                let has_safety = (0..i.min(3)).any(|offset| {
                    let prev = i.saturating_sub(offset + 1);
                    safety_comment_re.is_match(lines[prev])
                });

                if !has_safety {
                    violations.push(Violation {
                        file: path.to_string_lossy().to_string(),
                        line: Some(i + 1),
                        message: "unsafe block without // SAFETY: comment — document invariants".to_string(),
                        severity: Severity::High,
                    });
                }
            }
        }
    }

    if violations.is_empty() {
        Ok(GateResult::pass(6, "Memory Safety"))
    } else {
        Ok(GateResult::fail(6, "Memory Safety", violations))
    }
}
