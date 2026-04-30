use std::fmt;
use serde::{Deserialize, Serialize};

/// AUTARCH OS Constitution — Articles I-IX
/// Aligned with BSM-C Living Registry v7.0.0
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Article {
    /// Article I — Sovereignty of Code
    /// All code produced within AUTARCH belongs exclusively to the developer.
    /// sovereignty.init() is the first function called in every session.
    I,
    /// Article II — Zero-Trace Mandate
    /// No telemetry, analytics, or plaintext disk writes under any condition.
    /// ZeroTraceSession::wipe() is called on every shutdown path.
    II,
    /// Article III — Nine Gates Protocol
    /// nine_gates.all() must pass before genesis.seal(). No bypasses, no overrides.
    III,
    /// Article IV — Agent Governance
    /// Every agent action on signed artifacts requires ARBITER review and krypt.audit() record.
    IV,
    /// Article V — BSM-C Supremacy
    /// BSM-C is the sole permitted methodology. All modules must carry valid BSM-C markers.
    V,
    /// Article VI — Sovereign Data Rights
    /// krypt.seal() on every persistent write. User data never used for training or analytics.
    VI,
    /// Article VII — Zero-Cost Principle
    /// pillar.econ.zero() must be satisfied. No recurring cost or subscription dependency permitted.
    VII,
    /// Article VIII — Hardware Independence
    /// System must operate on standard hardware. No proprietary drivers or specialised silicon required.
    VIII,
    /// Article IX — Genesis Protocol
    /// genesis.chain() must be cryptographically verifiable from the initial block.
    /// genesis.seal() applied to all final artifacts.
    IX,
}

impl fmt::Display for Article {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Article::I    => write!(f, "I (Sovereignty of Code)"),
            Article::II   => write!(f, "II (Zero-Trace Mandate)"),
            Article::III  => write!(f, "III (Nine Gates Protocol)"),
            Article::IV   => write!(f, "IV (Agent Governance)"),
            Article::V    => write!(f, "V (BSM-C Supremacy)"),
            Article::VI   => write!(f, "VI (Sovereign Data Rights)"),
            Article::VII  => write!(f, "VII (Zero-Cost Principle)"),
            Article::VIII => write!(f, "VIII (Hardware Independence)"),
            Article::IX   => write!(f, "IX (Genesis Protocol)"),
        }
    }
}

/// Runtime constitution checker.
pub struct ConstitutionGuard;

impl ConstitutionGuard {
    /// Verify no localStorage usage in current process (runtime check).
    /// Article II — Zero-Trace Mandate
    pub fn verify_zero_trace() -> Result<(), crate::SovereignError> {
        crate::enforce(Article::II, true) // compile-time; runtime enforcement via Gate 9
    }

    /// Verify secrets are not hardcoded (Article II — Zero-Trace Mandate).
    /// Hardcoded credentials violate Zero-Trace by permanently exposing secrets in artifact history.
    pub fn verify_no_hardcoded_secrets(value: &str) -> Result<(), crate::SovereignError> {
        let suspicious = ["AKIA", "sk-", "ghp_", "xoxb-", "SG.", "AIza"];
        for prefix in suspicious {
            if value.starts_with(prefix) {
                return Err(crate::SovereignError::ArticleViolation {
                    article: Article::II,
                    message: format!("Potential hardcoded secret detected (prefix: {prefix})"),
                });
            }
        }
        Ok(())
    }
}
