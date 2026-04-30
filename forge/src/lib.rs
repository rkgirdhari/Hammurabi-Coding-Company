#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// Forge — L2 BSM Markers → L3 Stack Binding
//
// The Forge compiler takes the ordered BSM marker sequence produced by
// CrystalEngine and generates a sovereign Rust workspace:
//   - Cargo.toml (workspace or crate manifest)
//   - src/lib.rs  (sovereign library entry)
//   - src/main.rs (sovereign binary entry)
//   - Feature flags: zero-trace, no-telemetry, hardware-keys on every crate
//
// BSM-C Marker: forge.compile()
//
// Zero-Trace: GeneratedWorkspace lives entirely in RAM until write() is
// called — callers control if/when files reach disk (Article II).
// Article VIII: all errors return ForgeError, never panic.

pub mod compiler;
pub mod manifest;
pub mod optimizer;
pub mod workspace;

pub use compiler::{Compiler, ForgeError};
pub use manifest::{ForgeManifest, ManifestEntry};
pub use workspace::{WorkspaceSpec, CrateSpec, FileSpec};
