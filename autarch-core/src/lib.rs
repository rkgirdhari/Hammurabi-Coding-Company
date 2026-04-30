#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

pub mod bsm_c;
pub mod network;
pub mod nine_gates;
pub mod ramg;
pub mod sovereignty;
pub mod venice;

pub use bsm_c::compiler::{BsmCCompiler, CompilerOutput};
pub use bsm_c::crystal::{BsmMarker, CrystalEngine, CrystalOutput, L1Descriptor, FeatureDescriptor, InfraDescriptor};
pub use bsm_c::fold::{FoldEntry, FoldError, FoldState, Foldable};
pub use bsm_c::forensics::{EventSeverity, ForensicEntry, ForensicError, ForensicLedger};
pub use bsm_c::hourglass::{CommonsAsset, Hourglass, HourglassError, PurgeReceipt, SandState};
pub use bsm_c::providence::{ProvenanceChain, ProvenanceNode};
pub use bsm_c::sovereignty_points::SovereigntyPoint;
pub use network::{NetworkGuard, NetworkTier, NetworkError, NetworkAuditRecord};
pub use nine_gates::{Gate, GateResult, GauntletResult, NineGatesCompliant};
pub use nine_gates::registry::NamespaceRegistry;
pub use sovereignty::{init as sovereignty_init, SovereignSession, SovereignInitError};
