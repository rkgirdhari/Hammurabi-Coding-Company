#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// RAMGenie — L0 Intent Parser + RAMemory System
//
// Pipeline position: L0 (raw intent) → L1 (structured schema)
//
// BSM-C Markers implemented here:
//   ramgenie.intent.parse()   — raw text → L1Schema
//   memory.recall()           — recall similar past schemas from RAM
//
// Zero-Trace: all state is RAM-only, no disk writes (Article II)
// Article VIII: all errors return Result<_, ParseError>, never panic

pub mod diem_gate;
pub mod intent;
pub mod memory;

pub use diem_gate::{
    compute_diem_mint, BurnCommitment, DiemGate, DiemGateError, DiemReservation, StakeRecord,
    DIEM_PER_INFERENCE,
};
pub use intent::parser::{
    EntityDef, FeatureDef, FieldDef, InfraSpec, IntentParser, L1Schema, ParseError,
};
pub use memory::recall::{CodePattern, RAMemory};
