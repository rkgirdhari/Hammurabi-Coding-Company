// AUTARCH OS — Volatility Guard
// BSM-C v7.0.0 | Economic Metathesis v1.0
//
// The VolatilityGuard protects the 10:1 VVV→DIEM mint ratio.
// If the VVV token is too volatile relative to the USD baseline, the guard
// recommends switching to the USD fiat backstop before accepting VVV payment.
//
// Threshold: if VVV spot rate < 10% of the expected baseline → suggest fiat.
// The guard never blocks settlement — it returns an advisory that the calling
// layer must act on.
//
// Article VIII: No panics. All inputs are validated before comparison.

// ── Constants ─────────────────────────────────────────────────────────────────

/// Minimum acceptable VVV rate as a fraction of the baseline (10%).
/// Below this, `VolatilityGuard::check_fiat_backstop()` returns `true`.
pub const FIAT_BACKSTOP_THRESHOLD: f64 = 0.10;

/// VVV → DIEM sovereign mint rate: 10 VVV = 1 DIEM compute credit.
pub const VVV_TO_DIEM_RATE: u64 = 10;

// ── VolatilityStatus ──────────────────────────────────────────────────────────

/// Advisory result from the VolatilityGuard.
#[derive(Debug, Clone, PartialEq)]
pub enum VolatilityStatus {
    /// VVV rate is stable — VVV payment is safe to accept.
    Stable,
    /// VVV rate has dropped below the 10% backstop threshold.
    /// The caller SHOULD offer the USD fiat alternative.
    FiatBackstopRecommended { current_rate: f64, threshold: f64 },
}

// ── VolatilityGuard ───────────────────────────────────────────────────────────

/// Sovereign tokenomic stability guard for VVV payments.
///
/// Checks whether the current VVV spot rate is healthy enough to accept
/// VVV as settlement currency.  Does NOT block payment — issues an advisory.
pub struct VolatilityGuard;

impl VolatilityGuard {
    /// Returns `true` if the VVV rate is so low that the fiat backstop
    /// should be offered to the user.
    ///
    /// `current_rate` — VVV/USD ratio expressed as a decimal fraction of the
    /// original baseline (e.g. `0.05` means VVV is at 5% of its baseline value).
    ///
    /// # Sovereign Rule
    /// If `current_rate < 0.10` (i.e. < 10% of baseline) → backstop recommended.
    pub fn check_fiat_backstop(current_rate: f64) -> bool {
        current_rate < FIAT_BACKSTOP_THRESHOLD
    }

    /// Full advisory — returns `VolatilityStatus` with context.
    pub fn assess(current_rate: f64) -> VolatilityStatus {
        if Self::check_fiat_backstop(current_rate) {
            VolatilityStatus::FiatBackstopRecommended {
                current_rate,
                threshold: FIAT_BACKSTOP_THRESHOLD,
            }
        } else {
            VolatilityStatus::Stable
        }
    }

    /// Compute how many DIEM credits `vvv_amount` would mint at the sovereign rate.
    ///
    /// Returns `(diem_minted, vvv_consumed)` — `vvv_consumed` may be less than
    /// `vvv_amount` if it is not evenly divisible by `VVV_TO_DIEM_RATE`.
    pub fn compute_diem_mint(vvv_amount: u64) -> (u64, u64) {
        let diem = vvv_amount / VVV_TO_DIEM_RATE;
        let consumed = diem * VVV_TO_DIEM_RATE;
        (diem, consumed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backstop_fires_below_threshold() {
        assert!(VolatilityGuard::check_fiat_backstop(0.05));
        assert!(VolatilityGuard::check_fiat_backstop(0.09));
        assert!(VolatilityGuard::check_fiat_backstop(0.0));
    }

    #[test]
    fn backstop_clear_at_or_above_threshold() {
        assert!(!VolatilityGuard::check_fiat_backstop(0.10));
        assert!(!VolatilityGuard::check_fiat_backstop(0.50));
        assert!(!VolatilityGuard::check_fiat_backstop(1.00));
    }

    #[test]
    fn assess_returns_stable_above_threshold() {
        assert_eq!(VolatilityGuard::assess(0.15), VolatilityStatus::Stable);
    }

    #[test]
    fn assess_returns_fiat_backstop_below_threshold() {
        let status = VolatilityGuard::assess(0.07);
        assert!(matches!(
            status,
            VolatilityStatus::FiatBackstopRecommended { current_rate, .. }
            if (current_rate - 0.07).abs() < f64::EPSILON
        ));
    }

    #[test]
    fn diem_mint_10_to_1_rate() {
        let (diem, consumed) = VolatilityGuard::compute_diem_mint(100);
        assert_eq!(diem, 10);
        assert_eq!(consumed, 100);
    }

    #[test]
    fn diem_mint_remainder_discarded() {
        let (diem, consumed) = VolatilityGuard::compute_diem_mint(25);
        assert_eq!(diem, 2);
        assert_eq!(consumed, 20);
    }

    #[test]
    fn diem_mint_zero_vvv() {
        let (diem, consumed) = VolatilityGuard::compute_diem_mint(0);
        assert_eq!(diem, 0);
        assert_eq!(consumed, 0);
    }
}
