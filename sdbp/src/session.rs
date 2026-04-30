// AUTARCH Sovereign — SDBP CLI Session State (DTO / Snapshot Layer)
// BSM-C v7.0.0: CliSessionState is the serializable bridge between process
// invocations.  It is a flat, denormalized snapshot — NOT the live protocol.
//
// Design (State Snapshot / DTO pattern):
//   ┌──────────────┐  into_cli_session()   ┌─────────────────┐
//   │ SdbpProtocol │ ──────────────────→   │ CliSessionState │ → JSON file
//   │  (RAM-only)  │ ←──────────────────   │  (serializable) │ ← JSON file
//   └──────────────┘  restore_from_session └─────────────────┘
//
// Trade-offs accepted (documented per user guidance):
//   - Reconstruction Tax: restore_from_session() injects state directly into
//     internal HashMaps via restore_*() bypass methods, skipping phase guards.
//   - Single-writer: no file locking — concurrent CLI invocations will race.
//     Sovereign architects run one command at a time.
//   - Crash safety: a crash between command execution and file save leaves
//     the session at the pre-command snapshot.  Re-run to recover.
//
// Zero-Trace: session files contain only opaque UUIDs and numeric amounts.
//             No participant PII, no nonces, no raw bid amounts pre-reveal.

use std::fs;
use std::path::Path;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    error::SdbpError,
    types::{
        Bid, DataAsset, DataOffer, Proposal, SettlementId, SourceKind, TokenAmount, TokenType,
        TransactionReceipt,
    },
};

// ── Flat snapshot types ────────────────────────────────────────────────────────

/// Snapshot of one participant's token balances across DIEM and VVV.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticipantSnapshot {
    pub id: Uuid,
    pub diem_balance: u64,
    pub diem_escrowed: u64,
    pub vvv_balance: u64,
    pub vvv_escrowed: u64,
}

/// Snapshot of one escrow lock.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowSnapshot {
    pub escrow_id: Uuid,
    pub participant_id: Uuid,
    pub token: TokenType,
    pub amount: u64,
    pub released: bool,
}

/// Snapshot of a bid and its associated escrow ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BidSnapshot {
    /// Full bid record (`Bid` already derives Serialize/Deserialize).
    pub bid: Bid,
    pub escrow_id: Uuid,
}

/// Snapshot of one auction including all its bids.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuctionSnapshot {
    pub id: Uuid,
    pub seller_id: Uuid,
    pub asset: DataAsset,
    pub reserve: TokenAmount,
    /// Phase stored as a string to avoid coupling on internal enum repr.
    /// Values: "Open" | "Reveal" | "Closed"
    pub phase: String,
    pub opened_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    pub bids: Vec<BidSnapshot>,
}

/// Snapshot of one proposal and all its submitted offers.
///
/// `Proposal` and `DataOffer` already derive Serialize/Deserialize in types.rs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposalRecord {
    pub proposal: Proposal,
    pub offers: Vec<DataOffer>,
}

/// Snapshot of one pending settlement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementSnapshot {
    pub id: Uuid,
    pub source_id: Uuid,
    pub source_kind: SourceKind,
    pub buyer_id: Uuid,
    pub seller_id: Uuid,
    pub asset: DataAsset,
    pub amount: TokenAmount,
    pub escrow_id: Uuid,
    pub executed: bool,
}

/// A completed receipt keyed by its settlement ID (the HashMap key in Settlement).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptSnapshot {
    pub settlement_id: SettlementId,
    /// Full receipt (`TransactionReceipt` already derives Serialize/Deserialize).
    pub receipt: TransactionReceipt,
}

// ── CliSessionState ────────────────────────────────────────────────────────────

/// The full serializable snapshot of an SDBP session.
///
/// Created by `SdbpProtocol::into_cli_session()` and consumed by
/// `SdbpProtocol::restore_from_session()`.  Stored as a JSON file when
/// `--session-file` is passed to the CLI binary.
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct CliSessionState {
    /// VVV metered-access rate configured for this session (micro-units/KB).
    pub vvv_rate_per_kb: u64,
    /// Registered participant UUIDs (FM-1 session registry).
    pub active_sessions: Vec<Uuid>,
    /// Token balances per participant.
    pub participants: Vec<ParticipantSnapshot>,
    /// All escrow records (unreleased + released, for receipt verification).
    pub escrows: Vec<EscrowSnapshot>,
    /// All auction state (each includes its bids).
    pub auctions: Vec<AuctionSnapshot>,
    /// All proposal state (each includes its offers).
    pub proposals: Vec<ProposalRecord>,
    /// All pending settlement state.
    pub settlements: Vec<SettlementSnapshot>,
    /// All completed receipts.
    pub receipts: Vec<ReceiptSnapshot>,
}

impl CliSessionState {
    /// Load from a JSON session file, or return an empty default if missing or corrupt.
    ///
    /// Zero-Trace: corrupt files are silently discarded (not logged externally).
    pub fn load_or_default<P: AsRef<Path>>(path: P) -> Self {
        if let Ok(contents) = fs::read_to_string(path) {
            serde_json::from_str(&contents).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    /// Persist the session state to a JSON file.
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), SdbpError> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)
            .map_err(|e| SdbpError::ProtocolState(format!("session save failed: {e}")))?;
        Ok(())
    }
}
