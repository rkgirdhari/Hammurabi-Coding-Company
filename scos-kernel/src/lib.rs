// AUTARCH HammurabiSCOS — scos-kernel crate root
// BSM-C Marker: scos.kernel
//
// FM-2: scos.kernel.init() must succeed before any process is scheduled.
//
// Module map:
//   axioms     — Article X axiom checker (9 axioms, AxiomClearance proof token)
//   kernel     — KernelState machine, SovereignKernel::init() (FM-2 gate)
//   session    — SovereignToken, KernelSession, TokenPurpose
//   scheduler  — SovereignScheduler, ProcessId, ProcessEntry (X.1, X.9)
//   ipc        — IpcBus, IpcMessage (X.3, X.8)
//   heartbeat  — HeartbeatMonitor, HeartbeatEntry (X.9)
//   panic      — KernelPanic, PanicReport (X.7)

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

pub mod axioms;
pub mod heartbeat;
pub mod ipc;
pub mod kernel;
pub mod panic;
pub mod scheduler;
pub mod session;

// ── Re-exports ────────────────────────────────────────────────────────────────
// Flat re-export of the most commonly used types.

pub use axioms::{AxiomChecker, AxiomClearance, AxiomId, AxiomResult, AxiomViolation};
pub use heartbeat::{HeartbeatError, HeartbeatMonitor, epoch_ms, DEFAULT_PULSE_INTERVAL_MS};
pub use ipc::{IpcBus, IpcError, IpcMessage};
pub use kernel::{KernelError, KernelReady, KernelState, SovereignKernel, TerminusReason};
pub use panic::{KernelPanic, PanicError, PanicReport};
pub use scheduler::{
    ProcessEntry, ProcessId, ProcessPriority, ProcessStatus, SchedulerError, SovereignScheduler,
    MAX_CONSECUTIVE_TICKS,
};
pub use session::{KernelSession, SessionError, SovereignToken, TokenPurpose};
