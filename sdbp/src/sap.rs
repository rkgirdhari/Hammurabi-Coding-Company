// BSM-C Marker: sdbp.sap.guard()
// AUTARCH Sovereign Ad Protocol (SAP) — Dedicated vendor bid verification.
//
// Enforces a local-first market policy over SDBP settlements:
//   1. Blind bid commitment must verify on reveal.
//   2. Bid must stay under the requestor's max budget.
//   3. Dedicated vendor requirements must be honored.
//   4. Quality must be verified anonymously.
//   5. Human accountability must be backed by wallet commitment + deposit.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    ad_market::{settle_sdbp_intent, AdMarketError, IntentType, SdbpSplit},
    commitment::{validate_commitment_format, verify_bid_commitment},
    types::{ParticipantId, TokenAmount, TokenType},
};

/// Policy for accepting a dedicated-vendor blind bid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DedicatedVendorPolicy {
    /// Intent category this market lane targets.
    pub target_intent: IntentType,
    /// Absolute bid ceiling in cents.
    pub max_bid_amount_cents: u64,
    /// Require the bidder to be an explicitly dedicated vendor.
    pub dedicated_vendor_only: bool,
    /// Optional vendor pin when the buyer wants one specific sovereign vendor.
    pub required_vendor: Option<ParticipantId>,
    /// Minimum anonymous quality score in basis points (0..=10_000).
    pub min_quality_score_bps: u16,
    /// Minimum DIEM deposit required to guarantee a human-backed wallet link.
    pub minimum_vendor_deposit: TokenAmount,
    /// Require the quality proof to remain anonymous.
    pub require_anonymous_quality_proof: bool,
    /// Require wallet-backed human accountability.
    pub require_human_wallet_link: bool,
}

/// Wallet-side accountability proof without disclosing the raw wallet address.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletAttestation {
    /// SHA-3 commitment to the controlling wallet.
    pub wallet_commitment: String,
    /// Deposit staked by the vendor.
    pub deposit: TokenAmount,
    /// True only when the wallet/deposit pair guarantees human accountability.
    pub human_link_guaranteed: bool,
}

/// Anonymous quality proof for a dedicated vendor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnonymousQualityProof {
    /// SHA-3 commitment to the review bundle or verifier transcript.
    pub verifier_commitment: String,
    /// Quality score in basis points.
    pub quality_score_bps: u16,
    /// Number of anonymous samples backing the score.
    pub sample_size: u32,
    /// Must remain true for sovereign anonymous verification.
    pub verified_anonymously: bool,
}

/// Revealed dedicated-vendor blind bid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DedicatedVendorBid {
    /// Opaque vendor identity.
    pub vendor_id: ParticipantId,
    /// Intent category the vendor is servicing.
    pub intent_type: IntentType,
    /// Revealed price in cents.
    pub bid_amount_cents: u64,
    /// Blind bid commitment computed before reveal.
    pub bid_commitment: String,
    /// Whether this vendor is operating in dedicated mode.
    pub dedicated_vendor: bool,
    /// Wallet-backed accountability proof.
    pub wallet: WalletAttestation,
    /// Anonymous quality proof.
    pub quality: AnonymousQualityProof,
}

/// Accepted result after SAP policy checks pass.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DedicatedVendorAcceptance {
    pub vendor_id: ParticipantId,
    pub intent_type: IntentType,
    pub bid_amount_cents: u64,
    pub blind_bid_verified: bool,
    pub wallet_backed: bool,
    pub anonymous_quality_verified: bool,
    pub human_link_guaranteed: bool,
    pub settlement: SdbpSplit,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SapPolicyError {
    #[error("sovereign kernel is not ready")]
    KernelNotReady,
    #[error("participant session is not active: {0}")]
    SessionNotActive(String),
    #[error("bid amount {provided} exceeds max budget {max}")]
    BidExceedsMax { provided: u64, max: u64 },
    #[error("intent type mismatch — expected {expected}, received {provided}")]
    IntentMismatch { expected: String, provided: String },
    #[error("dedicated vendor required by policy")]
    DedicatedVendorRequired,
    #[error("dedicated vendor mismatch — expected {expected}, received {provided}")]
    VendorMismatch { expected: String, provided: String },
    #[error("blind bid commitment is not a valid SHA-3 commitment")]
    InvalidBlindCommitment,
    #[error("blind bid reveal failed commitment verification")]
    BlindRevealFailed,
    #[error("wallet commitment is not a valid SHA-3 commitment")]
    InvalidWalletCommitment,
    #[error("quality verifier commitment is not a valid SHA-3 commitment")]
    InvalidQualityCommitment,
    #[error("wallet deposit must be staked in DIEM")]
    DepositMustUseDiem,
    #[error("wallet deposit {provided} is below required minimum {required}")]
    DepositTooSmall { provided: u64, required: u64 },
    #[error("anonymous quality verification is required")]
    AnonymousQualityRequired,
    #[error("quality score {provided} is below required minimum {required}")]
    QualityTooLow { provided: u16, required: u16 },
    #[error("human-linked wallet guarantee is required")]
    HumanLinkRequired,
    #[error("SAP settlement failed: {0}")]
    Settlement(#[from] AdMarketError),
}

/// Verify a dedicated vendor blind bid and derive the sovereign settlement split.
pub fn verify_dedicated_vendor_bid(
    policy: &DedicatedVendorPolicy,
    bid: &DedicatedVendorBid,
    reveal_nonce: &str,
) -> Result<DedicatedVendorAcceptance, SapPolicyError> {
    if bid.bid_amount_cents > policy.max_bid_amount_cents {
        return Err(SapPolicyError::BidExceedsMax {
            provided: bid.bid_amount_cents,
            max: policy.max_bid_amount_cents,
        });
    }

    if bid.intent_type != policy.target_intent {
        return Err(SapPolicyError::IntentMismatch {
            expected: policy.target_intent.to_string(),
            provided: bid.intent_type.to_string(),
        });
    }

    if policy.dedicated_vendor_only && !bid.dedicated_vendor {
        return Err(SapPolicyError::DedicatedVendorRequired);
    }

    if let Some(required_vendor) = policy.required_vendor {
        if bid.vendor_id != required_vendor {
            return Err(SapPolicyError::VendorMismatch {
                expected: required_vendor.to_string(),
                provided: bid.vendor_id.to_string(),
            });
        }
    }

    validate_commitment_format(&bid.bid_commitment)
        .map_err(|_| SapPolicyError::InvalidBlindCommitment)?;
    validate_commitment_format(&bid.wallet.wallet_commitment)
        .map_err(|_| SapPolicyError::InvalidWalletCommitment)?;
    validate_commitment_format(&bid.quality.verifier_commitment)
        .map_err(|_| SapPolicyError::InvalidQualityCommitment)?;

    if !verify_bid_commitment(&bid.bid_commitment, bid.bid_amount_cents, reveal_nonce) {
        return Err(SapPolicyError::BlindRevealFailed);
    }

    if bid.wallet.deposit.token != TokenType::DIEM {
        return Err(SapPolicyError::DepositMustUseDiem);
    }

    if bid.wallet.deposit.token != policy.minimum_vendor_deposit.token {
        return Err(SapPolicyError::DepositMustUseDiem);
    }

    if bid.wallet.deposit.amount < policy.minimum_vendor_deposit.amount {
        return Err(SapPolicyError::DepositTooSmall {
            provided: bid.wallet.deposit.amount,
            required: policy.minimum_vendor_deposit.amount,
        });
    }

    if policy.require_human_wallet_link && !bid.wallet.human_link_guaranteed {
        return Err(SapPolicyError::HumanLinkRequired);
    }

    if policy.require_anonymous_quality_proof && !bid.quality.verified_anonymously {
        return Err(SapPolicyError::AnonymousQualityRequired);
    }

    if bid.quality.quality_score_bps < policy.min_quality_score_bps {
        return Err(SapPolicyError::QualityTooLow {
            provided: bid.quality.quality_score_bps,
            required: policy.min_quality_score_bps,
        });
    }

    let settlement = settle_sdbp_intent(bid.bid_amount_cents, bid.intent_type.clone())?;

    Ok(DedicatedVendorAcceptance {
        vendor_id: bid.vendor_id,
        intent_type: bid.intent_type.clone(),
        bid_amount_cents: bid.bid_amount_cents,
        blind_bid_verified: true,
        wallet_backed: true,
        anonymous_quality_verified: bid.quality.verified_anonymously,
        human_link_guaranteed: bid.wallet.human_link_guaranteed,
        settlement,
    })
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::commitment::{compute_bid_commitment, sha3_hex};

    fn sample_policy() -> DedicatedVendorPolicy {
        DedicatedVendorPolicy {
            target_intent: IntentType::ToolAdoption,
            max_bid_amount_cents: 5_000,
            dedicated_vendor_only: true,
            required_vendor: None,
            min_quality_score_bps: 8_500,
            minimum_vendor_deposit: TokenAmount::diem(1_000),
            require_anonymous_quality_proof: true,
            require_human_wallet_link: true,
        }
    }

    fn sample_bid(amount: u64, nonce: &str) -> DedicatedVendorBid {
        DedicatedVendorBid {
            vendor_id: Uuid::new_v4(),
            intent_type: IntentType::ToolAdoption,
            bid_amount_cents: amount,
            bid_commitment: compute_bid_commitment(amount, nonce).expect("commitment"),
            dedicated_vendor: true,
            wallet: WalletAttestation {
                wallet_commitment: sha3_hex(b"wallet://vendor-alpha"),
                deposit: TokenAmount::diem(1_500),
                human_link_guaranteed: true,
            },
            quality: AnonymousQualityProof {
                verifier_commitment: sha3_hex(b"quality://vendor-alpha"),
                quality_score_bps: 9_100,
                sample_size: 24,
                verified_anonymously: true,
            },
        }
    }

    #[test]
    fn accepts_wallet_backed_anonymous_dedicated_vendor_bid() {
        let policy = sample_policy();
        let bid = sample_bid(2_500, "blind-nonce-alpha");

        let accepted = verify_dedicated_vendor_bid(&policy, &bid, "blind-nonce-alpha")
            .expect("dedicated vendor bid should pass");

        assert!(accepted.blind_bid_verified);
        assert!(accepted.wallet_backed);
        assert!(accepted.anonymous_quality_verified);
        assert!(accepted.human_link_guaranteed);
        assert_eq!(accepted.settlement.user_cents, 2_250);
        assert_eq!(accepted.settlement.platform_cents, 250);
    }

    #[test]
    fn rejects_bid_above_policy_ceiling() {
        let policy = sample_policy();
        let bid = sample_bid(5_100, "blind-nonce-beta");

        assert!(matches!(
            verify_dedicated_vendor_bid(&policy, &bid, "blind-nonce-beta"),
            Err(SapPolicyError::BidExceedsMax { .. })
        ));
    }

    #[test]
    fn rejects_wrong_reveal_nonce() {
        let policy = sample_policy();
        let bid = sample_bid(2_000, "blind-nonce-gamma");

        assert!(matches!(
            verify_dedicated_vendor_bid(&policy, &bid, "blind-nonce-delta"),
            Err(SapPolicyError::BlindRevealFailed)
        ));
    }

    #[test]
    fn rejects_missing_human_wallet_link() {
        let policy = sample_policy();
        let mut bid = sample_bid(2_000, "blind-nonce-epsilon");
        bid.wallet.human_link_guaranteed = false;

        assert!(matches!(
            verify_dedicated_vendor_bid(&policy, &bid, "blind-nonce-epsilon"),
            Err(SapPolicyError::HumanLinkRequired)
        ));
    }

    #[test]
    fn rejects_low_anonymous_quality_score() {
        let policy = sample_policy();
        let mut bid = sample_bid(2_000, "blind-nonce-zeta");
        bid.quality.quality_score_bps = 8_000;

        assert!(matches!(
            verify_dedicated_vendor_bid(&policy, &bid, "blind-nonce-zeta"),
            Err(SapPolicyError::QualityTooLow { .. })
        ));
    }
}
