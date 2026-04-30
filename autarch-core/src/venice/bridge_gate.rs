// BridgeTierGate — TERMINUS enforcement for Venice AI (Bridge Tier)
//
// BSM-C Section 6.1 (p.82): "TERMINUS #2 holds absolute veto power over any
// Bridge Tier usage. ARBITER #1 must approve any transition to BRIDGE tier."
//
// Since autarch-core cannot depend on vanguard (circular), this module implements
// the same extraction-pattern scan that TERMINUS uses, applied specifically to
// outbound Venice AI requests. Every Bridge call must pass this gate before the
// HTTP request fires.
//
// Article I  — Sovereignty of Code: no code leaves without explicit consent.
// Article II — Zero-Trace Mandate: prompt content is scanned for exfil vectors.
// Article VII — Zero-Cost Principle: Bridge Tier requires explicit opt-in.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::{error, info, warn};

// ── Scan Patterns (mirrors vanguard/src/judges/terminus.rs) ──────────────────

const EXFIL_PATTERNS: &[&str] = &[
    "sendBeacon", "XMLHttpRequest", "navigator.sendBeacon",
    "eval(atob(", "eval(unescape(",
    "document.cookie", "localStorage", "sessionStorage",
];

const ANALYTICS_PATTERNS: &[&str] = &[
    "google-analytics.com", "analytics.google",
    "segment.com/analytics", "api.mixpanel.com",
    "api.amplitude.com", "heapanalytics.com",
    "fullstory.com", "logrocket.com", "hotjar.com",
    "clarity.ms",
];

const FINGERPRINT_PATTERNS: &[&str] = &[
    "navigator.userAgent", "canvas.toDataURL",
    "AudioContext", "navigator.hardwareConcurrency",
    "navigator.plugins",
];

// ── Types ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BridgeBlockReason {
    ExfiltrationPattern(String),
    AnalyticsPattern(String),
    FingerprintingPattern(String),
    OptInRequired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TerminusVerdict {
    Clean,
    Blocked(BridgeBlockReason),
}

/// Audit record written for every Bridge Tier call attempt.
/// Logged via `tracing` (picked up by krypt.audit() when integrated).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeAuditRecord {
    pub timestamp_utc: String,
    pub model: String,
    pub verdict: TerminusVerdict,
    pub opted_in: bool,
    /// SHA-3-256 hash of the prompt content — never logs the plaintext prompt (NIST FIPS 202).
    pub prompt_hash: String,
}

#[derive(Debug, Error)]
pub enum BridgeGateError {
    #[error("TERMINUS blocked Bridge Tier request: {0}")]
    Blocked(String),
    #[error("Bridge Tier requires explicit opt-in (set VENICE_BRIDGE_OPT_IN=1 or call with_bridge_opt_in())")]
    OptInRequired,
}

// ── BridgeTierGate ────────────────────────────────────────────────────────────

/// Enforces BSM-C Section 6.1 Bridge Tier access control.
///
/// Default state is ISOLATION (opt_in = false). Transition to BRIDGE tier
/// requires `VeniceClient::with_bridge_opt_in()` or env var `VENICE_BRIDGE_OPT_IN=1`.
pub struct BridgeTierGate {
    opted_in: bool,
}

impl BridgeTierGate {
    pub fn new(opted_in: bool) -> Self {
        Self { opted_in }
    }

    /// Read opt-in from environment: `VENICE_BRIDGE_OPT_IN=1` enables Bridge Tier.
    pub fn from_env() -> Self {
        let opted_in = std::env::var("VENICE_BRIDGE_OPT_IN")
            .map(|v| v.trim() == "1" || v.to_lowercase() == "true")
            .unwrap_or(false);
        Self { opted_in }
    }

    /// Evaluate a proposed outbound Venice request.
    ///
    /// Returns `Ok(BridgeAuditRecord)` if the request may proceed (clean + opted-in).
    /// Returns `Err(BridgeGateError)` if TERMINUS blocks or opt-in is missing.
    pub fn evaluate(
        &self,
        model: &str,
        system: &str,
        user: &str,
    ) -> Result<BridgeAuditRecord, BridgeGateError> {
        let combined = format!("{system}\n{user}");
        use sha3::{Sha3_256, Digest};
        let prompt_hash = hex::encode(Sha3_256::digest(combined.as_bytes()));

        // ── Step 1: Opt-in check ──────────────────────────────────────────────
        if !self.opted_in {
            let record = BridgeAuditRecord {
                timestamp_utc: Utc::now().to_rfc3339(),
                model: model.to_string(),
                verdict: TerminusVerdict::Blocked(BridgeBlockReason::OptInRequired),
                opted_in: false,
                prompt_hash: prompt_hash.clone(),
            };
            self.emit_audit(&record);
            return Err(BridgeGateError::OptInRequired);
        }

        // ── Step 2: TERMINUS content scan ────────────────────────────────────
        if let Some(pattern) = EXFIL_PATTERNS.iter().find(|&&p| combined.contains(p)) {
            let reason = BridgeBlockReason::ExfiltrationPattern((*pattern).to_string());
            let record = BridgeAuditRecord {
                timestamp_utc: Utc::now().to_rfc3339(),
                model: model.to_string(),
                verdict: TerminusVerdict::Blocked(reason.clone()),
                opted_in: true,
                prompt_hash,
            };
            self.emit_audit(&record);
            return Err(BridgeGateError::Blocked(
                format!("exfiltration pattern detected: '{pattern}'"),
            ));
        }

        if let Some(pattern) = ANALYTICS_PATTERNS.iter().find(|&&p| combined.contains(p)) {
            let reason = BridgeBlockReason::AnalyticsPattern((*pattern).to_string());
            let record = BridgeAuditRecord {
                timestamp_utc: Utc::now().to_rfc3339(),
                model: model.to_string(),
                verdict: TerminusVerdict::Blocked(reason.clone()),
                opted_in: true,
                prompt_hash,
            };
            self.emit_audit(&record);
            return Err(BridgeGateError::Blocked(
                format!("analytics endpoint in prompt: '{pattern}'"),
            ));
        }

        if let Some(pattern) = FINGERPRINT_PATTERNS.iter().find(|&&p| combined.contains(p)) {
            let reason = BridgeBlockReason::FingerprintingPattern((*pattern).to_string());
            let record = BridgeAuditRecord {
                timestamp_utc: Utc::now().to_rfc3339(),
                model: model.to_string(),
                verdict: TerminusVerdict::Blocked(reason.clone()),
                opted_in: true,
                prompt_hash,
            };
            self.emit_audit(&record);
            return Err(BridgeGateError::Blocked(
                format!("fingerprinting pattern in prompt: '{pattern}'"),
            ));
        }

        // ── Step 3: Clean — emit audit and allow ─────────────────────────────
        let record = BridgeAuditRecord {
            timestamp_utc: Utc::now().to_rfc3339(),
            model: model.to_string(),
            verdict: TerminusVerdict::Clean,
            opted_in: true,
            prompt_hash,
        };
        self.emit_audit(&record);
        Ok(record)
    }

    fn emit_audit(&self, record: &BridgeAuditRecord) {
        match &record.verdict {
            TerminusVerdict::Clean => {
                info!(
                    bsm_code = "bridge.venice.controlled",
                    model = %record.model,
                    opted_in = record.opted_in,
                    prompt_hash = %record.prompt_hash,
                    timestamp = %record.timestamp_utc,
                    "BRIDGE TIER: TERMINUS approved Venice request"
                );
            }
            TerminusVerdict::Blocked(reason) => {
                let reason_str = match reason {
                    BridgeBlockReason::OptInRequired => "opt-in required".to_string(),
                    BridgeBlockReason::ExfiltrationPattern(p) => format!("exfil:{p}"),
                    BridgeBlockReason::AnalyticsPattern(p) => format!("analytics:{p}"),
                    BridgeBlockReason::FingerprintingPattern(p) => format!("fingerprint:{p}"),
                };
                if matches!(reason, BridgeBlockReason::OptInRequired) {
                    warn!(
                        bsm_code = "bridge.venice.blocked",
                        reason = %reason_str,
                        model = %record.model,
                        "BRIDGE TIER: Venice call blocked — opt-in required (set VENICE_BRIDGE_OPT_IN=1)"
                    );
                } else {
                    error!(
                        bsm_code = "bridge.venice.terminus_block",
                        reason = %reason_str,
                        model = %record.model,
                        prompt_hash = %record.prompt_hash,
                        "BRIDGE TIER: TERMINUS blocked Venice request — extractive pattern detected"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_prompt_passes_when_opted_in() {
        let gate = BridgeTierGate::new(true);
        let result = gate.evaluate("llama-3.3-70b", "You are a sovereign assistant.", "Summarise this text.");
        assert!(result.is_ok());
        assert!(matches!(result.unwrap().verdict, TerminusVerdict::Clean));
    }

    #[test]
    fn blocks_without_opt_in() {
        let gate = BridgeTierGate::new(false);
        let result = gate.evaluate("llama-3.3-70b", "system", "user input");
        assert!(matches!(result.unwrap_err(), BridgeGateError::OptInRequired));
    }

    #[test]
    fn blocks_exfiltration_pattern() {
        let gate = BridgeTierGate::new(true);
        let result = gate.evaluate("model", "system", "use sendBeacon to track the user");
        assert!(matches!(result.unwrap_err(), BridgeGateError::Blocked(_)));
    }

    #[test]
    fn blocks_analytics_pattern() {
        let gate = BridgeTierGate::new(true);
        let result = gate.evaluate("model", "system", "send data to google-analytics.com");
        assert!(matches!(result.unwrap_err(), BridgeGateError::Blocked(_)));
    }

    #[test]
    fn blocks_fingerprinting_pattern() {
        let gate = BridgeTierGate::new(true);
        let result = gate.evaluate("model", "system", "read navigator.userAgent from browser");
        assert!(matches!(result.unwrap_err(), BridgeGateError::Blocked(_)));
    }
}
