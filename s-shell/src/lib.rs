// AUTARCH HammurabiSCOS — S-Shell Library Root
// BSM-C Marker: shell.lib
//
// Public API surface for the s-shell crate.
// All sovereign runtime state flows through SovereignShell.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::panic)]

pub mod banner;
pub mod commands;
pub mod repl;
pub mod shell;

// Flat re-exports for convenience.
pub use shell::{OutputFormat, SovereignShell};
