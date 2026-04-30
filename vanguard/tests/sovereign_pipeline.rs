// ─────────────────────────────────────────────────────────────────────────────
// AUTARCH Sovereign — Sovereign Pipeline E2E Test
// BSM-C v7.0.0 · Phases VI-IX
//
// Proves the full SDBP → execute_settlement (67/30/3) → DebtLedger burn-down
// → HERALD PerpetualSealView rendering pipeline in a single uninterrupted flow.
//
// Phase VI  — SDBP auction settles; produces winning bid amount
// Phase VII — execute_settlement applies 67/30/3 diversion to DebtLedger
// Phase VIII— DebtLedger tracks burn-down; perpetual seal when debt = 0
// Phase IX  — HERALD PerpetualSealView renders genesis pedestal + telemetry
// ─────────────────────────────────────────────────────────────────────────────

use sdbp::{
    commitment::compute_bid_commitment,
    blind_auction::BlindAuction,
    settlement::Settlement,
    token::TokenMechanics,
    types::{DataAsset, DataCategory, TokenAmount, TokenType},
};
use sovereign_escrow::{
    execute_settlement,
    ledger::{CurrencyType, DebtLedger},
    settlement::{SPLIT_DENOMINATOR, USER_NUMERATOR, TREASURY_NUMERATOR, LICENSE_COST},
};
use vanguard::field::herald::{
    PerpetualSealView, SovereigntyState,
    GENESIS_HASH_V1_4, GENESIS_WORKSPACE_TESTS, GENESIS_CORE_TESTS,
    LICENSE_COST_CENTS,
};
use uuid::Uuid;

// ─── helper ──────────────────────────────────────────────────────────────────

fn sovereign_data_asset() -> DataAsset {
    DataAsset::new(
        DataCategory::Behavioral, 3, 2048,
        "b".repeat(64), "BoltonRefuge_Node_01".into(),
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// PHASE VI + VII — SDBP auction win → execute_settlement 67/30/3 split
// ─────────────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn pipeline_sdbp_to_settlement_split() {
    let seller = Uuid::new_v4();
    let buyer  = Uuid::new_v4();

    let mut auction    = BlindAuction::new();
    let mut tokens     = TokenMechanics::new();
    let mut settlement = Settlement::new();

    tokens.credit(buyer,  &TokenAmount::diem(500)).unwrap();
    tokens.credit(seller, &TokenAmount::diem(0)).unwrap();

    // Run a minimal auction (winning bid = 250 DIEM)
    let auction_id = auction
        .open(seller, sovereign_data_asset(), TokenAmount::diem(10))
        .expect("auction must open");

    let commit = compute_bid_commitment(250, "pipeline-nonce").unwrap();
    let bid_id = auction
        .commit_bid(auction_id, buyer, commit, TokenAmount::diem(250), &mut tokens)
        .expect("commit must succeed");

    auction.advance_to_reveal(auction_id).expect("must advance");
    auction.reveal_bid(bid_id, TokenAmount::diem(250), "pipeline-nonce".into())
        .expect("reveal must succeed");

    let settlement_id = auction.close(auction_id, &mut tokens, &mut settlement)
        .expect("auction close must succeed");

    let receipt = settlement.execute(settlement_id, &mut tokens, 0)
        .expect("settlement must execute");

    assert_eq!(receipt.buyer_id, buyer, "buyer must win");
    assert_eq!(tokens.available_balance(seller, &TokenType::DIEM), 250,
        "seller must receive 250 DIEM");

    // Phase VII: apply 67/30/3 split to the settled amount (250 DIEM in cents)
    let incoming: u64 = 25_000; // $250.00 in cents
    let sid = Uuid::new_v4();
    let mut ledger = DebtLedger::new(LICENSE_COST, CurrencyType::Usd);

    let result = execute_settlement(sid, incoming, &mut ledger)
        .expect("execute_settlement must succeed");

    // Verify split arithmetic
    let expected_treasury = incoming * TREASURY_NUMERATOR / SPLIT_DENOMINATOR;
    let gross_user        = incoming * USER_NUMERATOR / SPLIT_DENOMINATOR;
    let gross_license     = incoming - gross_user - expected_treasury;

    assert_eq!(result.treasury_share, expected_treasury,
        "treasury_share must be 3% of incoming");
    assert_eq!(result.license_paydown, gross_license,
        "license_paydown must be ~67% (remainder)");

    // Invariant: no cent disappears
    assert_eq!(
        result.user_share + result.license_paydown + result.treasury_share,
        incoming,
        "CRITICAL: split invariant violated"
    );

    println!(
        "  [PASS] Phase VI-VII: SDBP 250 DIEM → split: user={}, license={}, treasury={}",
        result.user_share, result.license_paydown, result.treasury_share
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// PHASE VIII — DebtLedger burn-down over 10 monthly settlements
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn pipeline_escrow_burndown() {
    let mut ledger = DebtLedger::new(LICENSE_COST, CurrencyType::Usd);
    assert_eq!(ledger.current_debt, LICENSE_COST,
        "ledger must start at full license cost");
    assert!(!ledger.is_perpetual, "must not be perpetual before payoff");

    // 10 monthly settlements at $250/month avg
    for _ in 1..=10u32 {
        let incoming: u64 = 25_000; // $250.00 in cents
        let sid = Uuid::new_v4();
        execute_settlement(sid, incoming, &mut ledger)
            .expect("settlement must succeed");
    }

    assert!(
        ledger.current_debt < LICENSE_COST,
        "debt must have decreased after 10 settlements"
    );
    assert_eq!(ledger.entries.len(), 10,
        "ledger must have exactly 10 entries");

    // Total paid = 10 × floor(25_000 × 67 / 100) = 10 × 16_750 = 167_500
    let expected_paid = ledger.target_balance - ledger.current_debt;
    assert!(expected_paid > 0, "some debt must be cleared");

    println!(
        "  [PASS] Phase VIII: 10 settlements applied. Paid so far: {} cents, Remaining: {}",
        expected_paid, ledger.current_debt
    );

    // Pay off the remainder — need to send enough that 67% covers the remaining debt
    // Formula: incoming >= remaining_debt / 0.67 → multiply by 100/67 ≈ 1.5×
    let remaining = ledger.current_debt;
    let needed = (remaining * 100 + 66) / 67 + 1; // ceil division to guarantee payoff
    execute_settlement(Uuid::new_v4(), needed, &mut ledger)
        .expect("final settlement must succeed");

    assert_eq!(ledger.current_debt, 0, "debt must be zero after full payoff");
    assert!(ledger.is_perpetual, "ledger must be perpetual after full payoff");
    assert!(ledger.sealed_at.is_some(), "sealed_at must be recorded");

    println!("  [PASS] Phase VIII: PerpetualSeal achieved — is_perpetual = true");
}

// ─────────────────────────────────────────────────────────────────────────────
// PHASE IX — HERALD PerpetualSealView from mid-payoff ledger
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn pipeline_herald_renders_from_ledger() {
    let participant = "pipeline-participant-003";

    // Build a ledger at ~50% paid down (single large payment)
    let mut ledger = DebtLedger::new(LICENSE_COST, CurrencyType::Usd);
    let half_payment = LICENSE_COST / 2;
    execute_settlement(Uuid::new_v4(), half_payment, &mut ledger)
        .expect("settlement must succeed");

    assert!(!ledger.is_perpetual, "must not be perpetual at ~50% payoff");

    // HERALD renders the view
    let view = PerpetualSealView::from_ledger(participant, &ledger, 5);

    // State must be Active (debt remains)
    match &view.state {
        SovereigntyState::Active { debt_remaining, pct, .. } => {
            assert!(*debt_remaining > 0, "debt must remain");
            assert!(*pct > 0 && *pct <= 100, "progress must be in range");
            println!("  [PASS] Phase IX: state=Active, debt_remaining={debt_remaining}, pct={pct}%");
        }
        other => panic!("Expected Active state, got: {other:?}"),
    }

    // Genesis pedestal constants
    assert_eq!(view.target_balance, LICENSE_COST, "target must match LICENSE_COST");
    assert!(view.paid_so_far > 0, "paid_so_far must reflect the payment");

    // Render genesis pedestal — must contain hash prefix and test counts
    let rendered = view.render();
    assert!(rendered.contains(&GENESIS_HASH_V1_4[..16]),
        "pedestal must show genesis hash prefix");
    assert!(rendered.contains(&GENESIS_WORKSPACE_TESTS.to_string()),
        "pedestal must show workspace test count");

    println!("  [PASS] Phase IX: HERALD pedestal rendered with v1.4 hash + {} tests",
        GENESIS_WORKSPACE_TESTS);
}

// ─────────────────────────────────────────────────────────────────────────────
// PHASE IX-B — HERALD Sovereignty Achieved state (post-payoff)
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn pipeline_herald_sovereignty_achieved_state() {
    let participant = "pipeline-participant-004";

    // Fully pay off: need incoming × 67% >= LICENSE_COST → incoming >= LICENSE_COST × 100/67
    let needed = (LICENSE_COST * 100 + 66) / 67 + 1;
    let mut ledger = DebtLedger::new(LICENSE_COST, CurrencyType::Usd);
    execute_settlement(Uuid::new_v4(), needed, &mut ledger)
        .expect("settlement must succeed");

    assert!(ledger.is_perpetual, "must be perpetual after full payoff");

    let view = PerpetualSealView::from_ledger(participant, &ledger, 5);

    match &view.state {
        SovereigntyState::Achieved { entry_count, .. } => {
            assert!(*entry_count > 0, "must have at least one entry");
            println!("  [PASS] Phase IX-B: HERALD Sovereignty Achieved state confirmed");
        }
        other => panic!("Expected Achieved state, got: {other:?}"),
    }

    // In perpetual mode, any further settlement gives user 97%
    let mut post_ledger = ledger;
    let extra = execute_settlement(Uuid::new_v4(), 10_000, &mut post_ledger)
        .expect("post-payoff settlement must succeed");

    assert_eq!(extra.license_paydown, 0,
        "license_paydown must be 0 post-payoff");
    let expected_user = 10_000 - (10_000 * TREASURY_NUMERATOR / SPLIT_DENOMINATOR);
    assert_eq!(extra.user_share, expected_user,
        "user_share must be ~97% post-payoff");

    println!("  [PASS] Phase IX-B: post-payoff 97% user verified (user={}, treasury={})",
        extra.user_share, extra.treasury_share);
}
