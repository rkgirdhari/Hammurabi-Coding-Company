// AUTARCH OS — Debt Ledger
// BSM-C v7.0.0 | Economic Metathesis v2.0 — 67/30/3 Sovereign Split
//
// The DebtLedger tracks the license cost (target_balance) vs. the accumulated
// license paydowns (current_debt) on a per-user basis.
//
// Lifecycle:
//   1. Created with `target_balance` = license price in cents (e.g. 99_700 = $997.00).
//   2. Each SDBP settlement applies 67% paydown to reduce `current_debt`.
//   3. When `current_debt` reaches 0, `is_perpetual` is sealed to `true`.
//   4. Once perpetual, 97% flows to user, 3% to Vanguard Treasury forever.
//
// Article II (Zero-Trace): The ledger is serialized to disk only on explicit save.
// Article VIII: No panics — all mutations use saturating arithmetic.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use uuid::Uuid;

use crate::EscrowError;

// ── CurrencyType ───────────────────────────────────────────────────────────────

/// The monetary unit for a license agreement.
///
/// `Usd` — amounts are in USD cents (u64).
/// `Vvv` — amounts are in VVV micro-units; a VolatilityGuard check is required
///          before accepting VVV payment (10:1 fiat backstop rule).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurrencyType {
    /// US Dollars, denominated in cents (100 = $1.00).
    Usd,
    /// VVV sovereign token micro-units (subject to VolatilityGuard).
    Vvv,
}

impl std::fmt::Display for CurrencyType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CurrencyType::Usd => write!(f, "USD"),
            CurrencyType::Vvv => write!(f, "VVV"),
        }
    }
}

// ── LedgerEntry ───────────────────────────────────────────────────────────────

/// Immutable audit entry — one record per settlement diversion.
///
/// Every settlement is logged here before the ledger is updated.
/// Entries are append-only and SHA3-256 sealed for ARBITER (#1) review.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub entry_id: Uuid,
    pub settlement_id: Uuid,
    pub incoming_value: u64,
    pub user_share: u64,
    /// License paydown amount (≈67% pre-payoff; 0 post-payoff).
    pub diverted: u64,
    /// Vanguard Treasury share (3%, always).
    pub treasury_share: u64,
    pub debt_before: u64,
    pub debt_after: u64,
    pub currency: CurrencyType,
    /// SHA3-256(entry_id || settlement_id || diverted_le8 || treasury_le8 || debt_after_le8)
    pub seal_sha3: String,
    pub recorded_at: DateTime<Utc>,
}

impl LedgerEntry {
    pub(crate) fn build(
        settlement_id: Uuid,
        incoming_value: u64,
        user_share: u64,
        diverted: u64,
        treasury_share: u64,
        debt_before: u64,
        debt_after: u64,
        currency: CurrencyType,
    ) -> Self {
        let entry_id = Uuid::new_v4();
        let seal_sha3 = {
            let mut h = Sha3_256::new();
            h.update(entry_id.as_bytes());
            h.update(settlement_id.as_bytes());
            h.update(diverted.to_le_bytes());
            h.update(treasury_share.to_le_bytes());
            h.update(debt_after.to_le_bytes());
            h.finalize().iter().map(|b| format!("{b:02x}")).collect()
        };
        LedgerEntry {
            entry_id,
            settlement_id,
            incoming_value,
            user_share,
            diverted,
            treasury_share,
            debt_before,
            debt_after,
            currency,
            seal_sha3,
            recorded_at: Utc::now(),
        }
    }
}

// ── DebtLedger ────────────────────────────────────────────────────────────────

/// Sovereign license debt tracker.
///
/// Tracks how much of the license fee has been paid via SDBP settlement
/// diversions and seals the ledger to perpetual mode once the debt is cleared.
#[derive(Debug, Serialize, Deserialize)]
pub struct DebtLedger {
    /// Total license price in currency base units (e.g. cents for USD).
    pub target_balance: u64,
    /// Remaining license debt — decremented by each settlement diversion.
    /// Sealed at 0 when `is_perpetual` flips to `true`.
    pub current_debt: u64,
    /// `true` once `current_debt` reaches 0 — no further diversions occur.
    pub is_perpetual: bool,
    /// Currency unit for this ledger.
    pub currency: CurrencyType,
    /// Tamper-evident audit trail — all diversion entries, append-only.
    pub entries: Vec<LedgerEntry>,
    /// Timestamp of the final perpetual seal, if reached.
    pub sealed_at: Option<DateTime<Utc>>,
}

impl DebtLedger {
    /// Create a new ledger for a license of `target_balance` units in `currency`.
    ///
    /// `current_debt` starts equal to `target_balance`.
    pub fn new(target_balance: u64, currency: CurrencyType) -> Self {
        DebtLedger {
            target_balance,
            current_debt: target_balance,
            is_perpetual: false,
            currency,
            entries: Vec::new(),
            sealed_at: None,
        }
    }

    /// Deserialize from JSON bytes (e.g. loaded from Krypt.DB or session file).
    pub fn from_json(bytes: &[u8]) -> Result<Self, EscrowError> {
        serde_json::from_slice(bytes).map_err(EscrowError::Serde)
    }

    /// Serialize to pretty JSON for Krypt.DB persistence.
    pub fn to_json(&self) -> Result<Vec<u8>, EscrowError> {
        serde_json::to_vec_pretty(self).map_err(EscrowError::Serde)
    }

    /// Load ledger from a JSON file (session-scoped persistence).
    pub fn load<P: AsRef<std::path::Path>>(path: P) -> Result<Self, EscrowError> {
        let bytes = std::fs::read(path).map_err(EscrowError::Io)?;
        Self::from_json(&bytes)
    }

    /// Save ledger to a JSON file atomically (write-then-rename).
    pub fn save<P: AsRef<std::path::Path>>(&self, path: P) -> Result<(), EscrowError> {
        let path = path.as_ref();
        let tmp = path.with_extension("tmp");
        let json = self.to_json()?;
        std::fs::write(&tmp, &json).map_err(EscrowError::Io)?;
        std::fs::rename(&tmp, path).map_err(EscrowError::Io)?;
        Ok(())
    }

    /// Total value diverted to the treasury so far.
    pub fn total_diverted(&self) -> u64 {
        self.target_balance.saturating_sub(self.current_debt)
    }

    /// Progress percentage toward perpetual seal (0–100).
    pub fn progress_pct(&self) -> u8 {
        if self.target_balance == 0 {
            return 100;
        }
        let paid = self.total_diverted();
        ((paid as u128 * 100) / self.target_balance as u128).min(100) as u8
    }

    /// Append a diversion entry and update debt.
    ///
    /// Called exclusively by `settlement::execute_settlement()`.
    pub(crate) fn record_diversion(
        &mut self,
        settlement_id: Uuid,
        incoming_value: u64,
        user_share: u64,
        diverted: u64,
        treasury_share: u64,
    ) {
        let debt_before = self.current_debt;
        self.current_debt = self.current_debt.saturating_sub(diverted);
        let debt_after = self.current_debt;

        let entry = LedgerEntry::build(
            settlement_id,
            incoming_value,
            user_share,
            diverted,
            treasury_share,
            debt_before,
            debt_after,
            self.currency.clone(),
        );
        self.entries.push(entry);

        if self.current_debt == 0 && !self.is_perpetual {
            self.is_perpetual = true;
            self.sealed_at = Some(Utc::now());
            tracing::info!(
                target_balance = self.target_balance,
                entries = self.entries.len(),
                "DebtLedger: PERPETUAL SEAL — license fully paid"
            );
        }
    }
}
