// RELAY — Message Relay Forwarder
// Division 6 — Field Operators
//
// RELAY buffers and re-delivers messages when the target agent is
// temporarily unavailable. Implements a simple RAM-only dead-letter
// queue with configurable retry count.
//
// Zero-Trace: all buffered messages are RAM-only (Article II).
// Messages that exceed max_retries are dropped with an audit log entry.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tracing::{info, warn};
use uuid::Uuid;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

const MAX_RETRIES: u8 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelayEntry {
    pub entry_id: Uuid,
    pub target_agent: String,
    pub payload: String,
    pub attempts: u8,
    pub trace_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelayStatus {
    pub queued: usize,
    pub dropped: usize,
    pub bsm_marker: String,
}

pub struct Relay {
    queue: Arc<Mutex<VecDeque<RelayEntry>>>,
    dropped: Arc<Mutex<usize>>,
}

impl Relay {
    pub fn new() -> Self {
        Self {
            queue: Arc::new(Mutex::new(VecDeque::new())),
            dropped: Arc::new(Mutex::new(0)),
        }
    }

    /// Enqueue a message for relay delivery.
    pub fn enqueue(&self, target_agent: &str, payload: &str, trace_id: Uuid) -> Uuid {
        let entry = RelayEntry {
            entry_id: Uuid::new_v4(),
            target_agent: target_agent.to_string(),
            payload: payload.to_string(),
            attempts: 0,
            trace_id,
        };
        let id = entry.entry_id;
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        q.push_back(entry);
        id
    }

    /// Attempt delivery; increment retry counter. Drops if over max.
    pub fn attempt_delivery(&self, entry_id: Uuid) -> bool {
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = q.iter_mut().find(|e| e.entry_id == entry_id) {
            entry.attempts += 1;
            if entry.attempts >= MAX_RETRIES {
                warn!(entry_id = %entry_id, "RELAY: max retries exceeded — dropping message");
                let dropped_id = entry_id;
                drop(q);
                let mut q2 = self.queue.lock().unwrap_or_else(|e| e.into_inner());
                q2.retain(|e| e.entry_id != dropped_id);
                let mut d = self.dropped.lock().unwrap_or_else(|e| e.into_inner());
                *d += 1;
                return false;
            }
            return true;
        }
        false
    }

    pub fn status(&self) -> RelayStatus {
        let q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        let dropped = *self.dropped.lock().unwrap_or_else(|e| e.into_inner());
        RelayStatus {
            queued: q.len(),
            dropped,
            bsm_marker: "BSM-CODE:relay:status:autarch".to_string(),
        }
    }
}

impl Default for Relay { fn default() -> Self { Self::new() } }

#[async_trait]
impl VanguardAgent for Relay {
    fn name(&self) -> &'static str { "RELAY" }
    fn division(&self) -> Division { Division::Field }
    fn role(&self) -> &'static str { "Message Relay Forwarder" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::II, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(trace_id = %ctx.trace_id, agent = self.name(), "RELAY reporting queue status");

        let status = self.status();
        let output = serde_json::to_value(&status).map_err(|e| VanguardError::SerializationError(e.to_string()))?;
        Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}
