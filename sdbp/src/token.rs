// AUTARCH Sovereign — SDBP Token Mechanics
// Handles VVV (Venice AI) and DIEM token ledger operations in-memory.
// No external blockchain calls — stub ledger that models real balance logic.
// Zero-Trace: ledger lives in RAM only; no write-through to disk.

use std::collections::HashMap;

use crate::{
    error::SdbpError,
    types::{ParticipantId, TokenAmount, TokenType},
};

// ── Ledger entry ──────────────────────────────────────────────────────────────

/// Per-participant, per-token balance record.
#[derive(Debug, Clone)]
pub struct LedgerEntry {
    pub participant_id: ParticipantId,
    pub token: TokenType,
    /// Available (spendable) balance.
    pub balance: u64,
    /// Funds locked in active escrow positions.
    pub escrowed: u64,
}

impl LedgerEntry {
    fn new(participant_id: ParticipantId, token: TokenType, initial_balance: u64) -> Self {
        Self { participant_id, token, balance: initial_balance, escrowed: 0 }
    }

    /// Total of balance + escrowed (gross holdings).
    pub fn total(&self) -> u64 {
        self.balance.saturating_add(self.escrowed)
    }
}

// ── Escrow record ─────────────────────────────────────────────────────────────

/// A discrete escrow lock held on behalf of an ongoing auction or proposal.
#[derive(Debug, Clone)]
pub struct EscrowRecord {
    pub escrow_id: uuid::Uuid,
    pub participant_id: ParticipantId,
    pub amount: TokenAmount,
    /// Whether the escrow has been released or consumed.
    pub released: bool,
}

// ── Token mechanics ───────────────────────────────────────────────────────────

/// In-memory token ledger supporting balance queries, escrow, and settlement.
///
/// Keyed by `(ParticipantId, TokenType)` → `LedgerEntry`.
#[derive(Debug, Default)]
pub struct TokenMechanics {
    ledger: HashMap<(ParticipantId, String), LedgerEntry>,
    escrows: HashMap<uuid::Uuid, EscrowRecord>,
}

impl TokenMechanics {
    pub fn new() -> Self {
        Self::default()
    }

    // ── Account management ─────────────────────────────────────────────────

    /// Credit `amount` tokens to `participant`.  Creates ledger entry if absent.
    pub fn credit(
        &mut self,
        participant: ParticipantId,
        amount: &TokenAmount,
    ) -> Result<(), SdbpError> {
        let entry = self.get_or_create_entry(participant, &amount.token);
        entry.balance = entry
            .balance
            .checked_add(amount.amount)
            .ok_or(SdbpError::TokenAmountOverflow)?;
        Ok(())
    }

    /// Debit `amount` tokens from `participant`'s available balance.
    pub fn debit(
        &mut self,
        participant: ParticipantId,
        amount: &TokenAmount,
    ) -> Result<(), SdbpError> {
        let entry = self.get_or_create_entry(participant, &amount.token);
        if entry.balance < amount.amount {
            return Err(SdbpError::InsufficientBalance {
                required: amount.amount,
                available: entry.balance,
            });
        }
        entry.balance -= amount.amount;
        Ok(())
    }

    /// Available (non-escrowed) balance for `participant` in `token`.
    pub fn available_balance(
        &self,
        participant: ParticipantId,
        token: &TokenType,
    ) -> u64 {
        self.ledger
            .get(&(participant, token_key(token)))
            .map(|e| e.balance)
            .unwrap_or(0)
    }

    // ── Escrow ─────────────────────────────────────────────────────────────

    /// Lock `amount` from `participant` into a new escrow.  Returns the escrow ID.
    pub fn lock_escrow(
        &mut self,
        participant: ParticipantId,
        amount: &TokenAmount,
    ) -> Result<uuid::Uuid, SdbpError> {
        {
            let entry = self.get_or_create_entry(participant, &amount.token);
            if entry.balance < amount.amount {
                return Err(SdbpError::InsufficientBalance {
                    required: amount.amount,
                    available: entry.balance,
                });
            }
            entry.balance -= amount.amount;
            entry.escrowed = entry
                .escrowed
                .checked_add(amount.amount)
                .ok_or(SdbpError::TokenAmountOverflow)?;
        }

        let escrow_id = uuid::Uuid::new_v4();
        self.escrows.insert(
            escrow_id,
            EscrowRecord {
                escrow_id,
                participant_id: participant,
                amount: amount.clone(),
                released: false,
            },
        );
        Ok(escrow_id)
    }

    /// Release an escrow back to the original participant (e.g. losing bid refund).
    pub fn release_escrow(&mut self, escrow_id: uuid::Uuid) -> Result<(), SdbpError> {
        let record = self
            .escrows
            .get_mut(&escrow_id)
            .ok_or(SdbpError::LedgerEntryNotFound)?;

        if record.released {
            return Ok(()); // idempotent
        }

        record.released = true;
        let participant = record.participant_id;
        let amount = record.amount.clone();

        let entry = self.get_or_create_entry(participant, &amount.token);
        entry.escrowed = entry.escrowed.saturating_sub(amount.amount);
        entry.balance = entry
            .balance
            .checked_add(amount.amount)
            .ok_or(SdbpError::TokenAmountOverflow)?;
        Ok(())
    }

    /// Consume an escrow and transfer it to `recipient` (e.g. winning settlement).
    pub fn consume_escrow(
        &mut self,
        escrow_id: uuid::Uuid,
        recipient: ParticipantId,
    ) -> Result<(), SdbpError> {
        let (participant, amount) = {
            let record = self
                .escrows
                .get_mut(&escrow_id)
                .ok_or(SdbpError::LedgerEntryNotFound)?;

            if record.released {
                return Err(SdbpError::SettlementFailed {
                    reason: format!("escrow {escrow_id} already released"),
                });
            }
            record.released = true;
            (record.participant_id, record.amount.clone())
        };

        // Deduct from originator's escrow bucket
        {
            let entry = self.get_or_create_entry(participant, &amount.token);
            entry.escrowed = entry.escrowed.saturating_sub(amount.amount);
        }

        // Credit recipient
        {
            let dest = self.get_or_create_entry(recipient, &amount.token);
            dest.balance = dest
                .balance
                .checked_add(amount.amount)
                .ok_or(SdbpError::TokenAmountOverflow)?;
        }

        Ok(())
    }

    // ── VVV metering ───────────────────────────────────────────────────────

    /// Charge `participant` a metered VVV fee for data access.
    ///
    /// Fee is calculated as `ceil(size_bytes / 1024) * rate_per_kb`.
    pub fn charge_vvv_metered_access(
        &mut self,
        participant: ParticipantId,
        size_bytes: u64,
        rate_per_kb: u64,
    ) -> Result<TokenAmount, SdbpError> {
        let kb = size_bytes.div_ceil(1024);
        let fee = kb
            .checked_mul(rate_per_kb)
            .ok_or(SdbpError::TokenAmountOverflow)?;
        let amount = TokenAmount::vvv(fee);
        self.debit(participant, &amount)?;
        Ok(amount)
    }

    /// Return a snapshot of all ledger entries (for auditing within a session).
    pub fn snapshot(&self) -> Vec<LedgerEntry> {
        self.ledger.values().cloned().collect()
    }

    /// Return a snapshot of all escrow records.
    pub fn escrow_snapshot(&self) -> Vec<EscrowRecord> {
        self.escrows.values().cloned().collect()
    }

    /// Inject a pre-existing ledger entry, bypassing normal credit flow.
    /// Called only from `SdbpProtocol::restore_from_session()`.
    pub fn restore_ledger_entry(
        &mut self,
        participant: ParticipantId,
        token: TokenType,
        balance: u64,
        escrowed: u64,
    ) {
        let key = (participant, token_key(&token));
        self.ledger.insert(key, LedgerEntry { participant_id: participant, token, balance, escrowed });
    }

    /// Inject a pre-existing escrow record.  Called only from restore.
    pub fn restore_escrow(&mut self, record: EscrowRecord) {
        self.escrows.insert(record.escrow_id, record);
    }

    // ── Private helpers ────────────────────────────────────────────────────

    fn get_or_create_entry(
        &mut self,
        participant: ParticipantId,
        token: &TokenType,
    ) -> &mut LedgerEntry {
        self.ledger
            .entry((participant, token_key(token)))
            .or_insert_with(|| LedgerEntry::new(participant, token.clone(), 0))
    }
}

fn token_key(token: &TokenType) -> String {
    token.to_string()
}

// ── Unit tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn pid() -> ParticipantId {
        Uuid::new_v4()
    }

    #[test]
    fn credit_and_debit() {
        let mut tm = TokenMechanics::new();
        let p = pid();
        tm.credit(p, &TokenAmount::vvv(1000)).unwrap();
        assert_eq!(tm.available_balance(p, &TokenType::VVV), 1000);
        tm.debit(p, &TokenAmount::vvv(400)).unwrap();
        assert_eq!(tm.available_balance(p, &TokenType::VVV), 600);
    }

    #[test]
    fn debit_insufficient_fails() {
        let mut tm = TokenMechanics::new();
        let p = pid();
        tm.credit(p, &TokenAmount::vvv(100)).unwrap();
        assert!(matches!(
            tm.debit(p, &TokenAmount::vvv(200)),
            Err(SdbpError::InsufficientBalance { .. })
        ));
    }

    #[test]
    fn escrow_lock_and_release() {
        let mut tm = TokenMechanics::new();
        let p = pid();
        tm.credit(p, &TokenAmount::diem(500)).unwrap();
        let eid = tm.lock_escrow(p, &TokenAmount::diem(300)).unwrap();
        assert_eq!(tm.available_balance(p, &TokenType::DIEM), 200);
        tm.release_escrow(eid).unwrap();
        assert_eq!(tm.available_balance(p, &TokenType::DIEM), 500);
    }

    #[test]
    fn escrow_consume_transfers_to_recipient() {
        let mut tm = TokenMechanics::new();
        let buyer = pid();
        let seller = pid();
        tm.credit(buyer, &TokenAmount::diem(1000)).unwrap();
        let eid = tm.lock_escrow(buyer, &TokenAmount::diem(1000)).unwrap();
        tm.consume_escrow(eid, seller).unwrap();
        assert_eq!(tm.available_balance(buyer, &TokenType::DIEM), 0);
        assert_eq!(tm.available_balance(seller, &TokenType::DIEM), 1000);
    }

    #[test]
    fn vvv_metered_access_fee() {
        let mut tm = TokenMechanics::new();
        let p = pid();
        tm.credit(p, &TokenAmount::vvv(10_000)).unwrap();
        // 2048 bytes @ 1 VVV/KB = 2 VVV
        let fee = tm.charge_vvv_metered_access(p, 2048, 1).unwrap();
        assert_eq!(fee.amount, 2);
        assert_eq!(tm.available_balance(p, &TokenType::VVV), 9_998);
    }
}
