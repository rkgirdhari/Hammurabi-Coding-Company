// AUTARCH Sovereign — SDBP Settlement Engine
// Finalizes trades; issues tamper-evident receipts stored in RAM only.
// Zero-Trace: no settlement data is written to disk or emitted externally.

use std::collections::HashMap;

use chrono::Utc;
use uuid::Uuid;

use crate::{
    commitment::sha3_hex,
    error::SdbpError,
    token::TokenMechanics,
    types::{
        DataAsset, ParticipantId, SettlementId, SourceKind, TokenAmount, TransactionReceipt,
    },
};

// ── Settlement record ─────────────────────────────────────────────────────────

/// Internal state of a pending settlement before it is executed.
#[derive(Debug, Clone)]
pub struct PendingSettlement {
    pub id: SettlementId,
    pub source_id: Uuid,
    pub source_kind: SourceKind,
    pub buyer_id: ParticipantId,
    pub seller_id: ParticipantId,
    pub asset: DataAsset,
    pub amount: TokenAmount,
    /// Escrow ID that must be consumed to complete the settlement.
    pub escrow_id: Uuid,
    pub executed: bool,
}

// ── Settlement store ──────────────────────────────────────────────────────────

/// Manages pending settlements and their final receipts.
///
/// All state is RAM-only (Zero-Trace).
#[derive(Debug, Default)]
pub struct Settlement {
    pending: HashMap<SettlementId, PendingSettlement>,
    receipts: HashMap<SettlementId, TransactionReceipt>,
}

impl Settlement {
    pub fn new() -> Self {
        Self::default()
    }

    // ── Prepare ────────────────────────────────────────────────────────────

    /// Register a pending settlement.  Returns the settlement ID.
    pub fn prepare(
        &mut self,
        source_id: Uuid,
        source_kind: SourceKind,
        buyer_id: ParticipantId,
        seller_id: ParticipantId,
        asset: DataAsset,
        amount: TokenAmount,
        escrow_id: Uuid,
    ) -> SettlementId {
        let id = Uuid::new_v4();
        self.pending.insert(
            id,
            PendingSettlement {
                id,
                source_id,
                source_kind,
                buyer_id,
                seller_id,
                asset,
                amount,
                escrow_id,
                executed: false,
            },
        );
        id
    }

    // ── Execute ────────────────────────────────────────────────────────────

    /// Execute a pending settlement:
    ///  1. Consume the buyer's escrow → credit seller.
    ///  2. Charge a VVV metered-access fee to the buyer.
    ///  3. Produce and store a tamper-evident receipt.
    pub fn execute(
        &mut self,
        settlement_id: SettlementId,
        tokens: &mut TokenMechanics,
        vvv_rate_per_kb: u64,
    ) -> Result<TransactionReceipt, SdbpError> {
        // Validate settlement exists and is not already executed.
        {
            let pending = self
                .pending
                .get(&settlement_id)
                .ok_or(SdbpError::SettlementNotFound(settlement_id))?;

            if pending.executed {
                return Err(SdbpError::SettlementAlreadyExecuted(settlement_id));
            }
        }

        // Clone fields we need before mutably borrowing.
        let (source_id, source_kind, buyer_id, seller_id, asset_id, asset_size, amount, escrow_id) = {
            let p = self.pending.get(&settlement_id).ok_or(SdbpError::SettlementNotFound(settlement_id))?;
            (
                p.source_id,
                p.source_kind.clone(),
                p.buyer_id,
                p.seller_id,
                p.asset.id,
                p.asset.size_bytes,
                p.amount.clone(),
                p.escrow_id,
            )
        };

        // Step 1: Transfer escrowed settlement amount from buyer to seller.
        tokens
            .consume_escrow(escrow_id, seller_id)
            .map_err(|e| SdbpError::SettlementFailed {
                reason: format!("escrow consume failed: {e}"),
            })?;

        // Step 2: Charge buyer VVV metered access fee.
        // BSM-C v7.0.0: hard enforcement. A zero vvv_rate_per_kb disables the fee.
        if vvv_rate_per_kb > 0 {
            tokens
                .charge_vvv_metered_access(buyer_id, asset_size, vvv_rate_per_kb)
                .map_err(|e| SdbpError::SettlementFailed {
                    reason: format!("VVV metered access fee failed: {e}"),
                })?;
        }

        // Step 3: Issue receipt.
        let receipt = build_receipt(
            settlement_id,
            source_id,
            source_kind,
            buyer_id,
            seller_id,
            asset_id,
            amount,
        );

        self.receipts.insert(settlement_id, receipt.clone());
        self.pending.get_mut(&settlement_id)
            .ok_or(SdbpError::SettlementNotFound(settlement_id))?.executed = true;

        Ok(receipt)
    }

    // ── Abort ──────────────────────────────────────────────────────────────

    /// Abort a pending settlement and release the buyer's escrow back to them.
    pub fn abort(
        &mut self,
        settlement_id: SettlementId,
        tokens: &mut TokenMechanics,
    ) -> Result<(), SdbpError> {
        let pending = self
            .pending
            .get_mut(&settlement_id)
            .ok_or(SdbpError::SettlementNotFound(settlement_id))?;

        if pending.executed {
            return Err(SdbpError::SettlementAlreadyExecuted(settlement_id));
        }

        tokens.release_escrow(pending.escrow_id).map_err(|e| {
            SdbpError::SettlementFailed { reason: format!("escrow release failed: {e}") }
        })?;

        pending.executed = true; // mark consumed so it cannot be re-aborted
        Ok(())
    }

    // ── Lookups ────────────────────────────────────────────────────────────

    /// Retrieve a completed receipt.
    pub fn get_receipt(&self, settlement_id: SettlementId) -> Option<&TransactionReceipt> {
        self.receipts.get(&settlement_id)
    }

    /// All completed receipts (session-scoped; Zero-Trace).
    pub fn all_receipts(&self) -> Vec<&TransactionReceipt> {
        self.receipts.values().collect()
    }

    // ── Snapshot / restore ─────────────────────────────────────────────────

    /// Snapshot all pending (including executed) settlements.
    pub fn pending_snapshot(&self) -> Vec<&PendingSettlement> {
        self.pending.values().collect()
    }

    /// Snapshot all receipts as `(settlement_id, receipt)` pairs.
    pub fn receipt_snapshot(&self) -> Vec<(SettlementId, &TransactionReceipt)> {
        self.receipts.iter().map(|(&sid, r)| (sid, r)).collect()
    }

    /// Inject a pre-existing pending settlement.  Called only from restore.
    pub fn restore_pending(&mut self, pending: PendingSettlement) {
        self.pending.insert(pending.id, pending);
    }

    /// Inject a pre-existing receipt with its settlement key.  Called only from restore.
    pub fn restore_receipt(&mut self, settlement_id: SettlementId, receipt: TransactionReceipt) {
        self.receipts.insert(settlement_id, receipt);
    }
}

// ── Receipt builder ────────────────────────────────────────────────────────────

fn build_receipt(
    settlement_id: SettlementId,
    source_id: Uuid,
    source_kind: SourceKind,
    buyer_id: ParticipantId,
    seller_id: ParticipantId,
    asset_id: Uuid,
    amount: TokenAmount,
) -> TransactionReceipt {
    // Integrity seal covers all identifying fields (SHA-3-256, GAP-16).
    let payload = format!(
        "{settlement_id}|{source_id}|{buyer_id}|{seller_id}|{asset_id}|{}|{}",
        amount.token, amount.amount
    );
    let seal_sha3 = sha3_hex(payload.as_bytes());

    TransactionReceipt {
        id: Uuid::new_v4(),
        source_id,
        source_kind,
        buyer_id,
        seller_id,
        asset_id,
        amount,
        seal_sha3,
        completed_at: Utc::now(),
        // Key is set by SdbpProtocol::execute_settlement() AFTER tokens are
        // transferred — keeping settlement.rs decoupled from PayloadEscrow.
        released_key: None,
    }
}

// ── Unit tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        token::TokenMechanics,
        types::{DataAsset, DataCategory, SourceKind, TokenAmount, TokenType},
    };
    use uuid::Uuid;

    fn make_asset() -> DataAsset {
        DataAsset::new(
            DataCategory::Behavioral,
            2,
            4096,
            "a".repeat(64),
            "test asset".to_string(),
        )
    }

    #[test]
    fn execute_settlement_transfers_funds() {
        let mut tokens = TokenMechanics::new();
        let buyer = Uuid::new_v4();
        let seller = Uuid::new_v4();

        tokens.credit(buyer, &TokenAmount::diem(1000)).unwrap();
        let escrow_id = tokens.lock_escrow(buyer, &TokenAmount::diem(1000)).unwrap();

        let asset = make_asset();
        let mut settlement = Settlement::new();
        let sid = settlement.prepare(
            Uuid::new_v4(),
            SourceKind::BlindAuction,
            buyer,
            seller,
            asset,
            TokenAmount::diem(1000),
            escrow_id,
        );

        let receipt = settlement.execute(sid, &mut tokens, 0).unwrap();
        assert_eq!(receipt.buyer_id, buyer);
        assert_eq!(receipt.seller_id, seller);
        assert!(!receipt.seal_sha3.is_empty());

        assert_eq!(tokens.available_balance(seller, &TokenType::DIEM), 1000);
        assert_eq!(tokens.available_balance(buyer, &TokenType::DIEM), 0);
    }

    #[test]
    fn double_execute_is_rejected() {
        let mut tokens = TokenMechanics::new();
        let buyer = Uuid::new_v4();
        let seller = Uuid::new_v4();
        tokens.credit(buyer, &TokenAmount::diem(500)).unwrap();
        let eid = tokens.lock_escrow(buyer, &TokenAmount::diem(500)).unwrap();
        let mut s = Settlement::new();
        let sid = s.prepare(
            Uuid::new_v4(),
            SourceKind::BlindRfp,
            buyer,
            seller,
            make_asset(),
            TokenAmount::diem(500),
            eid,
        );
        s.execute(sid, &mut tokens, 0).unwrap();
        assert!(matches!(
            s.execute(sid, &mut tokens, 0),
            Err(SdbpError::SettlementAlreadyExecuted(_))
        ));
    }

    #[test]
    fn abort_returns_funds_to_buyer() {
        let mut tokens = TokenMechanics::new();
        let buyer = Uuid::new_v4();
        let seller = Uuid::new_v4();
        tokens.credit(buyer, &TokenAmount::diem(200)).unwrap();
        let eid = tokens.lock_escrow(buyer, &TokenAmount::diem(200)).unwrap();
        let mut s = Settlement::new();
        let sid = s.prepare(
            Uuid::new_v4(),
            SourceKind::BlindAuction,
            buyer,
            seller,
            make_asset(),
            TokenAmount::diem(200),
            eid,
        );
        s.abort(sid, &mut tokens).unwrap();
        assert_eq!(tokens.available_balance(buyer, &TokenType::DIEM), 200);
    }
}
