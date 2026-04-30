// AUTARCH OS — SovereignEscrow Higher-Level Wrapper
// BSM-C v7.0.0 | Economic Metathesis v1.0
//
// Provides a developer-friendly API over `SovereignEscrow` for dashboards,
// CLI tools, and the SIGNAL (#28) Vanguard agent.
//
// # Responsibilities
//   - `EscrowDashboard` — RAM-only snapshot of ledger state for display.
//   - `EscrowProgress`  — Structured progress toward perpetual seal.
//   - `EscrowWrapper`   — Owns `SovereignEscrow`; adds auth, display, audit.
//
// Security Contract:
//   - `EscrowWrapper` never exposes raw ledger JSON externally.
//   - All I/O still flows through Krypt.DB (AES-256-GCM).
//   - `EscrowStatus::PanicSuspended` halts all economic operations.
//
// Article II  — Zero-Trace: no unencrypted data leaves the wrapper.
// Article VIII — No panics: all fallible paths return `EscrowError`.
// Article IX  — Perpetual seal is irreversible; wrapper enforces this.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use tracing::{info, warn};
use uuid::Uuid;

use crate::{
    krypt_store::SovereignEscrow,
    ledger::{CurrencyType, DebtLedger, LedgerEntry},
    EscrowError, SettlementResult,
};

// ── EscrowStatus ──────────────────────────────────────────────────────────────

/// Operational status of an escrow account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EscrowStatus {
    /// Escrow is active — diversions continue at 30%.
    Active,
    /// License fully paid — all future settlements go 100% to user.
    Perpetual,
    /// PANIC_LOCK is held — all economic operations are suspended.
    PanicSuspended,
}

impl std::fmt::Display for EscrowStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EscrowStatus::Active => write!(f, "ACTIVE (67/30/3 split)"),
            EscrowStatus::Perpetual => write!(f, "PERPETUAL (97% user, 3% treasury)"),
            EscrowStatus::PanicSuspended => write!(f, "SUSPENDED (PANIC_LOCK active)"),
        }
    }
}

// ── EscrowProgress ────────────────────────────────────────────────────────────

/// Structured progress snapshot for dashboard display.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowProgress {
    /// Progress percentage 0–100.
    pub pct: u8,
    /// Total license price in currency base units.
    pub target: u64,
    /// Amount paid so far (target − remaining).
    pub paid: u64,
    /// Remaining debt.
    pub remaining: u64,
    /// Total number of settlement entries recorded.
    pub entry_count: usize,
    /// Currency denomination.
    pub currency: CurrencyType,
}

impl EscrowProgress {
    fn from_ledger(ledger: &DebtLedger) -> Self {
        let paid = ledger.total_diverted();
        EscrowProgress {
            pct: ledger.progress_pct(),
            target: ledger.target_balance,
            paid,
            remaining: ledger.current_debt,
            entry_count: ledger.entries.len(),
            currency: ledger.currency.clone(),
        }
    }

    /// ASCII progress bar — 20 chars wide.
    ///
    /// Example: `[████████░░░░░░░░░░░░] 40%`
    pub fn bar(&self) -> String {
        const WIDTH: usize = 20;
        let filled = (self.pct as usize * WIDTH) / 100;
        let empty = WIDTH.saturating_sub(filled);
        format!(
            "[{}{}] {}%",
            "█".repeat(filled),
            "░".repeat(empty),
            self.pct
        )
    }
}

// ── EscrowDashboard ───────────────────────────────────────────────────────────

/// RAM-only snapshot of ledger state for display purposes.
///
/// Never serialized to disk. Constructed from a `DebtLedger` on demand.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowDashboard {
    pub participant_id: String,
    pub status: EscrowStatus,
    pub progress: EscrowProgress,
    /// Timestamp of most recent settlement (None if no settlements yet).
    pub last_settlement: Option<DateTime<Utc>>,
    /// Timestamp of perpetual seal (None if not yet perpetual).
    pub sealed_at: Option<DateTime<Utc>>,
    /// SHA3-256 of the dashboard snapshot — tamper-evident display seal.
    pub snapshot_sha3: String,
    pub generated_at: DateTime<Utc>,
}

impl EscrowDashboard {
    /// Build a dashboard snapshot from a ledger and participant ID.
    pub fn from_ledger(participant_id: impl Into<String>, ledger: &DebtLedger) -> Self {
        let participant_id = participant_id.into();
        let status = if krypt_db::is_panic_active() {
            EscrowStatus::PanicSuspended
        } else if ledger.is_perpetual {
            EscrowStatus::Perpetual
        } else {
            EscrowStatus::Active
        };

        let progress = EscrowProgress::from_ledger(ledger);
        let last_settlement = ledger.entries.last().map(|e| e.recorded_at);
        let generated_at = Utc::now();

        // Snapshot seal: SHA3-256(participant_id || pct || remaining)
        let snapshot_sha3 = {
            let mut h = Sha3_256::new();
            h.update(participant_id.as_bytes());
            h.update([progress.pct]);
            h.update(progress.remaining.to_le_bytes());
            h.finalize().iter().map(|b| format!("{b:02x}")).collect()
        };

        EscrowDashboard {
            participant_id,
            status,
            progress,
            last_settlement,
            sealed_at: ledger.sealed_at,
            snapshot_sha3,
            generated_at,
        }
    }

    /// One-line human-readable summary for CLI output.
    ///
    /// Example: `[participant-abc] ACTIVE | [████░░░░] 20% | Debt: 79,760 USD | Entries: 3`
    pub fn summary_line(&self) -> String {
        format!(
            "[{}] {} | {} | Debt: {:>10} {} | Entries: {}",
            &self.participant_id[..self.participant_id.len().min(12)],
            self.status,
            self.progress.bar(),
            self.progress.remaining,
            self.progress.currency,
            self.progress.entry_count,
        )
    }

    /// Multi-line dashboard block for terminal display.
    pub fn display_block(&self) -> String {
        let mut lines = vec![
            format!("╔══ SOVEREIGN ESCROW DASHBOARD ══╗"),
            format!("  Participant : {}", self.participant_id),
            format!("  Status      : {}", self.status),
            format!("  Progress    : {}", self.progress.bar()),
            format!("  Target      : {:>12} {}", self.progress.target, self.progress.currency),
            format!("  Paid        : {:>12} {}", self.progress.paid, self.progress.currency),
            format!("  Remaining   : {:>12} {}", self.progress.remaining, self.progress.currency),
            format!("  Settlements : {}", self.progress.entry_count),
        ];
        if let Some(ts) = self.last_settlement {
            lines.push(format!("  Last Settle : {}", ts.format("%Y-%m-%d %H:%M UTC")));
        }
        if let Some(ts) = self.sealed_at {
            lines.push(format!("  Sealed At   : {}", ts.format("%Y-%m-%d %H:%M UTC")));
        }
        lines.push(format!("  Snap SHA3   : {}…", &self.snapshot_sha3[..16]));
        lines.push(format!("╚════════════════════════════════╝"));
        lines.join("\n")
    }

    /// Returns recent N ledger entries for audit display.
    pub fn recent_entries(ledger: &DebtLedger, n: usize) -> Vec<&LedgerEntry> {
        let entries = &ledger.entries;
        let skip = entries.len().saturating_sub(n);
        entries[skip..].iter().collect()
    }
}

// ── EscrowWrapper ─────────────────────────────────────────────────────────────

/// High-level escrow management API.
///
/// Owns a `SovereignEscrow` vault and adds:
///   - SDBP transaction authentication
///   - Dashboard generation
///   - Perpetual seal ceremony coordination
///   - HERALD event hints (via returned `EscrowEvent`)
pub struct EscrowWrapper {
    vault: SovereignEscrow,
}

/// Events returned by `EscrowWrapper` operations for HERALD (#24) dispatch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EscrowEvent {
    /// Settlement committed. Contains settlement result + new dashboard.
    SettlementCommitted {
        participant_id: String,
        result: SettlementResult,
        dashboard: EscrowDashboard,
    },
    /// Perpetual seal ceremony — license debt fully cleared.
    PerpetualSeal {
        participant_id: String,
        total_paid: u64,
        entry_count: usize,
        sealed_at: DateTime<Utc>,
    },
    /// Settlement rejected (PANIC or zero value).
    SettlementRejected {
        participant_id: String,
        reason: String,
    },
}

impl EscrowWrapper {
    /// Open the vault at `db_path` with `password`.
    pub async fn open(password: &[u8], db_path: Option<&str>) -> Result<Self, EscrowError> {
        let vault = SovereignEscrow::open(password, db_path).await?;
        Ok(Self { vault })
    }

    /// Authenticate an SDBP transaction before it reaches the settlement engine.
    ///
    /// Validates:
    ///   1. `incoming_value` > 0
    ///   2. `participant_id` is non-empty and not reserved
    ///   3. PANIC_LOCK is not active
    ///
    /// Returns an `AuthToken` (SHA3-256 of the inputs) if authentication passes.
    pub fn authenticate_sdbp_transaction(
        &self,
        participant_id: &str,
        incoming_value: u64,
    ) -> Result<String, EscrowError> {
        if krypt_db::is_panic_active() {
            warn!(participant_id, "authenticate_sdbp_transaction: PANIC_LOCK active — rejected");
            return Err(EscrowError::PanicActive);
        }
        if incoming_value == 0 {
            return Err(EscrowError::ZeroValue);
        }
        if participant_id.is_empty() || participant_id == "reserved" {
            return Err(EscrowError::InvalidParticipant(participant_id.to_string()));
        }

        // Auth token: SHA3-256(participant_id || incoming_value_le8)
        let mut h = Sha3_256::new();
        h.update(participant_id.as_bytes());
        h.update(incoming_value.to_le_bytes());
        let token: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();

        info!(
            participant_id,
            incoming_value,
            auth_token = &token[..16],
            "SDBP transaction authenticated"
        );
        Ok(token)
    }

    /// Execute a settlement for `participant_id` with `incoming_value`.
    ///
    /// Full pipeline:
    ///   1. Authenticate (PANIC check + value check)
    ///   2. Load-or-create ledger from Krypt.DB
    ///   3. Execute settlement (67/30/3 pre-payoff; 97/3 post-payoff)
    ///   4. Persist updated ledger to Krypt.DB (encrypted)
    ///   5. Generate dashboard snapshot
    ///   6. Return `EscrowEvent` for HERALD dispatch
    pub async fn settle(
        &mut self,
        participant_id: &str,
        settlement_id: Uuid,
        incoming_value: u64,
        target_balance: u64,
        currency: CurrencyType,
    ) -> Result<EscrowEvent, EscrowError> {
        // Step 1: authenticate
        self.authenticate_sdbp_transaction(participant_id, incoming_value)?;

        // Step 2: load or create ledger
        let mut ledger = self
            .vault
            .load_or_create(participant_id, target_balance, currency)
            .await?;

        // Step 3 + 4: settle and persist atomically
        let result = self
            .vault
            .settle(participant_id, settlement_id, incoming_value, &mut ledger)
            .await?;

        // Step 5: dashboard
        let dashboard = EscrowDashboard::from_ledger(participant_id, &ledger);

        // Step 6: event
        let event = if result.perpetual_sealed {
            info!(
                participant_id,
                total_paid = ledger.target_balance,
                "EscrowWrapper: PERPETUAL SEAL — emitting ceremony event"
            );
            EscrowEvent::PerpetualSeal {
                participant_id: participant_id.to_string(),
                total_paid: ledger.target_balance,
                entry_count: ledger.entries.len(),
                sealed_at: ledger.sealed_at.unwrap_or_else(Utc::now),
            }
        } else {
            EscrowEvent::SettlementCommitted {
                participant_id: participant_id.to_string(),
                result,
                dashboard,
            }
        };

        Ok(event)
    }

    /// Get a dashboard snapshot for `participant_id` without making any mutations.
    pub async fn dashboard(
        &self,
        participant_id: &str,
    ) -> Result<Option<EscrowDashboard>, EscrowError> {
        match self.vault.load_ledger(participant_id).await? {
            Some(ledger) => Ok(Some(EscrowDashboard::from_ledger(participant_id, &ledger))),
            None => Ok(None),
        }
    }

    /// List all participants with active or perpetual escrows.
    pub async fn list_participants(&self) -> Result<Vec<String>, EscrowError> {
        self.vault.list_participants().await
    }

    /// Close the wrapper and wipe all RAM-resident keys.
    pub fn close(self) {
        self.vault.close();
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_PASSWORD: &[u8] = b"wrapper-test-vault-password-32x!";

    async fn open_wrapper() -> EscrowWrapper {
        EscrowWrapper::open(TEST_PASSWORD, None)
            .await
            .expect("wrapper open")
    }

    // WR-1: authenticate rejects zero value
    #[test]
    fn authenticate_rejects_zero_value() {
        let _vault = SovereignEscrow::open(TEST_PASSWORD, None);
        // Use synchronous construction via block_on isn't needed — just test the method directly
        let wrapper = EscrowWrapper {
            vault: tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(SovereignEscrow::open(TEST_PASSWORD, None))
                .unwrap(),
        };
        let result = wrapper.authenticate_sdbp_transaction("valid-participant", 0);
        assert!(matches!(result, Err(EscrowError::ZeroValue)));
        wrapper.close();
    }

    // WR-2: authenticate rejects empty participant
    #[test]
    fn authenticate_rejects_empty_participant() {
        let wrapper = EscrowWrapper {
            vault: tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(SovereignEscrow::open(TEST_PASSWORD, None))
                .unwrap(),
        };
        let result = wrapper.authenticate_sdbp_transaction("", 100);
        assert!(matches!(result, Err(EscrowError::InvalidParticipant(_))));
        wrapper.close();
    }

    // WR-3: authenticate returns deterministic SHA3 token
    #[test]
    fn authenticate_returns_sha3_token() {
        let wrapper = EscrowWrapper {
            vault: tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(SovereignEscrow::open(TEST_PASSWORD, None))
                .unwrap(),
        };
        let t1 = wrapper.authenticate_sdbp_transaction("p-001", 500).unwrap();
        let t2 = wrapper.authenticate_sdbp_transaction("p-001", 500).unwrap();
        assert_eq!(t1, t2, "same inputs must produce same token");
        assert_eq!(t1.len(), 64, "SHA3-256 hex = 64 chars");

        let t3 = wrapper.authenticate_sdbp_transaction("p-001", 501).unwrap();
        assert_ne!(t1, t3, "different value must produce different token");
        wrapper.close();
    }

    // WR-4: progress bar width is always 20 filled+empty chars
    #[test]
    fn progress_bar_is_correct_width() {
        let ledger = DebtLedger::new(100, CurrencyType::Usd);
        let p = EscrowProgress::from_ledger(&ledger);
        let bar = p.bar();
        // bar format: [<20 chars>] N%
        let inner: String = bar.chars().skip(1).take_while(|&c| c != ']').collect();
        // Each █ or ░ is one "char" but is multi-byte UTF-8; count graphemes via char count
        let grapheme_count = inner.chars().count();
        // █ is 3 bytes, so collect as chars → should be 20
        // Actually '█' is U+2588 which is 1 char, '░' is U+2591 which is 1 char
        assert_eq!(grapheme_count, 20);
    }

    // WR-5: dashboard from_ledger reflects ledger state
    #[test]
    fn dashboard_reflects_ledger() {
        let ledger = DebtLedger::new(10_000, CurrencyType::Usd);
        let dash = EscrowDashboard::from_ledger("p-dash-test", &ledger);
        assert_eq!(dash.status, EscrowStatus::Active);
        assert_eq!(dash.progress.remaining, 10_000);
        assert_eq!(dash.progress.pct, 0);
        assert!(dash.snapshot_sha3.len() == 64);
    }

    // WR-6: settle commits and returns SettlementCommitted event
    #[tokio::test]
    async fn settle_returns_committed_event() {
        let mut wrapper = open_wrapper().await;
        let event = wrapper
            .settle("wrapper-p-001", Uuid::new_v4(), 1_000, 99_700, CurrencyType::Usd)
            .await
            .unwrap();

        match event {
            EscrowEvent::SettlementCommitted { participant_id, result, dashboard } => {
                assert_eq!(participant_id, "wrapper-p-001");
                // incoming=1000: treasury=30, gross_user=300, gross_license=670
                assert_eq!(result.treasury_share, 30);
                assert_eq!(result.license_paydown, 670);
                assert_eq!(result.user_share, 300);
                assert_eq!(result.license_paydown + result.user_share + result.treasury_share, 1_000);
                assert_eq!(dashboard.progress.remaining, 99_030); // 99700 - 670
            }
            other => panic!("expected SettlementCommitted, got {:?}", other),
        }
        wrapper.close();
    }

    // WR-7: perpetual seal triggers PerpetualSeal event
    #[tokio::test]
    async fn settle_emits_perpetual_seal_event() {
        let mut wrapper = open_wrapper().await;
        // target = 100 cents; one settlement of 10_000 clears it (30% of 10_000 = 3000 > 100)
        let event = wrapper
            .settle("wrapper-seal-001", Uuid::new_v4(), 10_000, 100, CurrencyType::Usd)
            .await
            .unwrap();

        match event {
            EscrowEvent::PerpetualSeal { participant_id, total_paid, .. } => {
                assert_eq!(participant_id, "wrapper-seal-001");
                assert_eq!(total_paid, 100);
            }
            other => panic!("expected PerpetualSeal, got {:?}", other),
        }
        wrapper.close();
    }

    // WR-8: dashboard returns None for unknown participant
    #[tokio::test]
    async fn dashboard_returns_none_for_unknown() {
        let wrapper = open_wrapper().await;
        let result = wrapper.dashboard("unknown-participant-xyz").await.unwrap();
        assert!(result.is_none());
        wrapper.close();
    }

    // WR-9: list_participants grows after settlements
    #[tokio::test]
    async fn list_participants_grows() {
        let mut wrapper = open_wrapper().await;
        wrapper
            .settle("wrapper-list-a", Uuid::new_v4(), 500, 1_000, CurrencyType::Usd)
            .await
            .unwrap();
        wrapper
            .settle("wrapper-list-b", Uuid::new_v4(), 500, 1_000, CurrencyType::Vvv)
            .await
            .unwrap();

        let participants = wrapper.list_participants().await.unwrap();
        assert!(participants.contains(&"wrapper-list-a".to_string()));
        assert!(participants.contains(&"wrapper-list-b".to_string()));
        wrapper.close();
    }

    // WR-10: summary_line contains key info
    #[test]
    fn summary_line_contains_key_fields() {
        let ledger = DebtLedger::new(99_700, CurrencyType::Usd);
        let dash = EscrowDashboard::from_ledger("participant-summary-test", &ledger);
        let line = dash.summary_line();
        assert!(line.contains("ACTIVE"), "should mention status");
        assert!(line.contains("99700"), "should mention remaining debt");
    }
}
