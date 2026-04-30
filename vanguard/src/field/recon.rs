// RECON — Environmental Reconnaissance
// Division 6 — Field Operators
//
// RECON scans the developer workspace for sovereignty violations,
// foreign cloud hooks, telemetry calls, and zero-trace breaches.
// Output is a structured ReconReport.
//
// Zero-Trace: findings are RAM-only; never logged to disk in plaintext.
// Article II: RECON enforces network block — any external domain found
//             is a sovereignty violation.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Finding {
    Clean,
    Violation { description: String, severity: u8 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconReport {
    /// Target path or namespace scanned.
    pub target: String,
    /// All findings (clean or violations).
    pub findings: Vec<Finding>,
    /// Sovereignty score after scan (100 = fully sovereign).
    pub sovereignty_score: u8,
    /// Whether the workspace passed the scan.
    pub passed: bool,
    /// BSM-C audit marker.
    pub bsm_marker: String,
}

/// Scan patterns: (signature, description, severity 0–100)
const VIOLATION_SIGNATURES: &[(&str, &str, u8)] = &[
    ("telemetry",       "Telemetry hook detected",                    95),
    ("analytics",       "Analytics tracker detected",                 95),
    ("sendBeacon",      "Background transmission API detected",       100),
    ("navigator.send",  "Browser navigator transmission detected",    100),
    ("localStorage",    "Client-side persistent storage detected",    80),
    ("sessionStorage",  "Client-side session storage detected",       70),
    ("cloud.google",    "Google Cloud dependency detected",           100),
    ("amazonaws",       "AWS dependency detected",                    100),
    ("azure.com",       "Azure Cloud dependency detected",            100),
    ("sentry.io",       "Sentry error tracking detected",             90),
    ("datadog",         "DataDog monitoring detected",                90),
    ("newrelic",        "NewRelic APM detected",                      90),
    ("fingerprint",     "Fingerprinting code detected",               95),
    ("tracking",        "Tracking code detected",                     85),
    ("extern \"C\"",    "Unsafe FFI boundary detected",               60),
    ("unsafe {",        "Unsafe Rust block detected",                 60),
];

pub struct Recon;

impl Recon {
    pub fn new() -> Self { Self }

    /// Scan a source text (file content or workspace description) for violations.
    pub fn scan(&self, target: &str, source_text: &str) -> ReconReport {
        let lower = source_text.to_lowercase();
        let mut findings = Vec::new();
        let mut penalty: u32 = 0;

        for (sig, desc, sev) in VIOLATION_SIGNATURES {
            if lower.contains(&sig.to_lowercase()) {
                findings.push(Finding::Violation {
                    description: format!("[{sig}] {desc}"),
                    severity: *sev,
                });
                penalty += *sev as u32;
            }
        }

        let sovereignty_score = 100u32.saturating_sub(penalty.min(100)) as u8;
        let passed = findings.is_empty();

        if passed {
            findings.push(Finding::Clean);
        }

        let bsm_marker = format!("BSM-CODE:recon:scan:{}", &target.chars().take(12).collect::<String>());

        ReconReport { target: target.to_string(), findings, sovereignty_score, passed, bsm_marker }
    }
}

impl Default for Recon {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Recon {
    fn name(&self) -> &'static str { "RECON" }
    fn division(&self) -> Division { Division::Field }
    fn role(&self) -> &'static str { "Environmental Sovereignty Reconnaissance" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::II, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "RECON scanning for sovereignty violations"
        );

        let source = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);
        let report = self.scan(&ctx.namespace, source);
        let score = report.sovereignty_score;

        let output = serde_json::to_value(&report).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_workspace_passes() {
        let recon = Recon::new();
        let report = recon.scan("autarch.core", "pub fn init() { tracing::info!(\"sovereign\"); }");
        assert!(report.passed);
        assert_eq!(report.sovereignty_score, 100);
    }

    #[test]
    fn telemetry_is_violation() {
        let recon = Recon::new();
        let report = recon.scan("bad-module", "telemetry.init(); analytics.track();");
        assert!(!report.passed);
        assert!(report.sovereignty_score < 100);
    }

    #[test]
    fn cloud_dep_is_critical() {
        let recon = Recon::new();
        let report = recon.scan("deps", "aws::amazonaws::s3::Client::new()");
        assert!(!report.passed);
    }
}
