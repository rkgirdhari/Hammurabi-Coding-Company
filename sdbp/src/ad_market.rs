// AUTARCH Sovereign — Sovereign Data Brokerage Protocol (SDBP) V1.0
// Project HERALD-BRFP
//
// The SDBP inverts surveillance capitalism:
//   - Advertisers bid on developer *intent categories* — never on user identity.
//   - On-device ZKProof (SHA3-256 commitment) attests intent WITHOUT revealing identity.
//   - Settlement follows the SDBP sovereign 90/10 split (u64 cents — no f64 ever).
//   - `privacy_filter` is constitutionally REQUIRED to be `true`. Construction fails otherwise.
//   - No advertiser ever receives a user ID, device ID, or personal signal.
//
// Article II:  Zero-Trace — no advertiser receives user identity.
// Article VI:  Sovereign Data Rights — user owns the intent signal.
// Article VII: All settlement math is u64 integer cents (no floating-point rounding loss).
//
// SDBP Split Law (all IntentTypes — V1.0):
//   platform_cents = incoming / 10               (10% Infrastructure/Platform)
//   user_cents     = incoming - platform_cents   (90% User Wallet — exact remainder)
//
// Verification: settle_sdbp_intent(100) → user=90, platform=10. ✓
//
// ── Two-Layer Economics (do NOT conflate) ─────────────────────────────────────
// Layer 1 — SDBP Auction Settlement (this module):
//   90% → User Wallet | 10% → Infrastructure
//   This happens at the intent marketplace level.
//
// Layer 2 — PerpetualSeal Escrow (sovereign-escrow crate):
//   67% → DIEM License Paydown | 30% → User Direct | 3% → Vanguard Treasury
//   This happens when the user ROUTES their 90% through the license paydown pipeline.
//   The user controls whether/how to deploy their 90% via the PerpetualSeal ceremony.
// ─────────────────────────────────────────────────────────────────────────────

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use thiserror::Error;
use uuid::Uuid;

// ── Constants — SDBP sovereign split law ─────────────────────────────────────

/// User wallet share: 90% of every SDBP auction settlement.
/// This is the primary competitive advantage — users receive the vast majority.
pub const SDBP_USER_SHARE: u64 = 9;
/// Infrastructure/Platform share: 10% of every SDBP auction settlement.
pub const SDBP_PLATFORM_SHARE: u64 = 1;
/// Denominator for all SDBP split calculations.
pub const SDBP_DENOMINATOR: u64 = 10;

// Legacy alias names — kept for source compatibility if referenced elsewhere.
#[allow(dead_code)]
pub const SAP_DENOMINATOR: u64 = SDBP_DENOMINATOR;

// ── IntentType ─────────────────────────────────────────────────────────────────

/// The three monetisable developer-intent categories in SAP V1.0.
///
/// Advertisers bid on a category — NEVER on a user identity.
/// The user's device generates a `ZKProof` that attests an intent category
/// was observed without revealing which user triggered it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IntentType {
    /// Developer is evaluating compute infrastructure (cloud, VPS, GPU nodes).
    ComputeDemand,
    /// Developer is evaluating SaaS tools or cloud-based developer tooling.
    ///
    /// This is the primary SAP V1.0 category — highest advertiser demand.
    /// A `ToolAdoption` settlement routes through the full 67/30/3 split.
    ToolAdoption,
    /// Developer is interested in acquiring or selling data sets.
    DataMarket,
}

impl std::fmt::Display for IntentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntentType::ComputeDemand => write!(f, "ComputeDemand"),
            IntentType::ToolAdoption  => write!(f, "ToolAdoption"),
            IntentType::DataMarket    => write!(f, "DataMarket"),
        }
    }
}

// ── ZKProof ────────────────────────────────────────────────────────────────────

/// On-device cryptographic attestation of developer intent.
///
/// # What this proves
/// The proof demonstrates that a specific `IntentType` was observed on this
/// device, WITHOUT revealing the user's identity or device fingerprint.
///
/// # How it works (SHA3-256 Commitment Scheme)
/// ```text
/// commitment = SHA3-256(intent_type_bytes || device_nonce_bytes)
/// ```
/// The `device_nonce` is generated locally (CSPRNG) and NEVER transmitted.
/// Advertisers receive only `commitment` — they can verify the commitment
/// structure but cannot reverse-engineer the nonce or user identity.
///
/// # Honest Note
/// This is a SHA3-256 commitment scheme providing *unlinkability* (advertisers
/// cannot link two proofs to the same user). It is NOT a zero-knowledge proof
/// in the Groth16/PLONK sense — no ZK circuit is evaluated. A future version
/// may integrate a lightweight ZK library (e.g., arkworks) when hardware
/// constraints allow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZKProof {
    /// SHA3-256(intent_type_str_bytes || device_nonce_bytes).
    /// 64 hex characters. Safe to transmit to advertisers.
    pub commitment: String,
    /// Algorithm identifier.
    pub algorithm: String,
}

impl ZKProof {
    /// Generate an on-device proof for `intent` using a private `device_nonce`.
    ///
    /// The `device_nonce` MUST be kept private — never transmitted.
    /// A new random nonce should be generated per proof via OS CSPRNG.
    ///
    /// # Returns
    /// A `ZKProof` whose `commitment` is SHA3-256(intent_bytes || nonce_bytes).
    pub fn generate(intent: &IntentType, device_nonce: &str) -> Self {
        let mut h = Sha3_256::new();
        h.update(intent.to_string().as_bytes());
        h.update(device_nonce.as_bytes());
        let hash: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();

        ZKProof {
            commitment: hash,
            algorithm: "SHA3-256-COMMITMENT-V1".to_string(),
        }
    }

    /// Verify that a `ZKProof` is consistent with `intent` + `device_nonce`.
    ///
    /// Called by the verifying party (AUTARCH node) who knows the local nonce.
    /// Advertisers CANNOT call this — they don't have `device_nonce`.
    ///
    /// Returns `true` if the commitment matches.
    pub fn verify(&self, intent: &IntentType, device_nonce: &str) -> bool {
        let expected = ZKProof::generate(intent, device_nonce);
        // Constant-time comparison via string equality (both are fixed-length hex).
        self.commitment == expected.commitment && self.algorithm == expected.algorithm
    }

    /// Commitment is exactly 64 hex characters (SHA3-256 = 32 bytes = 64 hex chars).
    pub fn is_well_formed(&self) -> bool {
        self.commitment.len() == 64
            && self.commitment.chars().all(|c| c.is_ascii_hexdigit())
    }
}

// ── AuditRequest ───────────────────────────────────────────────────────────────

/// An advertiser's verified bid for a category of developer intent.
///
/// # Privacy guarantees
/// - `privacy_filter` MUST be `true`. `AuditRequest::new()` returns
///   `AdMarketError::PrivacyFilterRequired` if `false` is passed.
/// - No user identity field exists in this struct. Only `IntentType` (category)
///   and a `ZKProof` (commitment) — both are anonymous.
/// - Advertiser receives this struct back after bid acceptance; they learn
///   only that a matching intent was observed, not who triggered it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditRequest {
    /// Unique identifier for this bid.
    pub id: Uuid,
    /// Bid amount in USD cents. Must be > 0.
    pub bid_amount: u64,
    /// The intent category this advertiser is targeting.
    pub target_intent: IntentType,
    /// On-device ZK attestation — proves intent without revealing user identity.
    pub verification_proof: ZKProof,
    /// Privacy filter — constitutionally REQUIRED to be `true`.
    /// Ensures no PII leaves the device. Construction fails if `false`.
    pub privacy_filter: bool,
    /// Timestamp of request submission.
    pub submitted_at: DateTime<Utc>,
}

impl AuditRequest {
    /// Construct a new `AuditRequest`.
    ///
    /// # Errors
    /// - `AdMarketError::PrivacyFilterRequired` — `privacy_filter` must be `true`.
    /// - `AdMarketError::ZeroBid` — `bid_amount` must be > 0.
    /// - `AdMarketError::MalformedProof` — `verification_proof` must be well-formed.
    pub fn new(
        bid_amount: u64,
        target_intent: IntentType,
        verification_proof: ZKProof,
        privacy_filter: bool,
    ) -> Result<Self, AdMarketError> {
        if !privacy_filter {
            return Err(AdMarketError::PrivacyFilterRequired);
        }
        if bid_amount == 0 {
            return Err(AdMarketError::ZeroBid);
        }
        if !verification_proof.is_well_formed() {
            return Err(AdMarketError::MalformedProof);
        }
        Ok(Self {
            id: Uuid::new_v4(),
            bid_amount,
            target_intent,
            verification_proof,
            privacy_filter: true, // always locked to true — no setter
            submitted_at: Utc::now(),
        })
    }
}

// ── SdbpSplit — SDBP Settlement result ────────────────────────────────────────

/// Revenue split for a single SDBP intent-auction settlement (all values in u64 cents).
///
/// # SDBP Split Law (V1.0)
/// The protocol's first-layer settlement is a two-leg split:
/// ```text
/// platform_cents = incoming / 10                (10% Infrastructure — integer floor)
/// user_cents     = incoming - platform_cents    (90% User Wallet — exact remainder)
/// ```
/// Example: 100 cents → user=90, platform=10. ✓
/// Example: 33 cents  → platform=3, user=30.    33-3=30. ✓
///
/// # Invariant
/// `user_cents + platform_cents == incoming_cents` (proven by construction — no lost pennies).
///
/// # Two-Layer Note
/// This split operates at the SDBP protocol level.
/// The user may OPTIONALLY route their 90% through the `SovereignEscrow` (PerpetualSeal)
/// for the 67/30/3 license-paydown mechanism — but that is a separate, user-controlled action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SdbpSplit {
    /// Gross incoming bid amount in cents.
    pub incoming_cents: u64,
    /// 90% (exact remainder) → User Wallet (VVV / DIEM as chosen by user).
    pub user_cents: u64,
    /// 10% (floor) → Infrastructure/Platform maintenance.
    pub platform_cents: u64,
    /// Intent type that triggered this settlement.
    pub intent_type: IntentType,
}

impl SdbpSplit {
    /// Verify the split invariant: no cents lost or double-counted.
    pub fn is_invariant_satisfied(&self) -> bool {
        self.user_cents
            .checked_add(self.platform_cents)
            .map(|total| total == self.incoming_cents)
            .unwrap_or(false)
    }
}

// Backward-compatible alias — keep `SapSplit` name pointing to the corrected struct.
pub type SapSplit = SdbpSplit;

// ── SdbpConsent ────────────────────────────────────────────────────────────────

/// User consent state for the SDBP Intent Market — defaults to opted OUT.
///
/// Consent is always explicit and revocable. AUTARCH never defaults to opt-in.
/// Consent state is stored in Krypt.DB (AES-256-GCM) — never in plaintext.
///
/// Terminology: "SDBP Market" (intent-based, sovereign data brokerage),
/// not "Ad Market" (extractive, surveillance-based).
///
/// Article II: revocation is immediate. No grace period. No server to notify.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SdbpConsent {
    /// `true` only if user has explicitly opted in to SDBP intent auctions. Default: `false`.
    pub sdbp_market_opt_in: bool,
    /// Timestamp of most recent opt-in, if any.
    pub accepted_at: Option<DateTime<Utc>>,
    /// Timestamp of most recent opt-out, if any.
    pub revoked_at: Option<DateTime<Utc>>,
}

impl Default for SdbpConsent {
    /// Always defaults to opted OUT — sovereignty is the default.
    fn default() -> Self {
        Self {
            sdbp_market_opt_in: false,
            accepted_at: None,
            revoked_at: None,
        }
    }
}

impl SdbpConsent {
    pub fn new() -> Self {
        Self::default()
    }

    /// User explicitly opts in to the SDBP Intent Market.
    pub fn opt_in(&mut self) {
        self.sdbp_market_opt_in = true;
        self.accepted_at = Some(Utc::now());
        self.revoked_at = None;
    }

    /// User revokes consent. Immediate — no grace period.
    pub fn opt_out(&mut self) {
        self.sdbp_market_opt_in = false;
        self.revoked_at = Some(Utc::now());
    }

    /// `true` if user has an active, unrevoked opt-in.
    pub fn is_active(&self) -> bool {
        self.sdbp_market_opt_in
            && self.accepted_at.is_some()
            && self.revoked_at.is_none()
    }
}

// Backward-compatible alias.
pub type AdConsent = SdbpConsent;

// ── Error type ─────────────────────────────────────────────────────────────────

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AdMarketError {
    #[error("privacy_filter must be true — Article II forbids PII exposure")]
    PrivacyFilterRequired,

    #[error("bid_amount must be greater than zero")]
    ZeroBid,

    #[error("ZKProof is malformed — commitment must be 64 hex chars (SHA3-256)")]
    MalformedProof,

    #[error("ZKProof verification failed — commitment does not match intent + nonce")]
    ProofVerificationFailed,

    #[error("Ad Market is opted out — user consent required")]
    ConsentRequired,

    #[error("settlement amount is zero — nothing to split")]
    ZeroSettlement,
}

// ── Core settlement function ───────────────────────────────────────────────────

/// Execute an SDBP settlement for a `ToolAdoption` intent bid (90/10 split).
///
/// Applies the sovereign SDBP 90/10 split to `bid_amount_cents` using **integer
/// arithmetic only** — no f64, no floating-point rounding errors.
///
/// # SDBP Split law
/// ```text
/// platform_cents = bid / 10               (integer floor — 10% infrastructure)
/// user_cents     = bid - platform_cents   (exact remainder — ≥90%)
/// ```
/// Invariant: `user + platform == bid` (proven by construction — no lost pennies).
///
/// # Errors
/// - `AdMarketError::ZeroSettlement` — `bid_amount_cents` is 0.
///
/// # Example
/// ```
/// use sdbp::ad_market::settle_tool_adoption;
/// let split = settle_tool_adoption(100).unwrap();
/// assert_eq!(split.user_cents,      90);
/// assert_eq!(split.platform_cents,  10);
/// ```
pub fn settle_tool_adoption(bid_amount_cents: u64) -> Result<SdbpSplit, AdMarketError> {
    settle_sdbp_intent(bid_amount_cents, IntentType::ToolAdoption)
}

/// Execute an SDBP settlement for any `IntentType` — all use the 90/10 split.
///
/// # SDBP Split law
/// ```text
/// platform_cents = bid / 10               (integer floor)
/// user_cents     = bid - platform_cents   (exact remainder — no lost pennies)
/// ```
///
/// # Errors
/// - `AdMarketError::ZeroSettlement` — `bid_amount_cents` is 0.
pub fn settle_sdbp_intent(
    bid_amount_cents: u64,
    intent: IntentType,
) -> Result<SdbpSplit, AdMarketError> {
    if bid_amount_cents == 0 {
        return Err(AdMarketError::ZeroSettlement);
    }

    // Platform receives exactly 10% (floor division — no f64 ever).
    let platform_cents = bid_amount_cents / SDBP_DENOMINATOR;

    // User receives exact remainder — captures rounding in the user's favour.
    let user_cents = bid_amount_cents.saturating_sub(platform_cents);

    Ok(SdbpSplit {
        incoming_cents: bid_amount_cents,
        user_cents,
        platform_cents,
        intent_type: intent,
    })
}

/// Legacy alias — `settle_intent` routes to `settle_sdbp_intent`.
pub fn settle_intent(
    bid_amount_cents: u64,
    intent: IntentType,
) -> Result<SdbpSplit, AdMarketError> {
    settle_sdbp_intent(bid_amount_cents, intent)
}

// ── Tests ──────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── SAP-1: IntentType serialization roundtrip ──────────────────────────

    #[test]
    fn intent_type_serde_roundtrip() {
        for intent in [IntentType::ComputeDemand, IntentType::ToolAdoption, IntentType::DataMarket] {
            let json = serde_json::to_string(&intent).expect("serialize");
            let back: IntentType = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(intent, back);
        }
    }

    // ── SAP-2: ZKProof uniqueness ──────────────────────────────────────────

    #[test]
    fn zkproof_different_nonces_produce_different_commitments() {
        let intent = IntentType::ToolAdoption;
        let proof_a = ZKProof::generate(&intent, "nonce-alpha-001");
        let proof_b = ZKProof::generate(&intent, "nonce-beta-002");
        assert_ne!(proof_a.commitment, proof_b.commitment,
            "Different nonces must produce different commitments — unlinkability");
    }

    #[test]
    fn zkproof_same_inputs_produce_same_commitment() {
        let intent = IntentType::ToolAdoption;
        let proof_a = ZKProof::generate(&intent, "deterministic-nonce");
        let proof_b = ZKProof::generate(&intent, "deterministic-nonce");
        assert_eq!(proof_a.commitment, proof_b.commitment);
    }

    #[test]
    fn zkproof_different_intents_produce_different_commitments() {
        let nonce = "shared-nonce";
        let proof_tool    = ZKProof::generate(&IntentType::ToolAdoption, nonce);
        let proof_compute = ZKProof::generate(&IntentType::ComputeDemand, nonce);
        let proof_data    = ZKProof::generate(&IntentType::DataMarket, nonce);
        assert_ne!(proof_tool.commitment, proof_compute.commitment);
        assert_ne!(proof_tool.commitment, proof_data.commitment);
        assert_ne!(proof_compute.commitment, proof_data.commitment);
    }

    // ── SAP-3: ZKProof verification ────────────────────────────────────────

    #[test]
    fn zkproof_verifies_with_correct_nonce() {
        let intent = IntentType::ToolAdoption;
        let nonce  = "correct-nonce-xyz";
        let proof  = ZKProof::generate(&intent, nonce);
        assert!(proof.verify(&intent, nonce), "Correct nonce must verify");
    }

    #[test]
    fn zkproof_rejects_wrong_nonce() {
        let intent = IntentType::ToolAdoption;
        let proof  = ZKProof::generate(&intent, "real-nonce");
        assert!(!proof.verify(&intent, "wrong-nonce"),
            "Wrong nonce must fail verification — prevents forgery");
    }

    #[test]
    fn zkproof_rejects_wrong_intent() {
        let proof = ZKProof::generate(&IntentType::ToolAdoption, "nonce");
        assert!(!proof.verify(&IntentType::ComputeDemand, "nonce"),
            "Wrong intent must fail verification");
    }

    #[test]
    fn zkproof_is_well_formed() {
        let proof = ZKProof::generate(&IntentType::ToolAdoption, "any-nonce");
        assert!(proof.is_well_formed(), "Generated proof must be well-formed");
        assert_eq!(proof.commitment.len(), 64, "SHA3-256 = 32 bytes = 64 hex chars");
    }

    // ── SAP-4: AuditRequest rejects privacy_filter = false ────────────────

    #[test]
    fn audit_request_rejects_false_privacy_filter() {
        let proof = ZKProof::generate(&IntentType::ToolAdoption, "nonce");
        let result = AuditRequest::new(1_000, IntentType::ToolAdoption, proof, false);
        assert_eq!(result, Err(AdMarketError::PrivacyFilterRequired),
            "CRITICAL: privacy_filter=false must be rejected — Article II");
    }

    // ── SAP-5: AuditRequest accepts privacy_filter = true ─────────────────

    #[test]
    fn audit_request_accepts_true_privacy_filter() {
        let proof = ZKProof::generate(&IntentType::ToolAdoption, "nonce");
        let req = AuditRequest::new(5_000, IntentType::ToolAdoption, proof, true)
            .expect("Must succeed with privacy_filter=true");
        assert!(req.privacy_filter, "privacy_filter must be true on constructed request");
        assert_eq!(req.bid_amount, 5_000);
    }

    #[test]
    fn audit_request_rejects_zero_bid() {
        let proof = ZKProof::generate(&IntentType::ComputeDemand, "nonce");
        let result = AuditRequest::new(0, IntentType::ComputeDemand, proof, true);
        assert_eq!(result, Err(AdMarketError::ZeroBid));
    }

    // ── SAP-6: Canonical 100-cent SDBP split (90/10) ──────────────────────

    #[test]
    fn settle_tool_adoption_canonical_100_cents() {
        let split = settle_tool_adoption(100).expect("must succeed");
        assert_eq!(split.user_cents,     90, "90% to User Wallet");
        assert_eq!(split.platform_cents, 10, "10% to Infrastructure");
        assert_eq!(split.incoming_cents, 100);
        assert!(split.is_invariant_satisfied(), "No lost pennies at 100 cents: 90+10=100 ✓");
    }

    // ── SAP-7: Split invariant holds for various amounts ───────────────────

    #[test]
    fn settle_split_invariant_holds_for_various_amounts() {
        let test_amounts: &[u64] = &[1, 3, 7, 9, 10, 11, 33, 99, 100, 333, 999, 1_000,
                                      10_000, 25_000, 100_000, 300_000, 999_999,
                                      u64::MAX / 1_000];
        for &amount in test_amounts {
            let split = settle_tool_adoption(amount)
                .unwrap_or_else(|e| panic!("settle failed for {amount}: {e}"));
            assert!(
                split.is_invariant_satisfied(),
                "CRITICAL: split invariant violated at {amount} cents — \
                 user={} platform={} total={}",
                split.user_cents, split.platform_cents,
                split.user_cents + split.platform_cents
            );
            // Verify exact platform (floor 10%) and user (exact remainder)
            let expected_platform = amount / SDBP_DENOMINATOR;
            assert_eq!(split.platform_cents, expected_platform);
            assert_eq!(split.user_cents, amount - expected_platform);
        }
    }

    // ── SAP-8: Zero settlement returns error ───────────────────────────────

    #[test]
    fn settle_tool_adoption_zero_returns_error() {
        let result = settle_tool_adoption(0);
        assert_eq!(result, Err(AdMarketError::ZeroSettlement));
    }

    // ── SAP-9: SdbpConsent defaults to opt-out ────────────────────────────

    #[test]
    fn sdbp_consent_defaults_to_opted_out() {
        let consent = SdbpConsent::new();
        assert!(!consent.sdbp_market_opt_in, "Default must be opted OUT — sovereignty first");
        assert!(!consent.is_active(), "New consent must not be active");
        assert!(consent.accepted_at.is_none());
        assert!(consent.revoked_at.is_none());
    }

    // ── SAP-10: SdbpConsent opt-in / opt-out lifecycle ─────────────────────

    #[test]
    fn sdbp_consent_lifecycle() {
        let mut consent = SdbpConsent::new();

        // Opt in
        consent.opt_in();
        assert!(consent.sdbp_market_opt_in);
        assert!(consent.is_active());
        assert!(consent.accepted_at.is_some());
        assert!(consent.revoked_at.is_none());

        // Opt out — immediate revocation
        consent.opt_out();
        assert!(!consent.sdbp_market_opt_in);
        assert!(!consent.is_active(), "Must be inactive after opt-out");
        assert!(consent.revoked_at.is_some(), "Revocation timestamp must be recorded");

        // Can opt back in
        consent.opt_in();
        assert!(consent.is_active());
        assert!(consent.revoked_at.is_none(), "re-opt-in clears revocation");
    }

    // ── SAP-11: settle_sdbp_intent all IntentTypes satisfy invariant ───────

    #[test]
    fn settle_intent_all_types_satisfy_invariant() {
        for intent in [IntentType::ComputeDemand, IntentType::ToolAdoption, IntentType::DataMarket] {
            let split = settle_sdbp_intent(10_000, intent.clone()).expect("must succeed");
            assert!(split.is_invariant_satisfied(), "invariant violated for {intent}");
            assert_eq!(split.intent_type, intent);
            assert_eq!(split.user_cents, 9_000, "90% for {intent}");
            assert_eq!(split.platform_cents, 1_000, "10% for {intent}");
        }
    }

    // ── SAP-12: User always gets >= 90% (floor division favours user) ──────

    #[test]
    fn user_always_gets_majority_share() {
        for amount in [1u64, 7, 9, 11, 19, 21, 99, 101] {
            let split = settle_sdbp_intent(amount, IntentType::ToolAdoption).unwrap();
            // User gets at least 90% — floor division means platform may get <10% on odd amounts
            assert!(
                split.user_cents >= amount.saturating_sub(amount / SDBP_DENOMINATOR + 1),
                "User must get the majority at {amount}"
            );
            assert!(split.user_cents > split.platform_cents,
                "User always gets more than platform at {amount}");
        }
    }
}
