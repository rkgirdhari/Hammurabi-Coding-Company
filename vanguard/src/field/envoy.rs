// ENVOY — Agent-to-Agent Messaging
// Division 6 — Field Operators
//
// ENVOY delivers structured messages between Vanguard agents.
// All messages are RAM-resident and ephemeral (Article II).
// Implements the A2A (Agent-to-Agent) sovereign messaging protocol.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tracing::info;
use uuid::Uuid;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct A2AMessage {
    pub message_id: Uuid,
    pub from_agent: String,
    pub to_agent: String,
    pub payload: String,
    pub trace_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvoyReceipt {
    pub message_id: Uuid,
    pub from_agent: String,
    pub to_agent: String,
    pub delivered: bool,
}

pub struct Envoy {
    /// In-box keyed by target agent name.
    inbox: Arc<Mutex<HashMap<String, Vec<A2AMessage>>>>,
}

impl Envoy {
    pub fn new() -> Self {
        Self { inbox: Arc::new(Mutex::new(HashMap::new())) }
    }

    /// Send a message from `from_agent` to `to_agent`.
    pub fn send(&self, from_agent: &str, to_agent: &str, payload: &str, trace_id: Uuid) -> EnvoyReceipt {
        let msg = A2AMessage {
            message_id: Uuid::new_v4(),
            from_agent: from_agent.to_string(),
            to_agent: to_agent.to_string(),
            payload: payload.to_string(),
            trace_id,
        };
        let receipt = EnvoyReceipt {
            message_id: msg.message_id,
            from_agent: from_agent.to_string(),
            to_agent: to_agent.to_string(),
            delivered: true,
        };

        let mut inbox = self.inbox.lock().unwrap_or_else(|e| e.into_inner());
        inbox.entry(to_agent.to_string()).or_default().push(msg);
        receipt
    }

    /// Read all pending messages for an agent (drains the inbox).
    pub fn receive(&self, agent_name: &str) -> Vec<A2AMessage> {
        let mut inbox = self.inbox.lock().unwrap_or_else(|e| e.into_inner());
        inbox.remove(agent_name).unwrap_or_default()
    }
}

impl Default for Envoy { fn default() -> Self { Self::new() } }

#[async_trait]
impl VanguardAgent for Envoy {
    fn name(&self) -> &'static str { "ENVOY" }
    fn division(&self) -> Division { Division::Field }
    fn role(&self) -> &'static str { "Agent-to-Agent Messaging" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::IV, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(trace_id = %ctx.trace_id, agent = self.name(), "ENVOY dispatching A2A message");

        let to_agent = ctx.metadata.get("to_agent").cloned().unwrap_or_else(|| "ORACLE".to_string());
        let receipt = self.send(&ctx.caller_id, &to_agent, &ctx.intent, ctx.trace_id);

        let output = serde_json::to_value(&receipt).map_err(|e| VanguardError::SerializationError(e.to_string()))?;
        Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}
