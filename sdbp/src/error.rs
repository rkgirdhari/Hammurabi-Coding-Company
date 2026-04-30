// AUTARCH Sovereign — SDBP Error Types
// Article VI: Sovereign Data Rights — all errors surface without telemetry leakage.
// Zero-Trace: error messages must not embed sensitive participant data.

use thiserror::Error;
use uuid::Uuid;

/// Top-level error type for the Sovereign Data Brokerage Protocol.
#[derive(Debug, Error)]
pub enum SdbpError {
    // ── Auction errors ─────────────────────────────────────────────────────────
    #[error("auction {0} not found")]
    AuctionNotFound(Uuid),

    #[error("auction {0} is not open for bidding")]
    AuctionNotOpen(Uuid),

    #[error("auction {0} is not in reveal phase")]
    AuctionNotInRevealPhase(Uuid),

    #[error("auction {0} has already been closed")]
    AuctionAlreadyClosed(Uuid),

    #[error("auction {0} has no bids; cannot close")]
    AuctionNoBids(Uuid),

    #[error("bid {0} not found")]
    BidNotFound(Uuid),

    #[error("bid {0} has already been revealed")]
    BidAlreadyRevealed(Uuid),

    #[error("commitment verification failed for bid {0}: revealed values do not match commitment")]
    CommitmentMismatch(Uuid),

    #[error("reserve price not met for auction {0}")]
    ReservePriceNotMet(Uuid),

    #[error("token type mismatch: auction uses {expected}, bid uses {provided}")]
    TokenTypeMismatch { expected: String, provided: String },

    // ── BRFP errors ────────────────────────────────────────────────────────────
    #[error("proposal {0} not found")]
    ProposalNotFound(Uuid),

    #[error("proposal {0} is not open for responses")]
    ProposalNotOpen(Uuid),

    #[error("proposal {0} has already been finalized")]
    ProposalAlreadyFinalized(Uuid),

    #[error("offer {0} not found")]
    OfferNotFound(Uuid),

    #[error("offer {0} does not belong to proposal {1}")]
    OfferProposalMismatch(Uuid, Uuid),

    #[error("no matching offers found for proposal {0}")]
    NoMatchingOffers(Uuid),

    // ── Commitment / ZK errors ─────────────────────────────────────────────────
    #[error("invalid commitment format: must be a 64-character hex string")]
    InvalidCommitmentFormat,

    #[error("nonce must not be empty")]
    EmptyNonce,

    #[error("commitment {0} not found in registry")]
    CommitmentNotFound(String),

    #[error("commitment {0}…  already registered — replay / double-submit detected")]
    DuplicateCommitment(String),

    // ── Token errors ───────────────────────────────────────────────────────────
    #[error("insufficient balance: required {required}, available {available}")]
    InsufficientBalance { required: u64, available: u64 },

    #[error("token ledger entry not found for participant")]
    LedgerEntryNotFound,

    #[error("token amount overflow during arithmetic")]
    TokenAmountOverflow,

    #[error("unknown token type: {0}")]
    UnknownTokenType(String),

    // ── Settlement errors ──────────────────────────────────────────────────────
    #[error("settlement {0} not found")]
    SettlementNotFound(Uuid),

    #[error("settlement {0} has already been executed")]
    SettlementAlreadyExecuted(Uuid),

    #[error("settlement failed: {reason}")]
    SettlementFailed { reason: String },

    // ── Asset / sovereignty errors ─────────────────────────────────────────────
    #[error("data asset {0} is not marked zero-trace; AUTARCH policy forbids brokering non-zero-trace assets")]
    AssetNotZeroTrace(Uuid),

    #[error("sovereignty class {class} is below minimum required class {minimum} for this operation")]
    SovereigntyClassTooLow { class: u8, minimum: u8 },

    #[error("asset hash verification failed for asset {0}")]
    AssetHashMismatch(Uuid),

    // ── Protocol / internal errors ─────────────────────────────────────────────
    #[error("protocol state error: {0}")]
    ProtocolState(String),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    // ── Sovereignty enforcement errors (BSM-C v7.0.0 FM gates) ───────────────
    #[error("kernel not ready: FM-2 boot gate has not been cleared")]
    KernelNotReady,

    #[error("session not active: participant {0} has not registered a sovereign session")]
    SessionNotActive(String),

    #[error("receipt seal mismatch: SHA-3 integrity check failed for settlement {0}")]
    ReceiptSealMismatch(Uuid),

    #[error("audit log corrupt: Merkle chain verification failed")]
    AuditLogCorrupt,

    #[error("signature missing: ML-DSA-65 signature required but absent")]
    SignatureMissing,

    // ── Payload escrow errors (AES-256-GCM Atomic Escrow) ─────────────────────
    #[error("payload escrow error: {0}")]
    Payload(#[from] crate::payload::PayloadError),
}
