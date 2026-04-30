#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// BSM-C Marker: eduba.library
// Namespace: eduba-library
// Stage: L0→L1
// AUTARCH Sovereign — Eduba Library crate root (BSM-C v7.0.0)
// Librarian Code Auditor + Semantic Memory Layer

#[cfg(feature = "auditor")]
pub mod auditor;
pub mod memory;
pub mod providence;
