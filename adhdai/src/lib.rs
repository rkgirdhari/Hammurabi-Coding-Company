#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
/// ADHDAI — Burst Engine
///
/// The ADHD-AI system optimizes for hyperfocus burst sessions.
/// It manages task switching, focus windows, and cognitive load balancing.
/// All session data is RAM-only — Zero-Trace compliant.

pub mod burst;
pub mod focus;
pub mod scheduler;
pub mod throttler;

pub use burst::BurstEngine;
pub use focus::FocusMode;
pub use scheduler::BurstScheduler;
pub use throttler::BurstThrottler;
