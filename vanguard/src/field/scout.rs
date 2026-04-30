// SCOUT — Pattern Reconnaissance
// Division 6 — Field Operators
//
// SCOUT probes the workspace for reusable code patterns and sovereign
// building blocks, reporting what's available for Loom/Weaver to use.
// Also detects anti-patterns that violate BSM-C 6.13 methodology.
//
// Zero-Trace: findings are RAM-only. No disk writes.
// Article V: BSM-C pattern compliance reported.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternHit {
    pub pattern_name: String,
    pub sovereign: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutReport {
    pub target: String,
    pub sovereign_patterns: Vec<PatternHit>,
    pub anti_patterns: Vec<PatternHit>,
    pub bsm_c_compliance_score: u8,
    pub bsm_marker: String,
}

const SOVEREIGN_PATTERNS: &[(&str, &str, &str)] = &[
    ("Result<",          "RESULT-CHAIN", "Proper error propagation via Result<T,E>"),
    ("thiserror",        "SOVEREIGN-ERROR", "Thiserror-derived sovereign error types"),
    ("#[forbid(unsafe",  "NO-UNSAFE", "Unsafe code forbidden at crate root"),
    ("ZeroTraceSession", "ZERO-TRACE-SESSION", "RAM-only session management"),
    ("krypt_db",         "KRYPT-SEAL", "Encrypted storage via krypt-db"),
    ("genesis::sign",    "GENESIS-SIGN", "Artifact signing via genesis crate"),
    ("nine_gates",       "NINE-GATES", "Sovereignty validation via crucible"),
    ("Foldable",         "FOLD-STACK", "Module implements Foldable trait (6.13.16)"),
    ("FractalCrdt",      "FRACTAL-CRDT", "CRDT substrate compliance (6.13.8)"),
    ("sha3::",           "SHA3-ATTEST",   "SHA-3-256 attestation present (6.13.14, NIST FIPS 202)"),
];

const ANTI_PATTERNS: &[(&str, &str, &str)] = &[
    ("unwrap()",         "PANIC-UNWRAP",    "unwrap() — panics on None/Err; use ?"),
    ("expect(",          "PANIC-EXPECT",    "expect() may panic; use Result instead"),
    ("println!",         "STDOUT-LEAK",     "println! leaks output; use tracing::info!"),
    ("eprintln!",        "STDERR-LEAK",     "eprintln! leaks error output"),
    ("std::fs::write",   "PLAINTEXT-WRITE", "Plaintext disk write — use krypt.seal()"),
    ("std::fs::File",    "RAW-FILE-IO",     "Raw file I/O — wrap in krypt-db store"),
    ("unsafe ",          "UNSAFE-BLOCK",    "Unsafe block — triggers gate.6.memory_safety()"),
    (".clone().clone()", "DOUBLE-CLONE",    "Unnecessary double-clone — performance issue"),
];

pub struct Scout;

impl Scout {
    pub fn new() -> Self { Self }

    pub fn probe(&self, target: &str, source_text: &str) -> ScoutReport {
        let mut sovereign_patterns = Vec::new();
        let mut anti_patterns = Vec::new();

        for (sig, name, desc) in SOVEREIGN_PATTERNS {
            if source_text.contains(sig) {
                sovereign_patterns.push(PatternHit {
                    pattern_name: name.to_string(),
                    sovereign: true,
                    description: desc.to_string(),
                });
            }
        }

        for (sig, name, desc) in ANTI_PATTERNS {
            if source_text.contains(sig) {
                anti_patterns.push(PatternHit {
                    pattern_name: name.to_string(),
                    sovereign: false,
                    description: desc.to_string(),
                });
            }
        }

        let sp = sovereign_patterns.len() as u8;
        let ap = anti_patterns.len() as u8;
        let bsm_c_compliance_score = (sp * 10).saturating_sub(ap * 15).min(100);

        let bsm_marker = format!("BSM-CODE:scout:probe:{}", &target.chars().take(12).collect::<String>());

        ScoutReport { target: target.to_string(), sovereign_patterns, anti_patterns, bsm_c_compliance_score, bsm_marker }
    }
}

impl Default for Scout {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Scout {
    fn name(&self) -> &'static str { "SCOUT" }
    fn division(&self) -> Division { Division::Field }
    fn role(&self) -> &'static str { "Pattern Reconnaissance" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::II, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(trace_id = %ctx.trace_id, agent = self.name(), "SCOUT probing for code patterns");

        let source = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);
        let report = self.probe(&ctx.namespace, source);
        let score = report.bsm_c_compliance_score;

        let output = serde_json::to_value(&report).map_err(|e| VanguardError::SerializationError(e.to_string()))?;
        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sovereign_pattern_detected() {
        let scout = Scout::new();
        let r = scout.probe("test", "fn foo() -> Result<(), Err> { use sha3::Digest; let _ = sha3::Sha3_256::digest(b\"test\"); Ok(()) }");
        assert!(!r.sovereign_patterns.is_empty());
    }

    #[test]
    fn anti_pattern_detected() {
        let scout = Scout::new();
        let r = scout.probe("test", "let x = val.unwrap(); println!(\"hello\");");
        assert!(!r.anti_patterns.is_empty());
    }
}
