#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// Crucible — Nine Gates Validator (library interface)
// BSM-C Marker: crucible.validate()
// Zero-Trace: no disk writes, pure validation (Article II).

pub mod gates;
pub mod report;
pub mod validators;

pub use gates::{GateRunner, GateResult, Violation, Severity};
pub use report::ValidationReport;
