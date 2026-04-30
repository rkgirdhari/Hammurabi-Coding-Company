// AUTARCH OS — Krypt.DB Ledger Persistence
// BSM-C v7.0.0 | Article VII (Krypt.DB Sovereignty)
//
// Replaces JSON file persistence with AES-256-GCM encrypted Krypt.DB storage.
// Every DebtLedger is stored under the key `escrow::{participant_id}::ledger`.
//
// Security Contract:
//   - Ledger bytes are encrypted by KryptDb before touching disk.
//   - `SovereignEscrow` owns the KryptDb handle; Drop wipes RAM keys.
//   - PANIC_LOCK is checked by `execute_settlement` before any mutation.
//   - No plaintext ledger data is ever written to the filesystem.
//
// Article II  — Zero-Trace: no unencrypted economic data persists.
// Article VII — Krypt.DB: all sovereign data lives inside the vault.
// Article VIII — No panics: all fallible paths return `EscrowError`.

use krypt_db::KryptDb;
use uuid::Uuid;

use crate::{
    ledger::{CurrencyType, DebtLedger},
    settlement::execute_settlement,
    EscrowError, SettlementResult,
};

// ── Key Scheme ────────────────────────────────────────────────────────────────

const KEY_PREFIX: &str = "escrow::";
const KEY_SUFFIX: &str = "::ledger";

/// Build the canonical Krypt.DB key for a participant's ledger.
///
/// Format: `escrow::{participant_id}::ledger`
pub fn ledger_key(participant_id: &str) -> String {
    format!("{KEY_PREFIX}{participant_id}{KEY_SUFFIX}")
}

// ── SovereignEscrow ───────────────────────────────────────────────────────────

/// Encrypted settlement interface over Krypt.DB.
///
/// Owns a `KryptDb` handle and provides read/write access to `DebtLedger`
/// objects through AES-256-GCM encrypted Sled storage.
///
/// # Lifecycle
/// ```text
/// SovereignEscrow::open(password, db_path) → vault
/// vault.load_or_create(participant_id, target, currency) → ledger
/// vault.settle(participant_id, settlement_id, value, ledger) → SettlementResult
/// vault.save(participant_id, &ledger)
/// vault.close()   ← wipes RAM keys
/// ```
pub struct SovereignEscrow {
    db: KryptDb,
}

impl SovereignEscrow {
    /// Open the encrypted vault at `db_path` using `password`.
    ///
    /// `password` is derived through Argon2id inside KryptDb — raw bytes, not string.
    pub async fn open(password: &[u8], db_path: Option<&str>) -> Result<Self, EscrowError> {
        let db = KryptDb::init(password, db_path)
            .await
            .map_err(|e| EscrowError::Store(e.to_string()))?;
        Ok(Self { db })
    }

    /// Load an existing ledger from Krypt.DB.
    ///
    /// Returns `Ok(None)` if no ledger exists for `participant_id`.
    pub async fn load_ledger(
        &self,
        participant_id: &str,
    ) -> Result<Option<DebtLedger>, EscrowError> {
        let key = ledger_key(participant_id);
        match self
            .db
            .get(&key)
            .await
            .map_err(|e| EscrowError::Store(e.to_string()))?
        {
            Some(bytes) => Ok(Some(DebtLedger::from_json(&bytes)?)),
            None => Ok(None),
        }
    }

    /// Persist a ledger to Krypt.DB (encrypted).
    ///
    /// The serialized JSON is encrypted by AES-256-GCM before storage.
    /// No plaintext bytes touch the filesystem.
    pub async fn save_ledger(
        &mut self,
        participant_id: &str,
        ledger: &DebtLedger,
    ) -> Result<(), EscrowError> {
        let key = ledger_key(participant_id);
        let bytes = ledger.to_json()?;
        self.db
            .set(&key, &bytes)
            .await
            .map_err(|e| EscrowError::Store(e.to_string()))
    }

    /// Load an existing ledger or create a fresh one if none exists.
    ///
    /// If creating, immediately persists the empty ledger to the vault.
    pub async fn load_or_create(
        &mut self,
        participant_id: &str,
        target_balance: u64,
        currency: CurrencyType,
    ) -> Result<DebtLedger, EscrowError> {
        if let Some(ledger) = self.load_ledger(participant_id).await? {
            return Ok(ledger);
        }
        let ledger = DebtLedger::new(target_balance, currency);
        self.save_ledger(participant_id, &ledger).await?;
        tracing::info!(
            participant_id,
            target_balance,
            "SovereignEscrow: new ledger created and persisted"
        );
        Ok(ledger)
    }

    /// Execute one settlement and atomically persist the updated ledger.
    ///
    /// This is the single economic mutation point:
    ///   1. PANIC_LOCK checked inside `execute_settlement`.
    ///   2. Ledger mutated in RAM.
    ///   3. Ledger encrypted and saved to Krypt.DB.
    ///
    /// If persistence fails the error is returned — the ledger mutation already
    /// occurred in RAM, so callers should treat `EscrowError::Store` as requiring
    /// a retry of the save step only.
    pub async fn settle(
        &mut self,
        participant_id: &str,
        settlement_id: Uuid,
        incoming_value: u64,
        ledger: &mut DebtLedger,
    ) -> Result<SettlementResult, EscrowError> {
        let result = execute_settlement(settlement_id, incoming_value, ledger)?;

        self.save_ledger(participant_id, ledger).await.map_err(|e| {
            tracing::error!(
                participant_id,
                settlement_id = %settlement_id,
                error = %e,
                "SovereignEscrow: ledger save failed after settlement — retry required"
            );
            e
        })?;

        tracing::info!(
            participant_id,
            settlement_id = %settlement_id,
            user_share = result.user_share,
            license_paydown = result.license_paydown,
            treasury_share = result.treasury_share,
            debt_remaining = result.debt_remaining,
            perpetual_sealed = result.perpetual_sealed,
            "SovereignEscrow: settlement committed to vault (67/30/3)"
        );

        Ok(result)
    }

    /// Delete a ledger from the vault (ARBITER-only operation).
    pub async fn delete_ledger(&mut self, participant_id: &str) -> Result<(), EscrowError> {
        let key = ledger_key(participant_id);
        self.db
            .delete(&key)
            .await
            .map_err(|e| EscrowError::Store(e.to_string()))
    }

    /// List all participant IDs that have a ledger in this vault.
    pub async fn list_participants(&self) -> Result<Vec<String>, EscrowError> {
        let all_keys = self
            .db
            .list_keys()
            .await
            .map_err(|e| EscrowError::Store(e.to_string()))?;

        let participants = all_keys
            .into_iter()
            .filter_map(|k| {
                k.strip_prefix(KEY_PREFIX)
                    .and_then(|s| s.strip_suffix(KEY_SUFFIX))
                    .map(|s| s.to_string())
            })
            .collect();

        Ok(participants)
    }

    /// Close the vault, wiping all RAM-resident keys (AES key + ZeroTrace session).
    pub fn close(self) {
        self.db.terminate();
        tracing::info!("SovereignEscrow: vault closed — RAM keys wiped");
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::CurrencyType;

    const TEST_PASSWORD: &[u8] = b"autarch-test-vault-password-32x!";

    async fn open_test_vault() -> SovereignEscrow {
        SovereignEscrow::open(TEST_PASSWORD, None)
            .await
            .expect("test vault open")
    }

    // KS-1: ledger_key builds canonical key
    #[test]
    fn ledger_key_format() {
        let k = ledger_key("user-abc-123");
        assert_eq!(k, "escrow::user-abc-123::ledger");
    }

    // KS-2: Vault opens without error (in-memory db)
    #[tokio::test]
    async fn vault_opens_in_memory() {
        let vault = open_test_vault().await;
        vault.close();
    }

    // KS-3: Load on missing participant returns None
    #[tokio::test]
    async fn load_missing_ledger_returns_none() {
        let vault = open_test_vault().await;
        let result = vault.load_ledger("nonexistent-participant").await.unwrap();
        assert!(result.is_none());
        vault.close();
    }

    // KS-4: Save then load round-trips correctly
    #[tokio::test]
    async fn save_and_load_roundtrip() {
        let mut vault = open_test_vault().await;
        let participant = "participant-roundtrip-001";
        let ledger = DebtLedger::new(99_700, CurrencyType::Usd);

        vault.save_ledger(participant, &ledger).await.unwrap();
        let loaded = vault.load_ledger(participant).await.unwrap().unwrap();

        assert_eq!(loaded.target_balance, 99_700);
        assert_eq!(loaded.current_debt, 99_700);
        assert!(!loaded.is_perpetual);
        vault.close();
    }

    // KS-5: load_or_create creates and persists a new ledger
    #[tokio::test]
    async fn load_or_create_initializes_new() {
        let mut vault = open_test_vault().await;
        let participant = "participant-create-002";

        let ledger = vault
            .load_or_create(participant, 50_000, CurrencyType::Usd)
            .await
            .unwrap();
        assert_eq!(ledger.target_balance, 50_000);
        assert_eq!(ledger.current_debt, 50_000);

        // Second call returns existing
        let ledger2 = vault
            .load_or_create(participant, 99_999, CurrencyType::Vvv)
            .await
            .unwrap();
        assert_eq!(ledger2.target_balance, 50_000, "should not overwrite existing");

        vault.close();
    }

    // KS-6: settle commits to vault and result is correct
    #[tokio::test]
    async fn settle_commits_to_vault() {
        let mut vault = open_test_vault().await;
        let participant = "participant-settle-003";
        let mut ledger = vault
            .load_or_create(participant, 1_000, CurrencyType::Usd)
            .await
            .unwrap();

        let result = vault
            .settle(participant, Uuid::new_v4(), 300, &mut ledger)
            .await
            .unwrap();

        // incoming=300: treasury=9, gross_user=90, gross_license=201
        // actual_paydown=201 (< debt=1000), user_share=300-9-201=90
        assert_eq!(result.treasury_share, 9);
        assert_eq!(result.license_paydown, 201);
        assert_eq!(result.user_share, 90);
        assert_eq!(result.debt_remaining, 799);

        // Reload from vault — must reflect the mutation
        let reloaded = vault.load_ledger(participant).await.unwrap().unwrap();
        assert_eq!(reloaded.current_debt, 799);
        assert_eq!(reloaded.entries.len(), 1);

        vault.close();
    }

    // KS-7: perpetual seal persists in vault
    #[tokio::test]
    async fn perpetual_seal_persists() {
        let mut vault = open_test_vault().await;
        let participant = "participant-seal-004";
        let mut ledger = vault
            .load_or_create(participant, 100, CurrencyType::Usd)
            .await
            .unwrap();

        // Single settlement that clears the debt entirely (incoming >= debt/0.3)
        let result = vault
            .settle(participant, Uuid::new_v4(), 1_000, &mut ledger)
            .await
            .unwrap();

        assert!(result.perpetual_sealed, "should be sealed after clearing debt");

        let reloaded = vault.load_ledger(participant).await.unwrap().unwrap();
        assert!(reloaded.is_perpetual);
        assert_eq!(reloaded.current_debt, 0);
        assert!(reloaded.sealed_at.is_some());

        vault.close();
    }

    // KS-8: list_participants returns correct IDs
    #[tokio::test]
    async fn list_participants_after_saves() {
        let mut vault = open_test_vault().await;
        let p1 = "participant-list-a";
        let p2 = "participant-list-b";

        vault
            .load_or_create(p1, 1_000, CurrencyType::Usd)
            .await
            .unwrap();
        vault
            .load_or_create(p2, 2_000, CurrencyType::Vvv)
            .await
            .unwrap();

        let mut participants = vault.list_participants().await.unwrap();
        participants.sort();

        assert!(participants.contains(&p1.to_string()));
        assert!(participants.contains(&p2.to_string()));

        vault.close();
    }

    // KS-9: delete_ledger removes from vault
    #[tokio::test]
    async fn delete_removes_ledger() {
        let mut vault = open_test_vault().await;
        let participant = "participant-delete-005";

        vault
            .load_or_create(participant, 500, CurrencyType::Usd)
            .await
            .unwrap();
        vault.delete_ledger(participant).await.unwrap();

        let result = vault.load_ledger(participant).await.unwrap();
        assert!(result.is_none(), "ledger should be gone after delete");

        vault.close();
    }

    // KS-10: encrypted data — raw bytes from db are not plaintext JSON
    #[tokio::test]
    async fn stored_bytes_are_encrypted() {
        let mut vault = open_test_vault().await;
        let participant = "participant-encryption-006";
        let ledger = DebtLedger::new(77_777, CurrencyType::Usd);

        vault.save_ledger(participant, &ledger).await.unwrap();

        // Access the raw storage directly to verify encryption
        let raw = vault
            .db
            .storage
            .get(&ledger_key(participant))
            .await
            .unwrap()
            .expect("should have raw bytes");

        // Raw bytes should NOT be valid UTF-8 JSON (they are AES-GCM ciphertext)
        let is_plaintext_json = serde_json::from_slice::<serde_json::Value>(&raw).is_ok();
        assert!(
            !is_plaintext_json,
            "raw vault bytes must not be plaintext JSON — encryption failed"
        );

        vault.close();
    }
}
