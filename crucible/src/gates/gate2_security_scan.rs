use super::{GateResult, Violation, Severity};
use anyhow::Result;
use walkdir::WalkDir;
use regex::Regex;

pub async fn run(project_path: String) -> Result<GateResult> {
    let mut violations = Vec::new();

    // Patterns that indicate security vulnerabilities
    let patterns: Vec<(&str, &str, Severity)> = vec![
        (r"std::process::Command::new\s*\(\s*&?user", "Command injection risk — never pass user input directly to Command", Severity::Critical),
        (r#"format!\s*\(\s*"[^"]*\{\}"[^,]*,\s*user"#, "Potential format string injection", Severity::High),
        (r"\.as_str\(\)\s*\)\s*//\s*UNSAFE", "Marked unsafe string operation", Severity::High),
        (r#"password\s*=\s*"[^"]{3,}"#, "Hardcoded password detected", Severity::Critical),
        (r#"secret\s*=\s*"[^"]{3,}"#, "Hardcoded secret detected", Severity::Critical),
        (r#"api_key\s*=\s*"[A-Za-z0-9_\-]{10,}"#, "Hardcoded API key detected", Severity::Critical),
        (r"todo!\(\)", "TODO macro — incomplete implementation", Severity::Low),
        (r"unimplemented!\(\)", "Unimplemented macro — incomplete code path", Severity::Medium),
    ];

    let compiled: Vec<(Regex, &str, &Severity)> = patterns
        .iter()
        .filter_map(|(p, m, s)| Regex::new(p).ok().map(|r| (r, *m, s)))
        .collect();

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
            if line.trim_start().starts_with("//") { continue; }
            for (re, msg, sev) in &compiled {
                if re.is_match(line) {
                    violations.push(Violation {
                        file: path.to_string_lossy().to_string(),
                        line: Some(line_num + 1),
                        message: msg.to_string(),
                        severity: (*sev).clone(),
                    });
                }
            }
        }
    }

    let has_critical = violations.iter().any(|v| matches!(v.severity, Severity::Critical | Severity::High));
    if has_critical {
        Ok(GateResult::fail(2, "Security Scan", violations))
    } else if violations.is_empty() {
        Ok(GateResult::pass(2, "Security Scan"))
    } else {
        let mut result = GateResult::pass(2, "Security Scan");
        result.warnings = violations.iter().map(|v| format!("{} (line {:?})", v.message, v.line)).collect();
        Ok(result)
    }
}
