// PROXY — Request Delegation
// Division 6 — Field Operators
//
// PROXY intercepts inbound requests and delegates them to the correct
// internal subsystem. Acts as the sovereign gateway — enforcing
// Zero-Trace (Article II) before any delegation occurs.
//
// PROXY never forwards requests to external services without whitelist
// authorisation (Article II — `zero_trace.whitelist()`).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyDecision {
    pub original_intent: String,
    pub delegated_to: String,
    pub reason: String,
    pub sovereign: bool,
    pub bsm_marker: String,
}

const DELEGATE_MAP: &[(&str, &str, &str)] = &[
    ("compile",   "FORGE",    "Code generation delegation"),
    ("validate",  "CRUCIBLE", "Nine Gates validation delegation"),
    ("sign",      "ANVIL",    "Artifact signing delegation"),
    ("encrypt",   "CIPHER",   "Encryption delegation"),
    ("analyse",   "PRISM",    "Semantic analysis delegation"),
    ("route",     "NEXUS",    "Cross-agent routing delegation"),
    ("scan",      "RECON",    "Reconnaissance delegation"),
    ("broadcast", "HERALD",   "Broadcast notification delegation"),
    ("message",   "ENVOY",    "A2A messaging delegation"),
];

pub struct Proxy;

impl Proxy {
    pub fn new() -> Self { Self }

    pub fn delegate(&self, intent: &str, namespace: &str) -> ProxyDecision {
        let lower = intent.to_lowercase();

        for (kw, target, reason) in DELEGATE_MAP {
            if lower.contains(kw) {
                let bsm_marker = format!("BSM-CODE:proxy:delegate:{namespace}→{target}");
                return ProxyDecision {
                    original_intent: intent.to_string(),
                    delegated_to: target.to_string(),
                    reason: reason.to_string(),
                    sovereign: true,
                    bsm_marker,
                };
            }
        }

        let bsm_marker = format!("BSM-CODE:proxy:passthrough:{namespace}");
        ProxyDecision {
            original_intent: intent.to_string(),
            delegated_to: "ORACLE".to_string(),
            reason: "No specific delegation pattern — falling back to ORACLE".to_string(),
            sovereign: true,
            bsm_marker,
        }
    }
}

impl Default for Proxy { fn default() -> Self { Self::new() } }

#[async_trait]
impl VanguardAgent for Proxy {
    fn name(&self) -> &'static str { "PROXY" }
    fn division(&self) -> Division { Division::Field }
    fn role(&self) -> &'static str { "Sovereign Request Delegation" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::II, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(trace_id = %ctx.trace_id, agent = self.name(), "PROXY delegating request");

        let decision = self.delegate(&ctx.intent, &ctx.namespace);
        let output = serde_json::to_value(&decision).map_err(|e| VanguardError::SerializationError(e.to_string()))?;
        Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}
