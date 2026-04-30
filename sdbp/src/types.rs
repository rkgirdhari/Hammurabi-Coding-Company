// AUTARCH Sovereign — SDBP Core Types
// Zero-Trace: all participant identity fields are opaque UUIDs — no PII in structs.
// Article VI: Data sovereignty class enforced at type level.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::payload::{EncryptedPayload, EscrowKey};

// ── Opaque identifier aliases ──────────────────────────────────────────────────

pub type ParticipantId = Uuid;
pub type AuctionId = Uuid;
pub type ProposalId = Uuid;
pub type BidId = Uuid;
pub type OfferId = Uuid;
pub type SettlementId = Uuid;

// ── Data sovereignty classification ───────────────────────────────────────────

/// Broad category of the data asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DataCategory {
    /// Personally identifiable information.
    Personal,
    /// Usage patterns, browsing history, behavioural signals.
    Behavioral,
    /// Financial records, transaction history.
    Financial,
    /// Medical / health records.
    Medical,
    /// Sovereign-class state or governmental data.
    Sovereign,
}

impl std::fmt::Display for DataCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            DataCategory::Personal => "Personal",
            DataCategory::Behavioral => "Behavioral",
            DataCategory::Financial => "Financial",
            DataCategory::Medical => "Medical",
            DataCategory::Sovereign => "Sovereign",
        };
        write!(f, "{s}")
    }
}

/// Minimum sovereignty class required per category (Article VI policy).
pub fn minimum_sovereignty_class(category: &DataCategory) -> u8 {
    match category {
        DataCategory::Personal => 2,
        DataCategory::Behavioral => 1,
        DataCategory::Financial => 3,
        DataCategory::Medical => 4,
        DataCategory::Sovereign => 5,
    }
}

// ── Data asset ────────────────────────────────────────────────────────────────

/// A sovereign data asset that can be offered through SDBP.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataAsset {
    /// Unique identifier for this asset.
    pub id: Uuid,
    /// Category of the data.
    pub category: DataCategory,
    /// Sovereignty class 1–5 (5 = most sovereign / restricted).
    pub sovereignty_class: u8,
    /// Size of the underlying data in bytes.
    pub size_bytes: u64,
    /// SHA-3-256 hex hash of the asset content (NIST FIPS 202 — proves integrity without revealing content).
    pub hash: String,
    /// Must be `true` for all AUTARCH-brokered assets (Zero-Trace policy).
    pub zero_trace: bool,
    /// Human-readable description (must not contain PII).
    pub description: String,
    /// Timestamp when the asset was registered.
    pub registered_at: DateTime<Utc>,
    /// Optional AES-256-GCM encrypted payload.
    ///
    /// Present when the seller has called `payload::lock()` on the raw data.
    /// The ciphertext and nonce are public — safe to store in the session file.
    /// The decryption key is held separately in `SdbpProtocol`'s `PayloadEscrow`
    /// and released only upon successful settlement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encrypted_payload: Option<EncryptedPayload>,
}

impl DataAsset {
    /// Constructs a new `DataAsset`, setting `registered_at` to now.
    pub fn new(
        category: DataCategory,
        sovereignty_class: u8,
        size_bytes: u64,
        hash: String,
        description: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            category,
            sovereignty_class: sovereignty_class.clamp(1, 5),
            size_bytes,
            hash,
            zero_trace: true, // AUTARCH policy — always true
            description,
            registered_at: Utc::now(),
            encrypted_payload: None,
        }
    }

    /// Attach an `EncryptedPayload` to the asset.
    ///
    /// The corresponding `EscrowKey` must be deposited into
    /// `SdbpProtocol::payload_lock()` before the auction is opened.
    pub fn with_encrypted_payload(mut self, payload: EncryptedPayload) -> Self {
        self.encrypted_payload = Some(payload);
        self
    }
}

// ── Token types ───────────────────────────────────────────────────────────────

/// Tokens accepted within SDBP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenType {
    /// Venice AI $VVV token — used for metered data access.
    VVV,
    /// DIEM token — used for settlement and escrow.
    DIEM,
}

impl std::fmt::Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenType::VVV => write!(f, "VVV"),
            TokenType::DIEM => write!(f, "DIEM"),
        }
    }
}

/// An amount of a specific token (in smallest indivisible unit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenAmount {
    pub token: TokenType,
    /// Amount in the smallest unit (e.g. micro-VVV, micro-DIEM).
    pub amount: u64,
}

impl TokenAmount {
    pub fn vvv(amount: u64) -> Self {
        Self { token: TokenType::VVV, amount }
    }

    pub fn diem(amount: u64) -> Self {
        Self { token: TokenType::DIEM, amount }
    }

    /// Checked addition — returns `None` on overflow.
    pub fn checked_add(&self, other: &TokenAmount) -> Option<TokenAmount> {
        if self.token != other.token {
            return None;
        }
        self.amount.checked_add(other.amount).map(|amount| TokenAmount {
            token: self.token.clone(),
            amount,
        })
    }

    /// Checked subtraction — returns `None` on underflow.
    pub fn checked_sub(&self, other: &TokenAmount) -> Option<TokenAmount> {
        if self.token != other.token {
            return None;
        }
        self.amount.checked_sub(other.amount).map(|amount| TokenAmount {
            token: self.token.clone(),
            amount,
        })
    }
}

// ── Bid ───────────────────────────────────────────────────────────────────────

/// Phase of a bid within the blind auction lifecycle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BidPhase {
    /// Commitment submitted; amount not yet revealed.
    Committed,
    /// Amount and nonce revealed; commitment verified.
    Revealed,
    /// Bid was the winning bid.
    Won,
    /// Bid was not the winning bid.
    Lost,
}

/// A bid submitted to a blind auction.
///
/// During the commit phase only the `commitment` (hash) is stored.
/// The actual `amount` and `nonce` are populated during the reveal phase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bid {
    pub id: BidId,
    pub auction_id: AuctionId,
    /// Opaque identity of the bidder (never revealed to other participants).
    pub bidder_id: ParticipantId,
    /// Hash commitment: SHA3-256(amount_u64_le_bytes || nonce_utf8_bytes) — BSM-C v7.0.0, GAP-16.
    pub commitment: String,
    /// Revealed bid amount — `None` until reveal phase.
    pub revealed_amount: Option<TokenAmount>,
    /// Revealed nonce — `None` until reveal phase.
    pub revealed_nonce: Option<String>,
    pub phase: BidPhase,
    pub timestamp: DateTime<Utc>,
}

impl Bid {
    pub fn new(auction_id: AuctionId, bidder_id: ParticipantId, commitment: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            auction_id,
            bidder_id,
            commitment,
            revealed_amount: None,
            revealed_nonce: None,
            phase: BidPhase::Committed,
            timestamp: Utc::now(),
        }
    }
}

// ── BRFP types ────────────────────────────────────────────────────────────────

/// Requirements submitted by an anonymous requestor in a Blind RFP.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataRequirements {
    /// Categories the requestor is interested in.
    pub categories: Vec<DataCategory>,
    /// Minimum sovereignty class the requestor will accept.
    pub min_sovereignty_class: u8,
    /// Maximum budget the requestor is willing to spend.
    pub max_budget: TokenAmount,
    /// Minimum data size in bytes (0 = no minimum).
    pub min_size_bytes: u64,
    /// Maximum data size in bytes (0 = no maximum).
    pub max_size_bytes: u64,
    /// Free-form specification (must not contain PII of the requestor).
    pub specification: String,
}

/// An offer submitted by an anonymous provider in response to a Blind RFP.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataOffer {
    pub id: OfferId,
    pub proposal_id: ProposalId,
    /// Opaque identity of the provider.
    pub provider_id: ParticipantId,
    /// The asset being offered.
    pub asset: DataAsset,
    /// Asking price.
    pub asking_price: TokenAmount,
    /// Optional notes about the offer (no PII).
    pub notes: String,
    pub submitted_at: DateTime<Utc>,
}

impl DataOffer {
    pub fn new(
        proposal_id: ProposalId,
        provider_id: ParticipantId,
        asset: DataAsset,
        asking_price: TokenAmount,
        notes: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            proposal_id,
            provider_id,
            asset,
            asking_price,
            notes,
            submitted_at: Utc::now(),
        }
    }
}

/// Phase of a Blind RFP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProposalPhase {
    Open,
    Matching,
    Finalized,
    Cancelled,
}

/// A Blind RFP instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    pub id: ProposalId,
    /// Opaque identity of the requestor.
    pub requestor_id: ParticipantId,
    pub requirements: DataRequirements,
    pub phase: ProposalPhase,
    pub submitted_at: DateTime<Utc>,
    pub finalized_at: Option<DateTime<Utc>>,
}

impl Proposal {
    pub fn new(requestor_id: ParticipantId, requirements: DataRequirements) -> Self {
        Self {
            id: Uuid::new_v4(),
            requestor_id,
            requirements,
            phase: ProposalPhase::Open,
            submitted_at: Utc::now(),
            finalized_at: None,
        }
    }
}

// ── Receipt ───────────────────────────────────────────────────────────────────

/// Proof of a completed SDBP transaction.  Stored in RAM only (Zero-Trace).
#[derive(Debug, Serialize, Deserialize)]
pub struct TransactionReceipt {
    pub id: Uuid,
    /// Identifies the source transaction (auction or proposal).
    pub source_id: Uuid,
    pub source_kind: SourceKind,
    pub buyer_id: ParticipantId,
    pub seller_id: ParticipantId,
    pub asset_id: Uuid,
    pub amount: TokenAmount,
    /// SHA-3-256 hash of the full receipt payload — tamper-evident (BSM-C v7.0.0, GAP-16).
    pub seal_sha3: String,
    pub completed_at: DateTime<Utc>,
    /// AES-256-GCM decryption key released atomically upon settlement.
    ///
    /// `Some` when the seller registered an `EscrowKey` via `SdbpProtocol::payload_lock()`
    /// before settlement executed.  `None` when no payload was locked.
    ///
    /// Zero-Trace: `#[serde(skip)]` ensures this field is NEVER written to the
    /// session file or any other disk surface — it exists in RAM only.
    /// If the process terminates, the key is lost (by design — re-lock required).
    #[serde(skip)]
    pub released_key: Option<EscrowKey>,
}

impl Clone for TransactionReceipt {
    /// Clones this receipt for storage and session snapshots.
    ///
    /// # Zero-Trace Key Isolation
    /// `released_key` is intentionally set to `None` in the clone.  The escrow key
    /// propagates only to the original returned to the settling participant — never
    /// to the session map, disk snapshots, or audit log entries.
    fn clone(&self) -> Self {
        TransactionReceipt {
            id: self.id,
            source_id: self.source_id,
            source_kind: self.source_kind.clone(),
            buyer_id: self.buyer_id,
            seller_id: self.seller_id,
            asset_id: self.asset_id,
            amount: self.amount.clone(),
            seal_sha3: self.seal_sha3.clone(),
            completed_at: self.completed_at,
            released_key: None, // Keys do NOT propagate via Clone — Zero-Trace protocol.
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceKind {
    BlindAuction,
    BlindRfp,
}
