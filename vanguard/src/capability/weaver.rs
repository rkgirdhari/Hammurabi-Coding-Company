// WEAVER — Context Thread Integration
// Weaves context threads across agent invocations.
// Maintains a RAM-only thread registry — no disk persistence.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::info;
use uuid::Uuid;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

/// A single woven context thread carrying state across invocations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextThread {
    pub thread_id: Uuid,
    pub namespace: String,
    pub entries: Vec<ThreadEntry>,
    pub depth: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadEntry {
    pub agent: String,
    pub intent_summary: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// RAM-only thread store keyed by namespace.
pub struct Weaver {
    threads: std::sync::RwLock<HashMap<String, ContextThread>>,
}

impl Weaver {
    pub fn new() -> Self {
        Self {
            threads: std::sync::RwLock::new(HashMap::new()),
        }
    }

    /// Weave a new entry into the thread for the given namespace.
    pub fn weave(&self, namespace: &str, agent: &str, intent: &str) -> Result<ContextThread, VanguardError> {
        let mut store = self.threads.write().map_err(|_| {
            VanguardError::ContextThreadBroken("RwLock poisoned".to_string())
        })?;

        let thread = store.entry(namespace.to_string()).or_insert_with(|| ContextThread {
            thread_id: Uuid::new_v4(),
            namespace: namespace.to_string(),
            entries: Vec::new(),
            depth: 0,
        });

        thread.entries.push(ThreadEntry {
            agent: agent.to_string(),
            intent_summary: intent.chars().take(80).collect(),
            timestamp: chrono::Utc::now(),
        });
        thread.depth = thread.entries.len();

        Ok(thread.clone())
    }

    /// Read the current thread for a namespace (clone, not reference).
    pub fn read_thread(&self, namespace: &str) -> Option<ContextThread> {
        self.threads.read().ok()?.get(namespace).cloned()
    }
}

impl Default for Weaver {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Weaver {
    fn name(&self) -> &'static str { "WEAVER" }
    fn division(&self) -> Division { Division::Capability }
    fn role(&self) -> &'static str { "Context Thread Integration" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::I, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            namespace = %ctx.namespace,
            "WEAVER weaving context thread"
        );

        let thread = self.weave(&ctx.namespace, &ctx.caller_id, &ctx.intent)?;

        let output = serde_json::to_value(&thread).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
