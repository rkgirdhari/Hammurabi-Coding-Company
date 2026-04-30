// BOBBIN — Resource Spooling
// Manages resource allocation queues in RAM.
// No disk persistence. Allocation state is ephemeral.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use tracing::info;
use uuid::Uuid;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSlot {
    pub slot_id: Uuid,
    pub resource_type: String,
    pub capacity: usize,
    pub allocated: usize,
    pub namespace: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpoolStatus {
    pub queue_depth: usize,
    pub slots: Vec<ResourceSlot>,
    pub total_capacity: usize,
    pub total_allocated: usize,
    pub utilisation_pct: u8,
}

pub struct Bobbin {
    spool: std::sync::Mutex<VecDeque<ResourceSlot>>,
}

impl Bobbin {
    pub fn new() -> Self {
        let mut spool = VecDeque::new();
        // Pre-allocate default RAM resource slots
        spool.push_back(ResourceSlot {
            slot_id: Uuid::new_v4(),
            resource_type: "memory_mb".to_string(),
            capacity: 512,
            allocated: 0,
            namespace: "autarch.system".to_string(),
        });
        spool.push_back(ResourceSlot {
            slot_id: Uuid::new_v4(),
            resource_type: "agent_threads".to_string(),
            capacity: 30,
            allocated: 0,
            namespace: "autarch.vanguard".to_string(),
        });
        Self { spool: std::sync::Mutex::new(spool) }
    }

    /// Allocate `amount` units of `resource_type` for a namespace.
    pub fn allocate(&self, resource_type: &str, amount: usize, namespace: &str) -> Result<Uuid, VanguardError> {
        let mut spool = self.spool.lock().map_err(|_| {
            VanguardError::InvocationFailed {
                agent: "BOBBIN".to_string(),
                message: "Spool mutex poisoned".to_string(),
            }
        })?;

        let slot = spool.iter_mut()
            .find(|s| s.resource_type == resource_type && s.namespace == namespace);

        if let Some(slot) = slot {
            if slot.allocated + amount <= slot.capacity {
                slot.allocated += amount;
                return Ok(slot.slot_id);
            }
            return Err(VanguardError::InvocationFailed {
                agent: "BOBBIN".to_string(),
                message: format!("Insufficient capacity for '{}' in namespace '{}'", resource_type, namespace),
            });
        }

        // Create new slot
        let slot_id = Uuid::new_v4();
        spool.push_back(ResourceSlot {
            slot_id,
            resource_type: resource_type.to_string(),
            capacity: amount * 4,
            allocated: amount,
            namespace: namespace.to_string(),
        });
        Ok(slot_id)
    }

    /// Get current spool status.
    pub fn status(&self) -> Result<SpoolStatus, VanguardError> {
        let spool = self.spool.lock().map_err(|_| {
            VanguardError::InvocationFailed {
                agent: "BOBBIN".to_string(),
                message: "Spool mutex poisoned".to_string(),
            }
        })?;

        let slots: Vec<ResourceSlot> = spool.iter().cloned().collect();
        let total_capacity: usize = slots.iter().map(|s| s.capacity).sum();
        let total_allocated: usize = slots.iter().map(|s| s.allocated).sum();
        let utilisation_pct = if total_capacity == 0 { 0 }
            else { ((total_allocated * 100) / total_capacity).min(100) as u8 };

        Ok(SpoolStatus {
            queue_depth: spool.len(),
            slots,
            total_capacity,
            total_allocated,
            utilisation_pct,
        })
    }
}

impl Default for Bobbin {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Bobbin {
    fn name(&self) -> &'static str { "BOBBIN" }
    fn division(&self) -> Division { Division::Capability }
    fn role(&self) -> &'static str { "Resource Spooling" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::VII, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "BOBBIN reporting resource spool status"
        );

        let status = self.status()?;
        let score = 100u8.saturating_sub(status.utilisation_pct);

        let output = serde_json::to_value(&status).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
