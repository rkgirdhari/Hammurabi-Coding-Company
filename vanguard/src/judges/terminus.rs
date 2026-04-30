// TERMINUS — #2 Judge of Extractive Patterns
// Detects tracking pixels, analytics, data exfiltration attempts.
// Article II: Zero-Trace Protocol. Article I: Data Sovereignty.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExtractionClass {
    TrackingPixel,
    AnalyticsBeacon,
    DataExfiltration,
    FingerprintingScript,
    CookieSyncing,
    Clean,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionScanResult {
    pub clean: bool,
    pub findings: Vec<ExtractionFinding>,
    pub threat_level: u8, // 0 = none, 100 = critical
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionFinding {
    pub class: ExtractionClass,
    pub evidence: String,
    pub severity: u8,
}

/// Tracking pixel URL patterns
const PIXEL_PATTERNS: &[&str] = &[
    "1x1.gif", "pixel.gif", "beacon.gif",
    "track.php", "pixel.png", "t.co/",
    "facebook.com/tr", "googletagmanager",
    "doubleclick.net", "googlesyndication",
];

/// Analytics beacon patterns
const ANALYTICS_PATTERNS: &[&str] = &[
    "google-analytics.com", "analytics.google",
    "segment.com/analytics", "api.mixpanel.com",
    "api.amplitude.com", "heapanalytics.com",
    "fullstory.com", "logrocket.com", "hotjar.com",
    "clarity.ms", "mouseflow.com",
];

/// Data exfiltration patterns
const EXFIL_PATTERNS: &[&str] = &[
    "sendBeacon", "fetch(\"https://", "fetch('https://",
    "XMLHttpRequest", "navigator.sendBeacon",
    "window.location = \"http", "document.location",
    "eval(atob(", "eval(unescape(",
];

/// Fingerprinting patterns
const FINGERPRINT_PATTERNS: &[&str] = &[
    "navigator.userAgent", "screen.width", "screen.height",
    "navigator.plugins", "navigator.language",
    "canvas.toDataURL", "AudioContext", "navigator.hardwareConcurrency",
];

pub struct Terminus;

impl Terminus {
    pub fn new() -> Self { Self }

    pub fn scan(&self, payload: &str) -> ExtractionScanResult {
        let mut findings = Vec::new();

        for pat in PIXEL_PATTERNS {
            if payload.contains(pat) {
                findings.push(ExtractionFinding {
                    class: ExtractionClass::TrackingPixel,
                    evidence: format!("Tracking pixel pattern: '{}'", pat),
                    severity: 80,
                });
            }
        }

        for pat in ANALYTICS_PATTERNS {
            if payload.contains(pat) {
                findings.push(ExtractionFinding {
                    class: ExtractionClass::AnalyticsBeacon,
                    evidence: format!("Analytics endpoint: '{}'", pat),
                    severity: 90,
                });
            }
        }

        for pat in EXFIL_PATTERNS {
            if payload.contains(pat) {
                findings.push(ExtractionFinding {
                    class: ExtractionClass::DataExfiltration,
                    evidence: format!("Data exfiltration vector: '{}'", pat),
                    severity: 95,
                });
            }
        }

        for pat in FINGERPRINT_PATTERNS {
            if payload.contains(pat) {
                findings.push(ExtractionFinding {
                    class: ExtractionClass::FingerprintingScript,
                    evidence: format!("Fingerprinting access: '{}'", pat),
                    severity: 70,
                });
            }
        }

        let threat_level = findings.iter().map(|f| f.severity as u32).sum::<u32>().min(100) as u8;
        let clean = findings.is_empty();

        ExtractionScanResult { clean, findings, threat_level }
    }
}

impl Default for Terminus {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Terminus {
    fn name(&self) -> &'static str { "TERMINUS" }
    fn division(&self) -> Division { Division::Judges }
    fn role(&self) -> &'static str { "Judge of Extractive Patterns" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::II, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        let payload = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "TERMINUS scanning for extractive patterns"
        );

        let result = self.scan(payload);

        if !result.clean {
            return Err(VanguardError::ExtractivePatternDetected {
                pattern: result
                    .findings
                    .first()
                    .map(|f| f.evidence.clone())
                    .unwrap_or_else(|| "Unknown".to_string()),
            });
        }

        let sovereignty_score = 100u8.saturating_sub(result.threat_level);
        let output = serde_json::to_value(&result).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, sovereignty_score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
