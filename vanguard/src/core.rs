// AUTARCH Sovereign — Vanguard Core Runtime
// BSM-C v7.0.0 · FM-2 Gate: kernel handshake required before agent spawns.
//
// Manages the full lifecycle of a Vanguard agent instance:
//   Born → Ready → Running → Suspended → Terminated
//
// Article X.1 — every sovereign process must be scheduled through the kernel.
// Article X.5 — the heartbeat tick proves agent liveness to the kernel.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    Division, VanguardError,
    identity::{AgentId, AgentPersonhood},
};

// ── AgentState ────────────────────────────────────────────────────────────────

/// Lifecycle state of a Vanguard agent instance.
///
/// Transitions:
/// ```text
///   Born ──► Ready ──► Running ──► Suspended ──► Running
///                  └──► Terminated (from any state)
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentState {
    /// Agent allocated but identity not yet sealed.  Initial state.
    Born,
    /// Identity sealed, kernel handshake passed — ready to receive intent.
    Ready,
    /// Actively processing an intent vector.
    Running,
    /// Temporarily paused — can be resumed without re-spawning.
    Suspended,
    /// Permanently stopped — cannot be restarted; must be re-spawned.
    Terminated,
}

impl std::fmt::Display for AgentState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            AgentState::Born       => "Born",
            AgentState::Ready      => "Ready",
            AgentState::Running    => "Running",
            AgentState::Suspended  => "Suspended",
            AgentState::Terminated => "Terminated",
        };
        write!(f, "{s}")
    }
}

// ── AgentRuntime ──────────────────────────────────────────────────────────────

/// Live runtime record for a single Vanguard agent instance.
///
/// Tracks state, heartbeat, and the sealed `AgentPersonhood`.
/// All fields are RAM-only — Zero-Trace compliant.
#[derive(Debug, Serialize, Deserialize)]
pub struct AgentRuntime {
    pub agent_id: AgentId,
    pub name: String,
    pub division: Division,
    pub state: AgentState,
    pub personhood: AgentPersonhood,
    pub spawned_at: DateTime<Utc>,
    pub last_heartbeat: DateTime<Utc>,
    /// Monotonically increasing tick counter (Article X.5).
    pub heartbeat_tick: u64,
    /// FM-2: was the kernel ready at spawn time?
    pub kernel_ready_at_spawn: bool,
}

impl AgentRuntime {
    /// Transition → Ready.  Seals the identity and confirms kernel handshake.
    ///
    /// # FM-2 Gate
    ///
    /// `kernel_ready` must be `true` for the transition to proceed.
    /// Returns `Err(KernelNotReady)` if the gate is blocked.
    pub fn spawn(
        personhood: AgentPersonhood,
        kernel_ready: bool,
    ) -> Result<Self, VanguardError> {
        // FM-2 kernel gate.
        if !kernel_ready {
            return Err(VanguardError::KernelNotReady {
                agent: personhood.name.clone(),
            });
        }

        // FM-1: verify identity seal before allowing spawn.
        if !personhood.verify_seal() {
            return Err(VanguardError::IdentityNotBound {
                agent: personhood.name.clone(),
            });
        }

        let now = Utc::now();
        tracing::info!(
            agent_id = %personhood.agent_id,
            name = %personhood.name,
            "AgentRuntime: FM-2 passed — agent spawned into Ready state"
        );

        Ok(Self {
            agent_id: personhood.agent_id,
            name: personhood.name.clone(),
            division: personhood.division,
            state: AgentState::Ready,
            personhood,
            spawned_at: now,
            last_heartbeat: now,
            heartbeat_tick: 0,
            kernel_ready_at_spawn: true,
        })
    }

    /// Transition Ready → Running.
    pub fn start_running(&mut self) -> Result<(), VanguardError> {
        match self.state {
            AgentState::Ready | AgentState::Suspended => {
                self.state = AgentState::Running;
                tracing::debug!(name = %self.name, "AgentRuntime: → Running");
                Ok(())
            }
            _ => Err(VanguardError::InvocationFailed {
                agent: self.name.clone(),
                message: format!("Cannot start from state {}", self.state),
            }),
        }
    }

    /// Transition Running → Suspended.
    pub fn suspend(&mut self) -> Result<(), VanguardError> {
        match self.state {
            AgentState::Running => {
                self.state = AgentState::Suspended;
                tracing::debug!(name = %self.name, "AgentRuntime: → Suspended");
                Ok(())
            }
            _ => Err(VanguardError::InvocationFailed {
                agent: self.name.clone(),
                message: format!("Cannot suspend from state {}", self.state),
            }),
        }
    }

    /// Transition Suspended → Running (resume).
    pub fn resume(&mut self) -> Result<(), VanguardError> {
        self.start_running()
    }

    /// Transition any → Terminated (irreversible).
    pub fn halt(&mut self) {
        tracing::info!(name = %self.name, state = %self.state, "AgentRuntime: → Terminated");
        self.state = AgentState::Terminated;
    }

    /// Increment heartbeat tick and update last-heartbeat timestamp (Article X.5).
    pub fn tick_heartbeat(&mut self) {
        self.heartbeat_tick = self.heartbeat_tick.wrapping_add(1);
        self.last_heartbeat = Utc::now();
    }

    /// True if the agent is alive (not terminated).
    pub fn is_alive(&self) -> bool {
        self.state != AgentState::Terminated
    }
}

// ── AgentRuntimeTable ─────────────────────────────────────────────────────────

/// Registry of all live `AgentRuntime` instances, keyed by `AgentId`.
///
/// Lives entirely in RAM — Zero-Trace compliant.
pub struct AgentRuntimeTable {
    runtimes: HashMap<AgentId, AgentRuntime>,
}

impl AgentRuntimeTable {
    pub fn new() -> Self {
        Self { runtimes: HashMap::new() }
    }

    /// Spawn a new agent runtime and insert it into the table.
    pub fn spawn(
        &mut self,
        personhood: AgentPersonhood,
        kernel_ready: bool,
    ) -> Result<AgentId, VanguardError> {
        let rt = AgentRuntime::spawn(personhood, kernel_ready)?;
        let id = rt.agent_id;
        self.runtimes.insert(id, rt);
        Ok(id)
    }

    /// Get an immutable reference to a runtime by AgentId.
    pub fn get(&self, id: &AgentId) -> Option<&AgentRuntime> {
        self.runtimes.get(id)
    }

    /// Get a mutable reference to a runtime by AgentId.
    pub fn get_mut(&mut self, id: &AgentId) -> Option<&mut AgentRuntime> {
        self.runtimes.get_mut(id)
    }

    /// Halt (terminate) an agent by AgentId.
    pub fn halt(&mut self, id: &AgentId) -> Result<(), VanguardError> {
        match self.runtimes.get_mut(id) {
            Some(rt) => { rt.halt(); Ok(()) }
            None => Err(VanguardError::AgentNotFound { name: id.to_string() }),
        }
    }

    /// Suspend a running agent.
    pub fn suspend(&mut self, id: &AgentId) -> Result<(), VanguardError> {
        match self.runtimes.get_mut(id) {
            Some(rt) => rt.suspend(),
            None => Err(VanguardError::AgentNotFound { name: id.to_string() }),
        }
    }

    /// Resume a suspended agent.
    pub fn resume(&mut self, id: &AgentId) -> Result<(), VanguardError> {
        match self.runtimes.get_mut(id) {
            Some(rt) => rt.resume(),
            None => Err(VanguardError::AgentNotFound { name: id.to_string() }),
        }
    }

    /// Tick the heartbeat on all live runtimes.
    pub fn tick_all(&mut self) {
        for rt in self.runtimes.values_mut() {
            if rt.is_alive() {
                rt.tick_heartbeat();
            }
        }
    }

    /// Enumerate all live runtimes (not Terminated).
    pub fn live(&self) -> Vec<&AgentRuntime> {
        self.runtimes.values().filter(|rt| rt.is_alive()).collect()
    }

    /// Count of live runtimes.
    pub fn live_count(&self) -> usize {
        self.runtimes.values().filter(|rt| rt.is_alive()).count()
    }

    /// Count of all runtimes (including Terminated).
    pub fn total(&self) -> usize {
        self.runtimes.len()
    }
}

impl Default for AgentRuntimeTable {
    fn default() -> Self {
        Self::new()
    }
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use scos_kernel::{SovereignToken, TokenPurpose};
    use uuid::Uuid;

    fn make_personhood(name: &str) -> AgentPersonhood {
        let token = SovereignToken {
            token_id: Uuid::new_v4().to_string(),
            purpose: TokenPurpose::ProcessSpawn,
            session_id: Uuid::new_v4().to_string(),
            process_id: Uuid::new_v4().to_string(),
            payload_sha3: "a".repeat(64),
            signature: vec![],
        };
        AgentPersonhood::for_test(name, Division::Intelligence, token)
    }

    #[test]
    fn spawn_with_kernel_ready_succeeds() {
        let p = make_personhood("ORACLE");
        let rt = AgentRuntime::spawn(p, true).unwrap();
        assert_eq!(rt.state, AgentState::Ready);
        assert!(rt.kernel_ready_at_spawn);
    }

    #[test]
    fn spawn_with_kernel_not_ready_fails() {
        let p = make_personhood("ORACLE");
        let result = AgentRuntime::spawn(p, false);
        assert!(matches!(result, Err(VanguardError::KernelNotReady { .. })));
    }

    #[test]
    fn state_transitions_happy_path() {
        let p = make_personhood("NEXUS");
        let mut rt = AgentRuntime::spawn(p, true).unwrap();
        assert_eq!(rt.state, AgentState::Ready);

        rt.start_running().unwrap();
        assert_eq!(rt.state, AgentState::Running);

        rt.suspend().unwrap();
        assert_eq!(rt.state, AgentState::Suspended);

        rt.resume().unwrap();
        assert_eq!(rt.state, AgentState::Running);

        rt.halt();
        assert_eq!(rt.state, AgentState::Terminated);
        assert!(!rt.is_alive());
    }

    #[test]
    fn heartbeat_tick_increments() {
        let p = make_personhood("BEACON");
        let mut rt = AgentRuntime::spawn(p, true).unwrap();
        rt.tick_heartbeat();
        rt.tick_heartbeat();
        assert_eq!(rt.heartbeat_tick, 2);
    }

    #[test]
    fn runtime_table_spawn_halt_live_count() {
        let mut table = AgentRuntimeTable::new();
        let id1 = table.spawn(make_personhood("ARBITER"), true).unwrap();
        let _id2 = table.spawn(make_personhood("NEXUS"),   true).unwrap();
        assert_eq!(table.live_count(), 2);

        table.halt(&id1).unwrap();
        assert_eq!(table.live_count(), 1);
        assert_eq!(table.total(), 2);
    }
}
