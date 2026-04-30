// SAP V1.0 Integration Test Suite — Project HERALD-BRFP
//
// Tests the complete Sovereign Data Brokerage Protocol (SDBP) pipeline:
//   Phase I  — AuditRequest schema + ZKProof attestation
//   Phase II — SDBP settlement split (u64 cents, 90% User / 10% Platform)
//   Phase III — Consent lifecycle + SDBP market opt-in
//   Phase IV  — End-to-end pipeline: bid → proof → consent → settle → route
//
// BSM-C v7.0.0 compliance checkpoints:
//   ✓ privacy_filter = true enforced by type system (construction fails otherwise)
//   ✓ All money math uses u64 cents — no f64 ever
//   ✓ Invariant: user + platform == incoming (no lost pennies, proven per test)
//   ✓ User ALWAYS receives ≥90% — sovereign competitive advantage
//   ✓ Opt-out clears items immediately, render returns None
//
// Economic Architecture Note:
//   Layer 1 — SDBP Auction (this test): 90% User / 10% Platform
//   Layer 2 — PerpetualSeal Escrow:     user routes 90% → 67% DIEM / 30% direct / 3% treasury
//   These are separate, independent layers. This test suite covers Layer 1 only.

use sdbp::ad_market::{
    settle_sdbp_intent, settle_tool_adoption, AdMarketError, AuditRequest, IntentType, SdbpConsent,
    SdbpSplit, ZKProof, SDBP_DENOMINATOR, SDBP_PLATFORM_SHARE, SDBP_USER_SHARE,
};
use uuid::Uuid;

// ── SAP Integration Phase I: Schema + Attestation ─────────────────────────────

/// SAP-INT-1: Full AuditRequest roundtrip — construction, serialization, verify.
#[test]
fn sap_int_1_audit_request_roundtrip() {
    let device_nonce = "device-nonce-session-alpha-001";
    let intent = IntentType::ToolAdoption;
    let proof = ZKProof::generate(&intent, device_nonce);

    assert!(proof.verify(&intent, device_nonce), "Local verification must pass");
    assert!(proof.is_well_formed());

    let req = AuditRequest::new(1_000, intent.clone(), proof.clone(), true)
        .expect("AuditRequest construction must succeed");

    assert_eq!(req.bid_amount, 1_000);
    assert_eq!(req.target_intent, IntentType::ToolAdoption);
    assert!(req.privacy_filter, "privacy_filter must be locked true");

    let json = serde_json::to_string(&req).expect("must serialize");
    let back: AuditRequest = serde_json::from_str(&json).expect("must deserialize");
    assert_eq!(back.id, req.id);
    assert_eq!(back.bid_amount, req.bid_amount);
    assert_eq!(back.target_intent, IntentType::ToolAdoption);
    assert!(back.privacy_filter);
}

/// SAP-INT-2: Privacy filter gate — advertiser cannot bypass Article II.
#[test]
fn sap_int_2_privacy_filter_gate_is_constitutional() {
    let proof = ZKProof::generate(&IntentType::ComputeDemand, "nonce-01");

    let attempt = AuditRequest::new(5_000, IntentType::ComputeDemand, proof.clone(), false);
    assert_eq!(
        attempt,
        Err(AdMarketError::PrivacyFilterRequired),
        "CONSTITUTIONAL GATE: privacy_filter=false must be rejected — Article II"
    );

    let ok = AuditRequest::new(5_000, IntentType::ComputeDemand, proof, true);
    assert!(ok.is_ok());
}

/// SAP-INT-3: ZKProof unlinkability — different sessions produce different commitments.
#[test]
fn sap_int_3_zkproof_unlinkability() {
    let intent = IntentType::ToolAdoption;
    let proof_session_1 = ZKProof::generate(&intent, "user-session-abc-nonce-001");
    let proof_session_2 = ZKProof::generate(&intent, "user-session-xyz-nonce-002");

    assert_ne!(
        proof_session_1.commitment,
        proof_session_2.commitment,
        "CRITICAL: Different sessions must produce different commitments — unlinkability"
    );
}

// ── SAP Integration Phase II: Settlement Math (90/10 SDBP) ───────────────────

/// SAP-INT-4: Canonical split — 100 cents → exactly 90 user + 10 platform.
#[test]
fn sap_int_4_canonical_100_cent_sdbp_split() {
    let split = settle_tool_adoption(100).expect("must succeed");

    assert_eq!(split.user_cents,      90, "SDBP: 90% to User Wallet");
    assert_eq!(split.platform_cents,  10, "SDBP: 10% to Infrastructure");
    assert_eq!(split.incoming_cents, 100);
    assert!(split.is_invariant_satisfied(), "No lost pennies: 90+10=100 ✓");
    assert_eq!(split.intent_type, IntentType::ToolAdoption);
}

/// SAP-INT-5: No lost pennies at various amounts (integer arithmetic, no f64).
#[test]
fn sap_int_5_no_lost_pennies_at_odd_amounts() {
    let tricky_amounts: &[u64] = &[
        1, 2, 3, 7, 9, 10, 11, 19, 33, 99, 100, 101, 333, 999, 1_001,
        10_007, 99_999, 100_000, 300_000,
    ];

    for &amount in tricky_amounts {
        let split = settle_tool_adoption(amount)
            .unwrap_or_else(|e| panic!("settle failed for {amount}: {e}"));

        assert!(
            split.is_invariant_satisfied(),
            "LOST PENNIES at {amount}: user={} + platform={} ≠ {}",
            split.user_cents, split.platform_cents, amount
        );

        let expected_platform = amount / SDBP_DENOMINATOR;
        assert_eq!(split.platform_cents, expected_platform,
            "Platform cents wrong at {amount}");
        assert_eq!(split.user_cents, amount - expected_platform,
            "User cents wrong at {amount}");
    }
}

/// SAP-INT-6: Constants enforce the 90/10 split law.
#[test]
fn sap_int_6_constants_enforce_split_law() {
    assert_eq!(
        SDBP_USER_SHARE + SDBP_PLATFORM_SHARE,
        SDBP_DENOMINATOR,
        "Split law: 9 + 1 must equal 10 (90% + 10% = 100%)"
    );
}

/// SAP-INT-7: User always gets more than platform (sovereignty guarantee).
#[test]
fn sap_int_7_user_always_gets_majority() {
    for amount in [1u64, 3, 9, 10, 11, 99, 100, 101, 1_000, 10_000] {
        let split = settle_tool_adoption(amount).unwrap();
        assert!(
            split.user_cents > split.platform_cents || amount == 1,
            "User must receive more than platform at {amount}"
        );
    }
}

// ── SAP Integration Phase III: Consent Lifecycle ──────────────────────────────

/// SAP-INT-8: SdbpConsent lifecycle — opt-in → opt-out → re-opt-in.
#[test]
fn sap_int_8_sdbp_consent_lifecycle() {
    let mut consent = SdbpConsent::new();

    assert!(!consent.sdbp_market_opt_in, "Default must be opted OUT");
    assert!(!consent.is_active());

    consent.opt_in();
    assert!(consent.sdbp_market_opt_in);
    assert!(consent.is_active());
    assert!(consent.accepted_at.is_some());
    assert!(consent.revoked_at.is_none());

    consent.opt_out();
    assert!(!consent.sdbp_market_opt_in);
    assert!(!consent.is_active());
    assert!(consent.revoked_at.is_some());

    consent.opt_in();
    assert!(consent.is_active());
    assert!(consent.revoked_at.is_none(), "Re-opt-in clears revocation");
}

/// SAP-INT-9: Serialization of SdbpConsent (for Krypt.DB storage).
#[test]
fn sap_int_9_sdbp_consent_serde_roundtrip() {
    let mut consent = SdbpConsent::new();
    consent.opt_in();

    let json = serde_json::to_string(&consent).expect("must serialize");
    let back: SdbpConsent = serde_json::from_str(&json).expect("must deserialize");
    assert_eq!(back.sdbp_market_opt_in, consent.sdbp_market_opt_in);
    assert_eq!(back.is_active(), consent.is_active());
}

// ── SAP Integration Phase IV: End-to-End Pipeline ─────────────────────────────

/// SAP-INT-10: Full pipeline — bid → ZKProof → AuditRequest → settle → route.
///
/// Verifies the complete SDBP V1.0 happy path with correct 90/10 economics.
#[test]
fn sap_int_10_full_tool_adoption_pipeline() {
    let advertiser_bid_cents: u64 = 2_500; // $25.00 bid

    let device_nonce = format!("secure-nonce-{}", Uuid::new_v4());
    let intent = IntentType::ToolAdoption;
    let proof = ZKProof::generate(&intent, &device_nonce);

    let req = AuditRequest::new(advertiser_bid_cents, intent.clone(), proof.clone(), true)
        .expect("AuditRequest must be accepted");
    assert!(req.privacy_filter);

    assert!(
        req.verification_proof.verify(&intent, &device_nonce),
        "On-device ZKProof verification must pass"
    );

    let split = settle_tool_adoption(req.bid_amount).expect("settlement must succeed");

    assert!(split.is_invariant_satisfied(), "No lost pennies");

    // SDBP 90/10 for $25.00 bid:
    // platform = 2500 / 10 = 250 cents ($2.50)
    // user     = 2500 - 250 = 2250 cents ($22.50) ≈ 90%
    assert_eq!(split.platform_cents, 250,  "Platform: $2.50 (10%)");
    assert_eq!(split.user_cents,    2_250, "User: $22.50 (90%)");
    assert_eq!(split.incoming_cents, 2_500);

    // Verify advertiser receipt contains NO PII
    let advertiser_receipt = serde_json::json!({
        "request_id": req.id,
        "intent_type": req.target_intent,
        "commitment": req.verification_proof.commitment,
        "bid_accepted": true,
        "privacy_filter": req.privacy_filter,
    });
    assert!(advertiser_receipt.get("user_id").is_none());
    assert!(advertiser_receipt.get("device_id").is_none());
    assert!(advertiser_receipt.get("participant_id").is_none());
}

/// SAP-INT-11: Settlement blocked for zero bids.
#[test]
fn sap_int_11_zero_bid_is_blocked() {
    let result = settle_tool_adoption(0);
    assert_eq!(result, Err(AdMarketError::ZeroSettlement));

    let proof = ZKProof::generate(&IntentType::ToolAdoption, "nonce");
    let result2 = AuditRequest::new(0, IntentType::ToolAdoption, proof, true);
    assert_eq!(result2, Err(AdMarketError::ZeroBid));
}

/// SAP-INT-12: All three IntentTypes pipeline clean with 90/10 split.
#[test]
fn sap_int_12_all_intent_types_pipeline_clean() {
    for intent in [
        IntentType::ComputeDemand,
        IntentType::ToolAdoption,
        IntentType::DataMarket,
    ] {
        let json = serde_json::to_string(&intent).expect("serialize");
        let back: IntentType = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(intent, back);

        let proof = ZKProof::generate(&intent, "nonce-for-all-intents");
        let req = AuditRequest::new(1_000, intent.clone(), proof, true)
            .expect("request must succeed");
        assert_eq!(req.target_intent, intent);

        let split = settle_sdbp_intent(req.bid_amount, req.target_intent)
            .expect("settlement must succeed");
        assert!(split.is_invariant_satisfied());
        assert_eq!(split.user_cents, 900,   "90% user at 1000 cents");
        assert_eq!(split.platform_cents, 100, "10% platform at 1000 cents");
    }
}


// ── SAP Integration Phase I: Schema + Attestation ─────────────────────────────
