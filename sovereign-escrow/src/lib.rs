#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// AUTARCH OS — Sovereign Escrow
// BSM-C v7.0.0 | Economic Metathesis v1.0
// Classification: Economic | Sovereign | Zero-Trust
//
// The Sovereign Escrow crate implements the three pillars of AUTARCH's
// license-debt economy:
//
//   1. DebtLedger   — Tracks the license cost vs. accumulated diversions.
//   2. Settlement   — Applies the 30% diversion rule per SDBP transaction.
//   3. VolatilityGuard — Protects the 10:1 VVV/DIEM rate against collapse.
//
// Dependency chain:
//   sovereign-escrow → krypt-db (security_wipe::is_panic_active)
//
// Security Contract:
//   NO settlement may execute while PANIC_LOCK is held.
//   This is enforced by the FIRST instruction in `execute_settlement()`.
//
// BSM-C Laws Enforced:
//   Article II  — Zero-Trace: ledger JSON never emits encryption keys.
//   Article VIII — No panics: all fallible functions return Result.
//   Article IX  — Sovereign release: perpetual seal is irreversible.

pub mod krypt_store;
pub mod ledger;
pub mod settlement;
pub mod volatility;
pub mod wrapper;

pub use krypt_store::{ledger_key, SovereignEscrow};
pub use ledger::{CurrencyType, DebtLedger, LedgerEntry};
pub use wrapper::{EscrowDashboard, EscrowEvent, EscrowProgress, EscrowStatus, EscrowWrapper};
pub use settlement::{
    execute_settlement, SettlementResult, LICENSE_COST, LICENSE_NUMERATOR, SPLIT_DENOMINATOR, TREASURY_NUMERATOR, USER_NUMERATOR,
};
pub use volatility::{VolatilityGuard, VolatilityStatus, FIAT_BACKSTOP_THRESHOLD, VVV_TO_DIEM_RATE};

// ── EscrowError ───────────────────────────────────────────────────────────────

#[derive(Debug, thiserror::Error)]
pub enum EscrowError {
    /// The PANIC_LOCK is held — no economic operations permitted.
    #[error("Settlement suspended: PANIC_LOCK is active (system compromised)")]
    PanicActive,

    /// `incoming_value` was 0 — nothing to settle.
    #[error("Settlement value must be greater than zero")]
    ZeroValue,

    /// Invalid or reserved participant ID.
    #[error("Invalid participant ID: '{0}'")]
    InvalidParticipant(String),

    /// Krypt.DB storage/retrieval failure.
    #[error("Vault storage error: {0}")]
    Store(String),

    /// JSON serialization/deserialization failure.
    #[error("Ledger serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    /// Filesystem I/O error during ledger persistence.
    #[error("Ledger I/O error: {0}")]
    Io(#[from] std::io::Error),
}
