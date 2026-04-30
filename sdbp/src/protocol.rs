// AUTARCH Sovereign — SDBP Protocol Orchestrator
//
// `SdbpProtocol` is the single public facade that composes all SDBP subsystems:
//   - BlindAuction  (ZKBA)
//   - BlindRfp      (BRFP)
//   - TokenMechanics
//   - Settlement
//
// BSM-C v7.0.0 FM gates:
//   FM-1 — Sovereign Identity Bootstrap: participants must register a session.
//   FM-2 — Sovereign Kernel Boot: kernel must be ready before protocol entry points.
//
// Zero-Trace: the protocol struct holds everything in RAM.  No persistence layer.
// Article VI: Sovereign Data Rights enforced via asset validation on all entry points.

use std::collections::HashSet;
use std::path::Path;

use uuid::Uuid;

use crate::{
    blind_auction::{Auction, AuctionPhase, BlindAuction},
    brfp::BlindRfp,
    error::SdbpError,
    payload::{EscrowKey, PayloadEscrow},
    sap::{
        verify_dedicated_vendor_bid, DedicatedVendorAcceptance, DedicatedVendorBid,
        DedicatedVendorPolicy, SapPolicyError,
    },
    session::{
        AuctionSnapshot, BidSnapshot, CliSessionState, EscrowSnapshot, ParticipantSnapshot,
        ProposalRecord, ReceiptSnapshot, SettlementSnapshot,
    },
    settlement::{PendingSettlement, Settlement},
    token::{EscrowRecord, TokenMechanics},
    types::{
        AuctionId, BidId, DataAsset, DataOffer, DataRequirements, OfferId, ParticipantId,
        ProposalId, SettlementId, TokenAmount, TokenType, TransactionReceipt,
    },
};
use scos_kernel::KernelReady;

// ── Protocol ──────────────────────────────────────────────────────────────────

/// Sovereign Data Brokerage Protocol — top-level runtime.
///
/// Holds all subsystem state.  Intended to be constructed once per AUTARCH OS
/// session and dropped (wiping RAM) on session end.
pub struct SdbpProtocol {
    blind_auction: BlindAuction,
    blind_rfp: BlindRfp,
    tokens: TokenMechanics,
    settlement: Settlement,
    /// VVV micro-units charged per KB of data accessed (metered access fee).
    vvv_rate_per_kb: u64,
    /// FM-2 gate: set `true` by `with_kernel()` (dev) or `with_kernel_proof()` (production).
    kernel_ready: bool,
    /// FM-2 proof token — `Some` only when `with_kernel_proof()` was called.
    /// Holds the `KernelReady` token from a live `SovereignKernel::init()`.
    kernel_proof: Option<KernelReady>,
    /// FM-1 gate: session registry — participants must register before trading.
    active_sessions: HashSet<ParticipantId>,
    /// Session enforcement flag. `true` → require registered sessions on write ops.
    enforce_sessions: bool,
    /// AES-256-GCM atomic payload escrow — holds keys in RAM until settlement.
    ///
    /// Zero-Trace: this field is NOT serialized and NOT part of `CliSessionState`.
    /// Keys are lost on process exit (re-lock required after restore).
    payload_escrow: PayloadEscrow,
    /// Optional Merkle audit log for Article X.5 compliance.
    audit_log: Option<genesis_lib::MerkleLog>,
}

impl SdbpProtocol {
    /// Construct a new protocol instance.
    ///
    /// `vvv_rate_per_kb` — VVV micro-units charged per KB for metered access.
    /// Pass `0` to disable metered access fees.
    ///
    /// FM gates are OFF by default.  Call `.with_kernel()` to enable FM-2 (dev mode)
    /// or `.with_kernel_proof(ready)` to enable FM-2 with a live proof token.
    pub fn new(vvv_rate_per_kb: u64) -> Self {
        Self {
            blind_auction: BlindAuction::new(),
            blind_rfp: BlindRfp::new(),
            tokens: TokenMechanics::new(),
            settlement: Settlement::new(),
            vvv_rate_per_kb,
            kernel_ready: false,
            kernel_proof: None,
            active_sessions: HashSet::new(),
            enforce_sessions: false,
            payload_escrow: PayloadEscrow::new(),
            audit_log: None,
        }
    }

    /// Builder: activate FM-2 in dev/test mode (no `KernelReady` proof required).
    ///
    /// ⚠ Never use in production — use `with_kernel_proof()` instead.
    pub fn with_kernel(mut self) -> Self {
        self.kernel_ready = true;
        self
    }

    /// Builder: activate FM-2 with a live `KernelReady` proof token.
    ///
    /// The token is issued by `SovereignKernel::init()` after all 9 Article X
    /// axioms pass.  This is the only way to gate SDBP on a real kernel boot.
    pub fn with_kernel_proof(mut self, ready: KernelReady) -> Self {
        self.kernel_ready = true;
        self.kernel_proof = Some(ready);
        self
    }

    /// Builder: activate FM-1 session enforcement.
    pub fn with_session_enforcement(mut self) -> Self {
        self.enforce_sessions = true;
        self
    }

    /// Builder: attach a Merkle audit log for Article X.5 compliance.
    pub fn with_audit_log(mut self, log_path: &Path) -> anyhow::Result<Self> {
        self.audit_log = Some(genesis_lib::MerkleLog::open(log_path)?);
        Ok(self)
    }

    /// Return the `KernelReady` proof token if FM-2 was activated with one.
    pub fn kernel_proof(&self) -> Option<&KernelReady> {
        self.kernel_proof.as_ref()
    }

    // ── FM-1 Session registry ──────────────────────────────────────────────

    /// Register a participant as holding an active sovereign session.
    pub fn register_session(&mut self, participant: ParticipantId) {
        self.active_sessions.insert(participant);
    }

    /// Revoke a participant's sovereign session.
    pub fn revoke_session(&mut self, participant: ParticipantId) {
        self.active_sessions.remove(&participant);
    }

    // ── FM gate guards ─────────────────────────────────────────────────────

    fn require_kernel(&self) -> Result<(), SdbpError> {
        if self.kernel_ready {
            Ok(())
        } else {
            Err(SdbpError::KernelNotReady)
        }
    }

    // ── Atomic Payload Escrow ──────────────────────────────────────────────

    /// Register an `EscrowKey` for a data asset's encrypted payload.
    ///
    /// Call immediately after `payload::lock()` returns, before opening the
    /// auction.  The key lives in RAM only — it is released atomically by
    /// `execute_settlement()` after tokens are transferred and the receipt sealed.
    pub fn payload_lock(&mut self, asset_id: uuid::Uuid, key: EscrowKey) {
        self.payload_escrow.deposit(asset_id, key);
    }

    /// Check whether a payload key is pending for an asset.
    pub fn has_payload_key(&self, asset_id: uuid::Uuid) -> bool {
        self.payload_escrow.has_key(asset_id)
    }

    /// Number of pending (unreleased) payload keys — for audit display.
    pub fn payload_escrow_count(&self) -> usize {
        self.payload_escrow.pending_count()
    }

    fn require_session(&self, participant: ParticipantId) -> Result<(), SdbpError> {
        if !self.enforce_sessions || self.active_sessions.contains(&participant) {
            Ok(())
        } else {
            Err(SdbpError::SessionNotActive(participant.to_string()))
        }
    }

    // ── Token management ───────────────────────────────────────────────────

    /// Credit tokens to a participant (e.g. top-up from external bridge).
    pub fn credit_participant(
        &mut self,
        participant: ParticipantId,
        amount: &TokenAmount,
    ) -> Result<(), SdbpError> {
        self.tokens.credit(participant, amount)
    }

    /// Query available (non-escrowed) balance.
    pub fn available_balance(
        &self,
        participant: ParticipantId,
        token: &TokenType,
    ) -> u64 {
        self.tokens.available_balance(participant, token)
    }

    /// Evaluate a dedicated-vendor SAP blind bid under sovereign policy guards.
    pub fn sap_verify_dedicated_vendor_bid(
        &self,
        policy: &DedicatedVendorPolicy,
        bid: &DedicatedVendorBid,
        reveal_nonce: &str,
    ) -> Result<DedicatedVendorAcceptance, SapPolicyError> {
        self.require_kernel().map_err(|_| SapPolicyError::KernelNotReady)?;
        if self.enforce_sessions && !self.active_sessions.contains(&bid.vendor_id) {
            return Err(SapPolicyError::SessionNotActive(bid.vendor_id.to_string()));
        }
        verify_dedicated_vendor_bid(policy, bid, reveal_nonce)
    }

    // ── Blind Auction — ZKBA ───────────────────────────────────────────────

    /// Open a blind auction.
    pub fn auction_open(
        &mut self,
        seller_id: ParticipantId,
        asset: DataAsset,
        reserve: TokenAmount,
    ) -> Result<AuctionId, SdbpError> {
        self.require_kernel()?;
        self.require_session(seller_id)?;
        self.blind_auction.open(seller_id, asset, reserve)
    }

    /// Commit a bid.  Locks `escrow_amount` from `bidder_id`.
    ///
    /// `commitment` must be `SHA3-256(amount_le_bytes || nonce_utf8)` as a 64-char hex string.
    pub fn auction_commit_bid(
        &mut self,
        auction_id: AuctionId,
        bidder_id: ParticipantId,
        commitment: String,
        escrow_amount: TokenAmount,
    ) -> Result<BidId, SdbpError> {
        self.blind_auction
            .commit_bid(auction_id, bidder_id, commitment, escrow_amount, &mut self.tokens)
    }

    /// Advance the auction from Open to Reveal phase.
    pub fn auction_advance_to_reveal(&mut self, auction_id: AuctionId) -> Result<(), SdbpError> {
        self.blind_auction.advance_to_reveal(auction_id)
    }

    /// Reveal a previously committed bid.
    pub fn auction_reveal_bid(
        &mut self,
        bid_id: BidId,
        amount: TokenAmount,
        nonce: String,
    ) -> Result<(), SdbpError> {
        self.blind_auction.reveal_bid(bid_id, amount, nonce)
    }

    /// Close the auction, determine the winner, and prepare a settlement.
    pub fn auction_close(
        &mut self,
        auction_id: AuctionId,
    ) -> Result<SettlementId, SdbpError> {
        self.blind_auction
            .close(auction_id, &mut self.tokens, &mut self.settlement)
    }

    // ── BRFP ───────────────────────────────────────────────────────────────

    /// Submit a blind RFP.
    pub fn rfp_submit(
        &mut self,
        requestor_id: ParticipantId,
        requirements: DataRequirements,
    ) -> Result<ProposalId, SdbpError> {
        self.require_kernel()?;
        self.require_session(requestor_id)?;
        self.blind_rfp.submit_rfp(requestor_id, requirements)
    }

    /// Provider responds to an open RFP.
    pub fn rfp_respond(
        &mut self,
        proposal_id: ProposalId,
        provider_id: ParticipantId,
        offer: DataOffer,
    ) -> Result<OfferId, SdbpError> {
        self.blind_rfp.respond_rfp(proposal_id, provider_id, offer)
    }

    /// Return matching offer IDs for a proposal.
    pub fn rfp_match(&self, proposal_id: ProposalId) -> Result<Vec<OfferId>, SdbpError> {
        self.blind_rfp.match_rfp(proposal_id)
    }

    /// Requestor selects an offer; escrow locked and settlement prepared.
    pub fn rfp_select(
        &mut self,
        proposal_id: ProposalId,
        offer_id: OfferId,
    ) -> Result<SettlementId, SdbpError> {
        self.blind_rfp
            .select_offer(proposal_id, offer_id, &mut self.tokens, &mut self.settlement)
    }

    // ── Settlement ─────────────────────────────────────────────────────────

    /// Execute a prepared settlement (transfer funds, charge VVV fee, issue receipt).
    ///
    /// # Atomic Escrow Release
    /// If an `EscrowKey` was registered for `receipt.asset_id` via `payload_lock()`,
    /// it is released into `receipt.released_key` ONLY after:
    ///   1. Token escrow is consumed (buyer's funds transfer to seller).
    ///   2. VVV metered-access fee is charged.
    ///   3. The SHA-3-256 receipt seal is computed and verified.
    ///
    /// If any of steps 1–3 fail, the error is returned and the key remains in
    /// escrow — it is never released for a failed settlement.
    pub fn execute_settlement(
        &mut self,
        settlement_id: SettlementId,
    ) -> Result<TransactionReceipt, SdbpError> {
        // Steps 1–3: token transfer + VVV fee + receipt seal (can fail).
        let mut receipt = self
            .settlement
            .execute(settlement_id, &mut self.tokens, self.vvv_rate_per_kb)?;

        // Append to Merkle audit log (Article X.5) — non-fatal on log failure.
        if let Some(ref mut log) = self.audit_log {
            let _ = log.append(
                &receipt.id.to_string(),
                &receipt.seal_sha3,
                env!("CARGO_PKG_VERSION"),
            );
        }

        // Atomic key release — executes ONLY because the settlement succeeded.
        // The key is consumed from PayloadEscrow and placed into the receipt.
        // It is never serialized and is zeroed when the receipt is dropped.
        receipt.released_key = self.payload_escrow.release(receipt.asset_id);

        Ok(receipt)
    }

    /// Abort a pending settlement and release the buyer's escrow.
    pub fn abort_settlement(&mut self, settlement_id: SettlementId) -> Result<(), SdbpError> {
        self.settlement.abort(settlement_id, &mut self.tokens)
    }

    /// Retrieve a completed receipt.
    pub fn get_receipt(&self, settlement_id: SettlementId) -> Option<&TransactionReceipt> {
        self.settlement.get_receipt(settlement_id)
    }

    /// All completed receipts for this session.
    pub fn all_receipts(&self) -> Vec<&TransactionReceipt> {
        self.settlement.all_receipts()
    }

    // ── Audit ──────────────────────────────────────────────────────────────

    /// Return the current Merkle root of the audit log (if configured).
    pub fn audit_root(&self) -> Option<String> {
        self.audit_log.as_ref()?.root()
    }

    /// Number of entries in the audit log.
    pub fn audit_entry_count(&self) -> usize {
        self.audit_log.as_ref().map(|l| l.len()).unwrap_or(0)
    }

    // ── Convenience queries ────────────────────────────────────────────────

    pub fn auction_bid_count(&self, auction_id: AuctionId) -> usize {
        self.blind_auction.bid_count(auction_id)
    }

    pub fn rfp_offer_count(&self, proposal_id: ProposalId) -> usize {
        self.blind_rfp.offer_count(proposal_id)
    }

    // ── CliSessionState bridge ─────────────────────────────────────────────

    /// Snapshot the entire protocol state into a serializable `CliSessionState`.
    ///
    /// This is the `From<&SdbpProtocol>` equivalent — called before saving
    /// the session file so the next CLI invocation can restore state.
    pub fn into_cli_session(&self) -> CliSessionState {
        // ── Participants / token ledger ──
        let mut participant_map: std::collections::HashMap<Uuid, ParticipantSnapshot> =
            std::collections::HashMap::new();

        for entry in self.tokens.snapshot() {
            let p = participant_map.entry(entry.participant_id).or_insert(ParticipantSnapshot {
                id: entry.participant_id,
                diem_balance: 0,
                diem_escrowed: 0,
                vvv_balance: 0,
                vvv_escrowed: 0,
            });
            match entry.token {
                TokenType::DIEM => { p.diem_balance = entry.balance; p.diem_escrowed = entry.escrowed; }
                TokenType::VVV  => { p.vvv_balance  = entry.balance; p.vvv_escrowed  = entry.escrowed; }
            }
        }
        let participants: Vec<ParticipantSnapshot> = participant_map.into_values().collect();

        // ── Escrows ──
        let escrows = self.tokens.escrow_snapshot().into_iter().map(|e| EscrowSnapshot {
            escrow_id:      e.escrow_id,
            participant_id: e.participant_id,
            token:          e.amount.token.clone(),
            amount:         e.amount.amount,
            released:       e.released,
        }).collect();

        // ── Auctions ──
        let auctions = self.blind_auction.snapshot().into_iter().map(|(a, bids)| {
            let phase_str = match a.phase {
                AuctionPhase::Open   => "Open",
                AuctionPhase::Reveal => "Reveal",
                AuctionPhase::Closed => "Closed",
            };
            AuctionSnapshot {
                id:         a.id,
                seller_id:  a.seller_id,
                asset:      a.asset.clone(),
                reserve:    a.reserve.clone(),
                phase:      phase_str.to_string(),
                opened_at:  a.opened_at,
                closed_at:  a.closed_at,
                bids: bids.into_iter().map(|(b, eid)| BidSnapshot {
                    bid: b.clone(),
                    escrow_id: eid,
                }).collect(),
            }
        }).collect();

        // ── Proposals ──
        let proposals = self.blind_rfp.snapshot().into_iter().map(|(p, offers)| {
            ProposalRecord {
                proposal: p.clone(),
                offers: offers.into_iter().cloned().collect(),
            }
        }).collect();

        // ── Settlements ──
        let settlements = self.settlement.pending_snapshot().into_iter().map(|s| {
            SettlementSnapshot {
                id:          s.id,
                source_id:   s.source_id,
                source_kind: s.source_kind.clone(),
                buyer_id:    s.buyer_id,
                seller_id:   s.seller_id,
                asset:       s.asset.clone(),
                amount:      s.amount.clone(),
                escrow_id:   s.escrow_id,
                executed:    s.executed,
            }
        }).collect();

        // ── Receipts ──
        let receipts = self.settlement.receipt_snapshot().into_iter().map(|(sid, r)| {
            ReceiptSnapshot { settlement_id: sid, receipt: r.clone() }
        }).collect();

        CliSessionState {
            vvv_rate_per_kb: self.vvv_rate_per_kb,
            active_sessions: self.active_sessions.iter().copied().collect(),
            participants,
            escrows,
            auctions,
            proposals,
            settlements,
            receipts,
        }
    }

    /// Reconstruct a `SdbpProtocol` from a `CliSessionState`.
    ///
    /// This is the `TryFrom<CliSessionState>` equivalent.  It bypasses all
    /// normal state-machine guards via `restore_*()` methods — this is the
    /// "Reconstruction Tax" described in the DTO design.
    ///
    /// `audit_log_path` — optionally re-attach the Merkle audit log.
    pub fn restore_from_session(
        state: CliSessionState,
        audit_log_path: Option<&Path>,
    ) -> Result<Self, SdbpError> {
        let mut proto = SdbpProtocol::new(state.vvv_rate_per_kb).with_kernel();
        // PayloadEscrow is intentionally NOT restored — keys are RAM-only.
        // If there are pending settlements with locked payloads, the seller
        // must re-call payload_lock() after restore.

        // ── FM-1 sessions ──
        for id in state.active_sessions {
            proto.register_session(id);
        }

        // ── Token balances ──
        for p in &state.participants {
            if p.diem_balance > 0 || p.diem_escrowed > 0 {
                proto.tokens.restore_ledger_entry(p.id, TokenType::DIEM, p.diem_balance, p.diem_escrowed);
            }
            if p.vvv_balance > 0 || p.vvv_escrowed > 0 {
                proto.tokens.restore_ledger_entry(p.id, TokenType::VVV, p.vvv_balance, p.vvv_escrowed);
            }
        }

        // ── Escrows ──
        for e in state.escrows {
            proto.tokens.restore_escrow(EscrowRecord {
                escrow_id:      e.escrow_id,
                participant_id: e.participant_id,
                amount:         TokenAmount { token: e.token, amount: e.amount },
                released:       e.released,
            });
        }

        // ── Auctions ──
        for a in state.auctions {
            let phase = match a.phase.as_str() {
                "Open"   => AuctionPhase::Open,
                "Reveal" => AuctionPhase::Reveal,
                "Closed" => AuctionPhase::Closed,
                other => return Err(SdbpError::ProtocolState(
                    format!("unknown auction phase in session file: {other}")
                )),
            };
            let auction = Auction {
                id:        a.id,
                seller_id: a.seller_id,
                asset:     a.asset,
                reserve:   a.reserve,
                phase,
                opened_at: a.opened_at,
                closed_at: a.closed_at,
            };
            let bids: Vec<(crate::types::Bid, Uuid)> =
                a.bids.into_iter().map(|b| (b.bid, b.escrow_id)).collect();
            proto.blind_auction.restore_auction(auction, bids);
        }

        // ── Proposals ──
        for p in state.proposals {
            proto.blind_rfp.restore_proposal(p.proposal, p.offers);
        }

        // ── Settlements ──
        for s in state.settlements {
            proto.settlement.restore_pending(PendingSettlement {
                id:          s.id,
                source_id:   s.source_id,
                source_kind: s.source_kind,
                buyer_id:    s.buyer_id,
                seller_id:   s.seller_id,
                asset:       s.asset,
                amount:      s.amount,
                escrow_id:   s.escrow_id,
                executed:    s.executed,
            });
        }

        // ── Receipts ──
        for r in state.receipts {
            proto.settlement.restore_receipt(r.settlement_id, r.receipt);
        }

        // ── Audit log ──
        if let Some(path) = audit_log_path {
            proto = proto.with_audit_log(path)
                .map_err(|e| SdbpError::ProtocolState(format!("audit log re-attach failed: {e}")))?;
        }

        Ok(proto)
    }
}

// ── Unit tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        commitment::{compute_bid_commitment, sha3_hex},
        sap::{AnonymousQualityProof, DedicatedVendorBid, DedicatedVendorPolicy, SapPolicyError, WalletAttestation},
        types::{DataAsset, DataCategory, DataOffer, DataRequirements, TokenAmount, TokenType},
    };

    fn make_asset(cat: DataCategory) -> DataAsset {
        DataAsset::new(cat, 2, 2048, "d".repeat(64), "protocol test asset".into())
    }

    #[test]
    fn end_to_end_auction_via_protocol() {
        let mut proto = SdbpProtocol::new(0).with_kernel();

        let seller = Uuid::new_v4();
        let bidder = Uuid::new_v4();

        proto.credit_participant(bidder, &TokenAmount::diem(10_000)).unwrap();

        let auction_id = proto
            .auction_open(seller, make_asset(DataCategory::Behavioral), TokenAmount::diem(500))
            .unwrap();

        let commitment = compute_bid_commitment(2000, "nonce-proto").unwrap();
        let bid_id = proto
            .auction_commit_bid(auction_id, bidder, commitment, TokenAmount::diem(2000))
            .unwrap();

        proto.auction_advance_to_reveal(auction_id).unwrap();
        proto
            .auction_reveal_bid(bid_id, TokenAmount::diem(2000), "nonce-proto".into())
            .unwrap();

        let sid = proto.auction_close(auction_id).unwrap();
        let receipt = proto.execute_settlement(sid).unwrap();

        assert_eq!(receipt.buyer_id, bidder);
        assert_eq!(receipt.seller_id, seller);
        assert_eq!(proto.available_balance(seller, &TokenType::DIEM), 2000);
    }

    #[test]
    fn end_to_end_rfp_via_protocol() {
        let mut proto = SdbpProtocol::new(0).with_kernel();
        let requestor = Uuid::new_v4();
        let provider = Uuid::new_v4();

        proto.credit_participant(requestor, &TokenAmount::diem(5000)).unwrap();

        let reqs = DataRequirements {
            categories: vec![DataCategory::Financial],
            min_sovereignty_class: 1,
            max_budget: TokenAmount::diem(3000),
            min_size_bytes: 0,
            max_size_bytes: 0,
            specification: "financial data needed".to_string(),
        };
        let proposal_id = proto.rfp_submit(requestor, reqs).unwrap();

        let asset = make_asset(DataCategory::Financial);
        let offer = DataOffer::new(
            proposal_id,
            provider,
            asset,
            TokenAmount::diem(1000),
            String::new(),
        );
        let offer_id = proto.rfp_respond(proposal_id, provider, offer).unwrap();

        let matches = proto.rfp_match(proposal_id).unwrap();
        assert!(matches.contains(&offer_id));

        let sid = proto.rfp_select(proposal_id, offer_id).unwrap();
        let receipt = proto.execute_settlement(sid).unwrap();

        assert_eq!(receipt.buyer_id, requestor);
        assert_eq!(receipt.seller_id, provider);
        assert_eq!(proto.available_balance(provider, &TokenType::DIEM), 1000);
    }

    #[test]
    fn abort_releases_escrow() {
        let mut proto = SdbpProtocol::new(0).with_kernel();
        let requestor = Uuid::new_v4();
        proto.credit_participant(requestor, &TokenAmount::diem(500)).unwrap();

        let reqs = DataRequirements {
            categories: vec![DataCategory::Behavioral],
            min_sovereignty_class: 1,
            max_budget: TokenAmount::diem(500),
            min_size_bytes: 0,
            max_size_bytes: 0,
            specification: "abort test".to_string(),
        };
        let proposal_id = proto.rfp_submit(requestor, reqs).unwrap();
        let asset = make_asset(DataCategory::Behavioral);
        let offer = DataOffer::new(
            proposal_id,
            Uuid::new_v4(),
            asset,
            TokenAmount::diem(300),
            String::new(),
        );
        let offer_id = proto.rfp_respond(proposal_id, Uuid::new_v4(), offer).unwrap();
        let sid = proto.rfp_select(proposal_id, offer_id).unwrap();

        proto.abort_settlement(sid).unwrap();
        assert_eq!(proto.available_balance(requestor, &TokenType::DIEM), 500);
    }

    #[test]
    fn session_snapshot_round_trip() {
        // Build a protocol with mid-flight auction state.
        let mut proto = SdbpProtocol::new(0).with_kernel();
        let seller  = Uuid::new_v4();
        let bidder  = Uuid::new_v4();
        proto.credit_participant(bidder, &TokenAmount::diem(5_000)).unwrap();

        let auction_id = proto
            .auction_open(seller, make_asset(DataCategory::Behavioral), TokenAmount::diem(100))
            .unwrap();
        let c = compute_bid_commitment(2000, "restore-nonce").unwrap();
        proto.auction_commit_bid(auction_id, bidder, c, TokenAmount::diem(2000)).unwrap();

        // Snapshot → restore → verify IDs survived.
        let snap = proto.into_cli_session();
        assert_eq!(snap.auctions.len(), 1);
        assert_eq!(snap.auctions[0].bids.len(), 1);
        assert_eq!(snap.auctions[0].phase, "Open");

        let proto2 = SdbpProtocol::restore_from_session(snap, None).unwrap();
        assert_eq!(proto2.auction_bid_count(auction_id), 1);
        // Bidder's balance was partially escrowed — available should be 3000.
        assert_eq!(proto2.available_balance(bidder, &TokenType::DIEM), 3000);
    }

    #[test]
    fn kernel_not_ready_blocks_auction_open() {
        let mut proto = SdbpProtocol::new(0); // no with_kernel()
        let seller = Uuid::new_v4();
        let result = proto.auction_open(
            seller,
            make_asset(DataCategory::Behavioral),
            TokenAmount::diem(100),
        );
        assert!(matches!(result, Err(SdbpError::KernelNotReady)));
    }

    #[test]
    fn sap_policy_verification_requires_kernel_and_session() {
        let vendor = Uuid::new_v4();
        let policy = DedicatedVendorPolicy {
            target_intent: crate::IntentType::ToolAdoption,
            max_bid_amount_cents: 3_000,
            dedicated_vendor_only: true,
            required_vendor: Some(vendor),
            min_quality_score_bps: 8_000,
            minimum_vendor_deposit: TokenAmount::diem(750),
            require_anonymous_quality_proof: true,
            require_human_wallet_link: true,
        };
        let bid = DedicatedVendorBid {
            vendor_id: vendor,
            intent_type: crate::IntentType::ToolAdoption,
            bid_amount_cents: 2_000,
            bid_commitment: compute_bid_commitment(2_000, "sap-proto-nonce").unwrap(),
            dedicated_vendor: true,
            wallet: WalletAttestation {
                wallet_commitment: sha3_hex(b"wallet://sap-protocol"),
                deposit: TokenAmount::diem(1_000),
                human_link_guaranteed: true,
            },
            quality: AnonymousQualityProof {
                verifier_commitment: sha3_hex(b"quality://sap-protocol"),
                quality_score_bps: 8_900,
                sample_size: 12,
                verified_anonymously: true,
            },
        };

        let proto = SdbpProtocol::new(0);
        assert!(matches!(
            proto.sap_verify_dedicated_vendor_bid(&policy, &bid, "sap-proto-nonce"),
            Err(SapPolicyError::KernelNotReady)
        ));

        let proto = SdbpProtocol::new(0).with_kernel().with_session_enforcement();
        assert!(matches!(
            proto.sap_verify_dedicated_vendor_bid(&policy, &bid, "sap-proto-nonce"),
            Err(SapPolicyError::SessionNotActive(_))
        ));

        let mut proto = SdbpProtocol::new(0).with_kernel().with_session_enforcement();
        proto.register_session(vendor);
        let accepted = proto
            .sap_verify_dedicated_vendor_bid(&policy, &bid, "sap-proto-nonce")
            .expect("sap policy verification should succeed");

        assert_eq!(accepted.settlement.user_cents, 1_800);
        assert_eq!(accepted.settlement.platform_cents, 200);
    }
}

