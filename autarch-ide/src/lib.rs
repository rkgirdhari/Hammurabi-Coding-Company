#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// AUTARCH Sovereign IDE — BSM-C v7.0.0 E2E IDE
// "The IDE that builds itself, to build everything else."
//
// This crate orchestrates the full L0→L4 pipeline:
//   L0: Raw developer intent (text)
//   L1: Structured schema (.autarch.yaml)  ← ramgenie.intent.parse()
//   L2: BSM-CODE markers                   ← bsm_c.crystallize()
//   L3: Sovereign Rust workspace            ← forge.compile()
//   L4: Validated + signed artifact         ← crucible.validate() + genesis.sign()
//
// Zero-Trace: all intermediate state is RAM-only (Article II)
// Article VIII: all errors return SovereignIdeError, never panic
// Article IX: every output artifact signed with ML-DSA-65 + SHA-3-256 + Merkle log (NIST FIPS 204/202)

pub mod boot;
pub mod pipeline;

pub use boot::{dev_boot, prod_boot, print_boot_banner};
pub use pipeline::{GateResultRepr, IdePipeline, PipelineOutput, SovereignIdeError};
