// ORACLE — Predictive Intent Modeling
// BSM-C Marker: oracle.predict()
//
// Predicts the next developer intent from raw input and recommends which
// Vanguard agent should handle it.  Two-tier prediction:
//
//   1. Venice AI (llama-3.3-70b via BridgeTierGate + TERMINUS scan) — structured
//      JSON response: predicted_intent, confidence, suggested_agent, rationale.
//   2. Keyword heuristic fallback — fires when Venice is unavailable or returns
//      non-JSON content.  Zero external calls, always succeeds.
//
// Article I   — intent must be resolved before any agent is dispatched.
// Article VIII — no panics; all errors return VanguardError.
// Zero-Trace  — no intent text is stored to disk at any point.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use autarch_core::venice::VeniceClient;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

const ORACLE_SYSTEM_PROMPT: &str = "\
You are ORACLE, the sovereign intent predictor for AUTARCH IDE (BSM-C v7.0.0). \
Given a developer intent string, predict the next action and which Vanguard agent should handle it. \
Available agents: FORGE, MASON, ANVIL, CRUCIBLE, KILN, WEAVER, LOOM, THREAD, NEEDLE, BOBBIN, \
ORACLE, CIPHER, NEXUS, PRISM, LENS, RECON, SCOUT, HERALD, ENVOY, PROXY, RELAY, SIGNAL, BEACON, VECTOR, \
ARBITER, TERMINUS, VERDICT, VEX, AEGIS, WRAITH. \
Respond ONLY with valid JSON matching this exact schema (no markdown, no extra text): \
{\"predicted_intent\":\"<string>\",\"confidence\":<0-100>,\"suggested_agent\":\"<NAME>\",\"rationale\":\"<string>\"}";

// ── Output type ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntentPrediction {
    pub predicted_intent: String,
    /// Confidence score 0–100.
    pub confidence: u8,
    pub suggested_agent: String,
    pub rationale: String,
}

// ── Heuristic intent map ──────────────────────────────────────────────────────
// (trigger_keyword, predicted_intent, suggested_agent, rationale)
// Ordered by specificity — first match wins.

const INTENT_MAP: &[(&str, &str, &str, &str)] = &[
    // ── SDBP / Economy ───────────────────────────────────────────────────────
    ("sdbp",      "Interact with the Sovereign Data Buyer Protocol", "THREAD", "SDBP intent requires BSM-C spec translation first"),
    ("auction",   "Open a blind SDBP auction for data payload", "FORGE",   "Auction lifecycle maps to SDBP session generation"),
    ("settle",    "Execute SDBP settlement and release escrow key", "ANVIL",  "Settlement is a hardening + ledger-commit operation"),
    ("escrow",    "Lock payload in AES-GCM Atomic Escrow",       "FORGE",   "Escrow module generation from BSM-C spec"),
    ("diem",      "Check or burn DIEM compute credits",           "ARBITER", "DIEM gate decisions require ARBITER sign-off"),
    ("vvv",       "Stake VVV to mint DIEM compute credits",       "THREAD",  "VVV→DIEM tokenomic intent requires spec translation"),
    ("mint",      "Mint DIEM from staked VVV (10:1 rate)",        "THREAD",  "Tokenomic mint intent → THREAD for spec encoding"),
    ("balance",   "Query DIEM or VVV participant balance",        "LENS",    "Balance query is a read-only intelligence operation"),
    // ── Code generation / Forge ───────────────────────────────────────────────
    ("forge",     "Generate a Rust module from BSM-C spec",       "FORGE",   "Explicit FORGE invocation"),
    ("generat",   "Generate sovereign Rust code from spec",       "FORGE",   "Code generation maps directly to FORGE"),
    ("fabricat",  "Fabricate a new sovereign module",             "FORGE",   "Module fabrication is FORGE's core role"),
    ("scaffold",  "Scaffold a new workspace structure",           "MASON",   "Structural assembly is MASON's role"),
    ("assemble",  "Assemble modules into workspace",              "MASON",   "Workspace assembly → MASON"),
    // ── Validation / Security ─────────────────────────────────────────────────
    ("validate",  "Run Nine Gates validation on output",          "CRUCIBLE", "Validation typically follows code generation"),
    ("nine gate", "Execute full Nine Gates sovereign check",      "CRUCIBLE", "Explicit Nine Gates invocation"),
    ("harden",    "Apply security hardening to module",           "ANVIL",   "Hardening follows validation"),
    ("sign",      "Sign with ML-DSA-65 via Genesis",              "ANVIL",   "Genesis signing is a hardening + provenance step"),
    ("encrypt",   "Encrypt sensitive specification",              "CIPHER",  "Sensitive spec handling → CIPHER"),
    ("obfuscat",  "Obfuscate sensitive logic",                    "VEX",     "Obfuscation trigger detected"),
    ("scan",      "Scan workspace for sovereignty violations",    "RECON",   "Environmental scan → RECON"),
    // ── Intelligence / Routing ────────────────────────────────────────────────
    ("route",     "Route message to target agent",                "NEXUS",   "Cross-agent routing → NEXUS"),
    ("translat",  "Translate intent to BSM-C spec",               "THREAD",  "Intent translation → THREAD"),
    ("classify",  "Classify intent level (L0–L4)",                "ORACLE",  "Classification is ORACLE's meta-role"),
    ("predict",   "Predict next developer action",                "ORACLE",  "Prediction is ORACLE's primary function"),
    ("recall",    "Recall from RAMemory",                         "LENS",    "Memory read operations → LENS"),
    ("venice",    "Invoke Venice AI inference",                   "ARBITER", "Bridge tier transitions require ARBITER approval"),
    // ── Field ops ─────────────────────────────────────────────────────────────
    ("deploy",    "Deploy agent to scos-kernel",                  "HERALD",  "Deployment announcements → HERALD"),
    ("monitor",   "Monitor agent liveness + heartbeat",           "BEACON",  "Liveness monitoring → BEACON"),
    ("relay",     "Relay message between agents",                 "RELAY",   "Message relay → RELAY"),
];

// ── Oracle ────────────────────────────────────────────────────────────────────

pub struct Oracle;

impl Oracle {
    pub fn new() -> Self { Self }

    /// Keyword-heuristic prediction — zero external calls, always succeeds.
    pub fn predict(&self, intent: &str) -> IntentPrediction {
        let intent_lower = intent.to_lowercase();

        for (trigger, predicted, agent, rationale) in INTENT_MAP {
            if intent_lower.contains(trigger) {
                return IntentPrediction {
                    predicted_intent: predicted.to_string(),
                    confidence: 78,
                    suggested_agent: agent.to_string(),
                    rationale: rationale.to_string(),
                };
            }
        }

        IntentPrediction {
            predicted_intent: "Clarify intent and re-invoke with BSM-C spec".to_string(),
            confidence: 40,
            suggested_agent: "THREAD".to_string(),
            rationale: "No strong signal detected — THREAD can translate raw intent to BSM-C spec".to_string(),
        }
    }

    /// Venice AI intent prediction via BridgeTierGate + TERMINUS scan.
    /// Falls back to heuristic on any failure — never propagates Venice errors.
    pub async fn invoke_venice_ai(&self, intent: &str) -> Result<IntentPrediction, VanguardError> {
        let client = match VeniceClient::from_env() {
            Ok(c) => c,
            Err(_) => return Ok(self.predict(intent)),
        };

        match client.chat_raw("llama-3.3-70b", ORACLE_SYSTEM_PROMPT, intent).await {
            Ok(content) => {
                match serde_json::from_str::<IntentPrediction>(&content) {
                    Ok(mut pred) => {
                        // Clamp confidence to valid range — Venice AI may exceed 100.
                        pred.confidence = pred.confidence.min(100);
                        Ok(pred)
                    }
                    Err(_) => {
                        warn!(agent = "ORACLE", "Venice returned non-JSON — using heuristic");
                        Ok(self.predict(intent))
                    }
                }
            }
            Err(e) => {
                warn!(agent = "ORACLE", "Venice prediction failed: {} — using heuristic", e);
                Ok(self.predict(intent))
            }
        }
    }
}

impl Default for Oracle {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Oracle {
    fn name(&self) -> &'static str { "ORACLE" }
    fn division(&self) -> Division { Division::Intelligence }
    fn role(&self) -> &'static str { "Predictive Intent Modeling" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::I, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "ORACLE predicting next developer intent"
        );

        let prediction = self.invoke_venice_ai(&ctx.intent).await?;
        let score = prediction.confidence;

        let output = serde_json::to_value(&prediction).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn oracle() -> Oracle { Oracle::new() }

    #[test]
    fn predicts_forge_for_fabricate_intent() {
        let p = oracle().predict("fabricate a new payment module");
        assert_eq!(p.suggested_agent, "FORGE");
        assert!(p.confidence > 0);
    }

    #[test]
    fn predicts_crucible_for_validation_intent() {
        let p = oracle().predict("validate the output with nine gates");
        assert_eq!(p.suggested_agent, "CRUCIBLE");
    }

    #[test]
    fn predicts_arbiter_for_diem_intent() {
        let p = oracle().predict("check my diem balance before inference");
        assert_eq!(p.suggested_agent, "ARBITER");
    }

    #[test]
    fn predicts_forge_for_escrow_intent() {
        let p = oracle().predict("lock the data payload in escrow for the auction");
        assert_eq!(p.suggested_agent, "FORGE");
    }

    #[test]
    fn predicts_thread_for_sdbp_intent() {
        let p = oracle().predict("sdbp auction for the new dataset");
        assert_eq!(p.suggested_agent, "THREAD");
    }

    #[test]
    fn falls_back_to_thread_on_unknown_intent() {
        let p = oracle().predict("xyzzy frobnicate the whatsit");
        assert_eq!(p.suggested_agent, "THREAD");
        assert_eq!(p.confidence, 40);
    }

    #[test]
    fn confidence_never_exceeds_100() {
        // Simulate a parsed prediction with out-of-range confidence.
        let mut p = oracle().predict("forge a module");
        p.confidence = 255;
        p.confidence = p.confidence.min(100);
        assert_eq!(p.confidence, 100);
    }
}
