use super::{GateResult, Violation, Severity};
use anyhow::Result;
use regex::Regex;
use walkdir::WalkDir;

/// Gate 9: Philosophy — Zero-Trace Sovereignty Enforcement
///
/// This is the guardian gate. It blocks all patterns that violate AUTARCH's
/// core principle: complete user sovereignty with zero data leakage.
///
/// Forbidden patterns:
/// - localStorage / sessionStorage
/// - IndexedDB
/// - sendBeacon
/// - Firebase SDK
/// - Third-party analytics (GA, Mixpanel, Segment, Amplitude, Datadog)
/// - Cross-session fingerprinting
/// - Ad-partner data sharing
/// - Remote feature flags (LaunchDarkly, Split.io, etc.)
/// - document.cookie (client-side)

pub async fn run(project_path: String) -> Result<GateResult> {
    let mut violations = Vec::new();

    // JS/TS forbidden patterns
    let js_patterns: Vec<(&str, &str, Severity)> = vec![
        (r"localStorage\s*\.", "localStorage usage — Zero-Trace violation: use RAM-only session storage", Severity::Critical),
        (r"sessionStorage\s*\.", "sessionStorage usage — Zero-Trace violation: use RAM-only storage", Severity::Critical),
        (r"indexedDB\.", "IndexedDB usage — Zero-Trace violation: use Krypt.DB", Severity::Critical),
        (r"navigator\.sendBeacon", "sendBeacon — background data transmission violates Zero-Trace", Severity::Critical),
        (r"document\.cookie", "document.cookie client-side — use server-side HttpOnly cookies only", Severity::Critical),
        (r"firebase\.|firebase/app|firebase/auth", "Firebase SDK — violates Zero-Trace sovereignty", Severity::Critical),
        (r"gtag\(|ga\(|google-analytics|googletagmanager", "Google Analytics — Zero-Trace violation", Severity::Critical),
        (r"mixpanel\.|Mixpanel\.", "Mixpanel analytics — Zero-Trace violation", Severity::Critical),
        (r"analytics\.track\(|amplitude\.", "Analytics tracking — Zero-Trace violation", Severity::Critical),
        (r"segment\.com|analytics\.js", "Segment analytics — Zero-Trace violation", Severity::Critical),
        (r"launchdarkly|split\.io|flagsmith", "Remote feature flags — violates local-first sovereignty", Severity::High),
        (r"intercom\.io|crisp\.chat|hubspot", "Third-party chat/CRM — Zero-Trace violation", Severity::High),
        (r"sentry\.io|bugsnag|rollbar", "Third-party error tracking — Zero-Trace violation", Severity::High),
        (r"hotjar|fullstory|logrocket", "Session recording — Zero-Trace violation", Severity::Critical),
        (r"fingerprintjs|fingerprint\.com", "Browser fingerprinting — Zero-Trace violation", Severity::Critical),
        (r"window\.__gaTracker|_gaq\.", "Legacy Google Analytics — Zero-Trace violation", Severity::Critical),
    ];

    // Rust-side forbidden patterns
    let rust_patterns: Vec<(&str, &str, Severity)> = vec![
        (r#"reqwest.*"https://www\.google-analytics\.com"#, "Google Analytics request in Rust code", Severity::Critical),
        (r#"reqwest.*"https://api\.segment\.io"#, "Segment API request — Zero-Trace violation", Severity::Critical),
        (r#"reqwest.*"https://sentry\.io"#, "Sentry error reporting — Zero-Trace violation (use local logging)", Severity::High),
        (r"std::fs::File::create.*\.log", "Persistent log file creation — Zero-Trace violation", Severity::High),
    ];

    // Scan JS/TS/HTML files
    for entry in WalkDir::new(&project_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            let ext = e.path().extension().and_then(|x| x.to_str()).unwrap_or("");
            matches!(ext, "js" | "ts" | "tsx" | "jsx" | "html" | "svelte" | "vue")
        })
        .filter(|e| !e.path().to_string_lossy().contains("node_modules/"))
        .filter(|e| !e.path().to_string_lossy().contains("target/"))
    {
        let path = entry.path();
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        scan_content(&content, path.to_string_lossy().as_ref(), &js_patterns, &mut violations)?;
    }

    // Scan Rust files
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

        scan_content(&content, path.to_string_lossy().as_ref(), &rust_patterns, &mut violations)?;
    }

    if violations.is_empty() {
        Ok(GateResult::pass(9, "Philosophy"))
    } else {
        Ok(GateResult::fail(9, "Philosophy", violations))
    }
}

fn scan_content(
    content: &str,
    file: &str,
    patterns: &[(&str, &str, Severity)],
    violations: &mut Vec<Violation>,
) -> Result<()> {
    for (pattern, message, severity) in patterns {
        let re = Regex::new(pattern)?;
        for (line_num, line) in content.lines().enumerate() {
            // Skip commented-out lines
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
                continue;
            }
            if re.is_match(line) {
                violations.push(Violation {
                    file: file.to_string(),
                    line: Some(line_num + 1),
                    message: message.to_string(),
                    severity: severity.clone(),
                });
            }
        }
    }
    Ok(())
}
