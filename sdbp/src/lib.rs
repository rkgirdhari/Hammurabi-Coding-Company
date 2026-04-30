#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// AUTARCH Sovereign OS — Sovereign Data Brokerage Protocol (SDBP)
// ─────────────────────────────────────────────────────────────────────────────
// Constitutional basis: Article VI — Sovereign Data Rights
//
// Zero-Trace constraints:
//   - All sensitive state lives in RAM only.
//   - No telemetry, no external analytics, no disk persistence of participant data.
//   - `thiserror`-only errors; no `panic!` in library code.
//
// Feature flags:
//   zero-trace   — (default) compile-time marker; enforced at runtime by asset checks.
//   no-telemetry — (default) compile-time marker; suppresses any outbound calls.
// ─────────────────────────────────────────────────────────────────────────────

// Module declarations
pub mod ad_market;
pub mod blind_auction;
pub mod brfp;
pub mod commitment;
pub mod error;
pub mod payload;
pub mod protocol;
pub mod sap;
pub mod session;
pub mod settlement;
pub mod token;
pub mod types;

// ── Re-exports — primary public surface ───────────────────────────────────────

/// Top-level protocol orchestrator — start here.
pub use protocol::SdbpProtocol;
pub use sap::{
    verify_dedicated_vendor_bid, AnonymousQualityProof, DedicatedVendorAcceptance,
    DedicatedVendorBid, DedicatedVendorPolicy, SapPolicyError, WalletAttestation,
};

/// Error type used across all SDBP operations.
pub use error::SdbpError;

/// Core domain types.
pub use types::{
    AuctionId, Bid, BidId, BidPhase, DataAsset, DataCategory, DataOffer, DataRequirements,
    DataRequirements as RfpRequirements, // ergonomic alias
    OfferId, ParticipantId, Proposal, ProposalId, ProposalPhase, SettlementId, SourceKind,
    TokenAmount, TokenType, TransactionReceipt,
};

/// Commitment utilities (available for advanced callers that build commitments externally).
pub use commitment::{compute_bid_commitment, verify_bid_commitment};

/// AES-256-GCM atomic payload escrow — lock, hold, release.
pub use payload::{lock as payload_lock, unlock as payload_unlock, EncryptedPayload, EscrowKey, PayloadEscrow};

/// Session DTO for CLI state persistence between invocations.
pub use session::CliSessionState;

/// Token mechanics (available for balance queries outside the protocol facade).
pub use token::TokenMechanics;

/// Sovereign Data Brokerage Protocol (SDBP) V1.0 — Project HERALD-BRFP.
/// Intent types, ZK attestation, audit requests, consent, and settlement splits.
/// Split law: 90% User Wallet / 10% Infrastructure (u64 cents, no f64).
pub use ad_market::{
    AdConsent, AdMarketError, AuditRequest, IntentType, SapSplit, SdbpConsent, SdbpSplit, ZKProof,
    settle_intent, settle_sdbp_intent, settle_tool_adoption,
    SDBP_DENOMINATOR, SDBP_PLATFORM_SHARE, SDBP_USER_SHARE,
};

// ── Prelude ────────────────────────────────────────────────────────────────────

/// Convenience re-export group — `use sdbp::prelude::*;`
pub mod prelude {
    pub use crate::{
        compute_bid_commitment, verify_bid_commitment, DataAsset, DataCategory, DataOffer,
        DataRequirements, SdbpError, SdbpProtocol, TokenAmount, TokenType, TransactionReceipt,
    };
}

// ── Compile-time feature assertions ───────────────────────────────────────────

/// Statically verify that the crate was compiled with both mandatory AUTARCH
/// feature flags.  This is a doc-test that will fail if features are missing.
///
/// ```rust
/// // Both features must be enabled in AUTARCH OS builds.
/// #[cfg(all(feature = "zero-trace", feature = "no-telemetry"))]
/// fn autarch_policy_satisfied() {}
/// #[cfg(not(all(feature = "zero-trace", feature = "no-telemetry")))]
/// compile_error!("AUTARCH policy: sdbp must be compiled with zero-trace and no-telemetry features");
/// ```
pub struct _CompileTimeFeatureCheck;
