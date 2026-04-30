// AUTARCH OS — Settlement Engine
// BSM-C v7.0.0 | Economic Metathesis v2.0 — 67/30/3 Sovereign Split
//
// # Settlement Law (BSM-C v7.0.0 — 67/30/3 Locked)
//   - SECURITY FIRST: If `security_wipe::is_panic_active()` → reject all settlements.
//   - Pre-payoff:  67% → DIEM (license paydown), 30% → user wallet, 3% → Vanguard Treasury
//   - Post-payoff: 97% → user wallet, 3% → Vanguard Treasury (perpetual, irreversible)
//
// # Why 67/30/3?
//   - 3% is the sovereign standard for decentralization-native infrastructure.
//   - 67% license paydown converts to DIEM (Venice inference) until debt = 0.
//   - 30% immediate user reward proves the system works from day one.
//   - Evaluators recognize 3% as infrastructure, not extraction.
//
// # Double-Diversion Prevention
//   - `actual_paydown = gross_paydown.min(current_debt)` — caps license at remaining debt.
//   - Any excess above `current_debt` flows to user (not treasury, not discarded).
//   - `saturating_sub` on `current_debt` prevents numeric underflow.
//   - `record_diversion` is the single ledger mutation point.
//
// Article VIII: No panics. All branches return Result<_, EscrowError>.

use uuid::Uuid;

use crate::{
    ledger::{CurrencyType, DebtLedger},
    EscrowError,
};

// ── Constants ─────────────────────────────────────────────────────────────────

/// License paydown share: 67% of incoming → DIEM (Venice inference credit).
/// Integer arithmetic: `gross_paydown = incoming * 67 / 100` then capped at debt.
pub const LICENSE_NUMERATOR: u64 = 67;

/// User wallet share: 30% of incoming → direct VVV deposit.
pub const USER_NUMERATOR: u64 = 30;

/// Vanguard Treasury share: 3% of incoming → sovereign network maintenance.
/// Applied pre- AND post-payoff. Computed first to avoid rounding loss.
pub const TREASURY_NUMERATOR: u64 = 3;

/// Shared denominator for all split calculations.
pub const SPLIT_DENOMINATOR: u64 = 100;

/// Sovereign license face value in cents (USD). $3,000.00 = 300,000 cents.
/// At $80/month avg SDBP settlements (~55 months): Earn-to-Own in under 5 years.
/// At $250/month avg ($167.50 DIEM/mo → paydown): Sovereignty in ~18 months.
pub const LICENSE_COST: u64 = 300_000;

// ── SettlementResult ──────────────────────────────────────────────────────────

/// Output of a single `execute_settlement()` call.
///
/// # Split Summary (pre-payoff)
/// ```text
/// incoming_value = license_paydown + user_share + treasury_share
///                ≈ 67%            + 30%         + 3%
/// ```
/// Post-payoff: `license_paydown = 0`, `user_share ≈ 97%`, `treasury_share ≈ 3%`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SettlementResult {
    pub settlement_id: Uuid,
    /// 30% pre-payoff → direct VVV deposit; 97% post-payoff.
    pub user_share: u64,
    /// 67% pre-payoff → DIEM conversion for license paydown; 0 post-payoff.
    pub license_paydown: u64,
    /// 3% always → Vanguard Treasury (sovereign network maintenance).
    pub treasury_share: u64,
    /// Remaining license debt after this settlement.
    pub debt_remaining: u64,
    /// `true` if this settlement triggered the perpetual seal.
    pub perpetual_sealed: bool,
    /// Currency denomination of all amounts.
    pub currency: CurrencyType,
}

// ── Core settlement function ──────────────────────────────────────────────────

/// Execute a sovereign settlement against the debt ledger (67/30/3 split).
///
/// # Split Rules
/// **Pre-payoff (debt > 0):**
/// - `treasury_share  = incoming * 3 / 100` (Vanguard Treasury, always first)
/// - `gross_user      = incoming * 30 / 100`
/// - `gross_license   = incoming - gross_user - treasury_share` (≈67%, captures rounding)
/// - `actual_paydown  = gross_license.min(current_debt)` (capped at remaining debt)
/// - `user_share      = incoming - treasury_share - actual_paydown` (user gets excess when debt < gross)
///
/// **Post-payoff (is_perpetual = true):**
/// - `treasury_share = incoming * 3 / 100`
/// - `user_share     = incoming - treasury_share` (≈97%)
/// - `license_paydown = 0`
///
/// # Errors
/// - `EscrowError::PanicActive` — `PANIC_LOCK` is held.
/// - `EscrowError::ZeroValue` — `incoming_value` is 0.
pub fn execute_settlement(
    settlement_id: Uuid,
    incoming_value: u64,
    ledger: &mut DebtLedger,
) -> Result<SettlementResult, EscrowError> {
    // ── SECURITY GATE (must run before any economic logic) ────────────────
    if krypt_db::is_panic_active() {
        tracing::error!("Settlement SUSPENDED — PANIC_LOCK active (system compromised)");
        return Err(EscrowError::PanicActive);
    }

    if incoming_value == 0 {
        return Err(EscrowError::ZeroValue);
    }

    // 3% Vanguard Treasury — computed first on gross value (pre- and post-payoff)
    let treasury_share = incoming_value * TREASURY_NUMERATOR / SPLIT_DENOMINATOR;

    // ── POST-PAYOFF PATH: 97% user, 3% treasury ───────────────────────────
    if ledger.is_perpetual {
        let user_share = incoming_value.saturating_sub(treasury_share);
        tracing::debug!(
            settlement_id = %settlement_id,
            incoming_value,
            user_share,
            treasury_share,
            "Settlement: post-payoff (97/3)"
        );
        return Ok(SettlementResult {
            settlement_id,
            user_share,
            license_paydown: 0,
            treasury_share,
            debt_remaining: 0,
            perpetual_sealed: false, // already sealed — this is steady state
            currency: ledger.currency.clone(),
        });
    }

    // ── PRE-PAYOFF PATH: 67% license, 30% user, 3% treasury ──────────────
    // Gross user share (30%)
    let gross_user = incoming_value * USER_NUMERATOR / SPLIT_DENOMINATOR;

    // Gross license paydown captures the remainder (≈67%, absorbs rounding)
    let gross_license = incoming_value
        .saturating_sub(gross_user)
        .saturating_sub(treasury_share);

    // Cap: cannot pay down more than remaining debt
    let actual_paydown = gross_license.min(ledger.current_debt);

    // User gets the excess when debt < gross_license (license paid off mid-settlement)
    let user_share = incoming_value
        .saturating_sub(treasury_share)
        .saturating_sub(actual_paydown);

    let debt_before = ledger.current_debt;

    // Atomic ledger mutation (appends entry, decrements debt, maybe seals)
    ledger.record_diversion(settlement_id, incoming_value, user_share, actual_paydown, treasury_share);

    let perpetual_sealed = ledger.is_perpetual && debt_before > 0;

    tracing::info!(
        settlement_id = %settlement_id,
        incoming_value,
        user_share,
        license_paydown = actual_paydown,
        treasury_share,
        debt_remaining = ledger.current_debt,
        perpetual_sealed,
        "Settlement executed (67/30/3)"
    );

    Ok(SettlementResult {
        settlement_id,
        user_share,
        license_paydown: actual_paydown,
        treasury_share,
        debt_remaining: ledger.current_debt,
        perpetual_sealed,
        currency: ledger.currency.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::DebtLedger;

    fn usd_ledger(target: u64) -> DebtLedger {
        DebtLedger::new(target, CurrencyType::Usd)
    }
    fn sid() -> Uuid { Uuid::new_v4() }

    // SE-1: 67/30/3 split on standard settlement (1000 incoming)
    #[test]
    fn split_67_30_3_on_standard_settlement() {
        let mut ledger = usd_ledger(99_700);
        let r = execute_settlement(sid(), 1_000, &mut ledger).unwrap();

        // treasury = 1000 * 3/100 = 30
        // gross_user = 1000 * 30/100 = 300
        // gross_license = 1000 - 300 - 30 = 670
        assert_eq!(r.treasury_share, 30,   "3% treasury");
        assert_eq!(r.user_share, 300,       "30% user");
        assert_eq!(r.license_paydown, 670,  "67% license paydown");
        assert_eq!(r.license_paydown + r.user_share + r.treasury_share, 1_000, "must sum to incoming");
        assert_eq!(r.debt_remaining, 99_030);
    }

    // SE-2: License paydown capped at remaining debt; excess flows to user
    #[test]
    fn paydown_capped_at_debt_excess_to_user() {
        let mut ledger = usd_ledger(100); // only 100 debt remaining
        let r = execute_settlement(sid(), 1_000, &mut ledger).unwrap();

        // treasury = 30, gross_license = 670, cap at 100
        // user = 1000 - 30 - 100 = 870
        assert_eq!(r.treasury_share, 30);
        assert_eq!(r.license_paydown, 100,   "capped at remaining debt");
        assert_eq!(r.user_share, 870,         "user gets excess");
        assert_eq!(r.license_paydown + r.user_share + r.treasury_share, 1_000);
        assert_eq!(r.debt_remaining, 0);
        assert!(r.perpetual_sealed);
    }

    // SE-3: Post-payoff → 97/3 split (no license paydown)
    #[test]
    fn post_payoff_split_97_3() {
        let mut ledger = usd_ledger(0);
        ledger.is_perpetual = true;

        let r = execute_settlement(sid(), 1_000, &mut ledger).unwrap();

        assert_eq!(r.treasury_share, 30,   "3% treasury");
        assert_eq!(r.user_share, 970,       "97% user");
        assert_eq!(r.license_paydown, 0,    "no paydown post-perpetual");
        assert_eq!(r.user_share + r.treasury_share, 1_000);
        assert!(!r.perpetual_sealed, "already perpetual — not a new sealing event");
    }

    // SE-4: Perpetual seal triggered when debt cleared
    #[test]
    fn triggers_perpetual_seal_when_debt_cleared() {
        let mut ledger = usd_ledger(670); // exactly one settlement's worth of paydown
        let r = execute_settlement(sid(), 1_000, &mut ledger).unwrap();

        assert_eq!(r.license_paydown, 670);
        assert_eq!(r.debt_remaining, 0);
        assert!(r.perpetual_sealed);
        assert!(ledger.is_perpetual);
        assert!(ledger.sealed_at.is_some());
    }

    // SE-5: Zero value returns error
    #[test]
    fn zero_value_returns_error() {
        let mut ledger = usd_ledger(10_000);
        let err = execute_settlement(sid(), 0, &mut ledger).unwrap_err();
        assert!(matches!(err, EscrowError::ZeroValue));
    }

    // SE-6: Multiple settlements accumulate correctly
    #[test]
    fn multiple_settlements_reduce_debt_correctly() {
        let mut ledger = usd_ledger(10_000);

        // 5 settlements of 100 each: paydown per call = 67
        for i in 1..=5u64 {
            execute_settlement(sid(), 100, &mut ledger).unwrap();
            assert_eq!(ledger.current_debt, 10_000 - i * 67, "iteration {i}");
        }
        assert_eq!(ledger.entries.len(), 5);
    }

    // SE-7: Saturating arithmetic — tiny debt, large settlement
    #[test]
    fn saturating_prevents_underflow() {
        let mut ledger = usd_ledger(10); // tiny debt
        let r = execute_settlement(sid(), 1_000, &mut ledger).unwrap();

        // treasury=30, gross_license=670, capped at 10
        // user = 1000 - 30 - 10 = 960
        assert_eq!(r.license_paydown, 10,  "capped at 10");
        assert_eq!(r.treasury_share, 30);
        assert_eq!(r.user_share, 960);
        assert_eq!(ledger.current_debt, 0);
    }

    // SE-8: LedgerEntry appended with correct diverted amount and SHA3 seal
    #[test]
    fn ledger_entry_appended_and_sealed() {
        let mut ledger = usd_ledger(10_000);
        execute_settlement(sid(), 1_000, &mut ledger).unwrap();

        assert_eq!(ledger.entries.len(), 1);
        let entry = &ledger.entries[0];
        assert_eq!(entry.incoming_value, 1_000);
        assert_eq!(entry.diverted, 670);         // license_paydown stored as diverted
        assert_eq!(entry.treasury_share, 30);
        assert_eq!(entry.seal_sha3.len(), 64);
    }

    // SE-9: Progress percentage tracks correctly (67% paydown per $1 in)
    #[test]
    fn progress_pct_tracks_payment() {
        let mut ledger = usd_ledger(670);
        assert_eq!(ledger.progress_pct(), 0);

        execute_settlement(sid(), 1_000, &mut ledger).unwrap();
        assert_eq!(ledger.progress_pct(), 100); // 670 paid off 670
    }

    // SE-10: VVV currency preserved in result
    #[test]
    fn vvv_currency_preserved_in_result() {
        let mut ledger = DebtLedger::new(10_000, CurrencyType::Vvv);
        let r = execute_settlement(sid(), 1_000, &mut ledger).unwrap();
        assert_eq!(r.currency, CurrencyType::Vvv);
    }
}

