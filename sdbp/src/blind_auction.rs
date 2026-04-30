// AUTARCH Sovereign — SDBP Zero-Knowledge Blind Auction (ZKBA)
//
// Lifecycle:
//   open()       → AuctionId           (seller opens auction with a data asset + reserve)
//   commit_bid() → BidId               (bidder submits hash(amount || nonce))
//   advance_to_reveal()                (seller/protocol advances to reveal phase)
//   reveal_bid() → ()                  (bidder reveals amount + nonce; commitment verified)
//   close()      → PendingSettlement   (winner determined; losing escrows released)
//
// Zero-Trace: bid amounts are only visible after reveal.  Participant IDs never
// surface in error messages that could be observed by other participants.

use std::collections::HashMap;

use chrono::Utc;
use uuid::Uuid;

use crate::{
    commitment::{verify_bid_commitment, CommitmentRegistry},
    error::SdbpError,
    settlement::Settlement,
    token::TokenMechanics,
    types::{
        AuctionId, Bid, BidId, BidPhase, DataAsset, ParticipantId, SettlementId, SourceKind,
        TokenAmount,
    },
};

// ── Auction state ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuctionPhase {
    Open,
    Reveal,
    Closed,
}

#[derive(Debug)]
pub struct Auction {
    pub id: AuctionId,
    pub seller_id: ParticipantId,
    pub asset: DataAsset,
    pub reserve: TokenAmount,
    pub phase: AuctionPhase,
    pub opened_at: chrono::DateTime<Utc>,
    pub closed_at: Option<chrono::DateTime<Utc>>,
}

// ── Blind auction engine ──────────────────────────────────────────────────────

/// Manages all active blind auctions.
///
/// Intended to be held inside `SdbpProtocol`; not independently async.
#[derive(Debug, Default)]
pub struct BlindAuction {
    auctions: HashMap<AuctionId, Auction>,
    /// All bids across all auctions, keyed by BidId.
    bids: HashMap<BidId, Bid>,
    /// AuctionId → list of BidIds.
    auction_bids: HashMap<AuctionId, Vec<BidId>>,
    /// Commitment registry prevents duplicate bid commitments within any auction.
    commitments: CommitmentRegistry,
    /// BidId → EscrowId (locked when bid is committed).
    bid_escrows: HashMap<BidId, Uuid>,
}

impl BlindAuction {
    pub fn new() -> Self {
        Self::default()
    }

    // ── Open ───────────────────────────────────────────────────────────────

    /// Open a new blind auction for `asset` with a `reserve` price.
    ///
    /// Enforces Zero-Trace and sovereignty constraints on the asset.
    pub fn open(
        &mut self,
        seller_id: ParticipantId,
        asset: DataAsset,
        reserve: TokenAmount,
    ) -> Result<AuctionId, SdbpError> {
        // Policy: assets must be zero-trace.
        if !asset.zero_trace {
            return Err(SdbpError::AssetNotZeroTrace(asset.id));
        }

        // Policy: reserve token must match the asset's expected token type.
        // (No restriction here beyond being a valid token — enforced downstream.)

        let id = Uuid::new_v4();
        self.auctions.insert(
            id,
            Auction {
                id,
                seller_id,
                asset,
                reserve,
                phase: AuctionPhase::Open,
                opened_at: Utc::now(),
                closed_at: None,
            },
        );
        self.auction_bids.insert(id, Vec::new());
        tracing::debug!(auction_id = %id, "blind auction opened");
        Ok(id)
    }

    // ── Commit bid ─────────────────────────────────────────────────────────

    /// Submit a commitment to an open auction.
    ///
    /// The bidder locks `escrow_amount` in `tokens`; the escrow is released if
    /// the bidder loses or is refunded if they win (net-of-final-price).
    pub fn commit_bid(
        &mut self,
        auction_id: AuctionId,
        bidder_id: ParticipantId,
        commitment: String,
        escrow_amount: TokenAmount,
        tokens: &mut TokenMechanics,
    ) -> Result<BidId, SdbpError> {
        let auction = self
            .auctions
            .get(&auction_id)
            .ok_or(SdbpError::AuctionNotFound(auction_id))?;

        if auction.phase != AuctionPhase::Open {
            return Err(SdbpError::AuctionNotOpen(auction_id));
        }

        // Verify token type matches reserve token type.
        if escrow_amount.token != auction.reserve.token {
            return Err(SdbpError::TokenTypeMismatch {
                expected: auction.reserve.token.to_string(),
                provided: escrow_amount.token.to_string(),
            });
        }

        let bid = Bid::new(auction_id, bidder_id, commitment.clone());
        let bid_id = bid.id;

        // Register commitment (prevents replay attacks).
        self.commitments
            .register(&commitment, &bid_id.to_string())
            .map_err(|_| SdbpError::InvalidCommitmentFormat)?;

        // Lock escrow.
        let escrow_id = tokens.lock_escrow(bidder_id, &escrow_amount)?;
        self.bid_escrows.insert(bid_id, escrow_id);

        self.bids.insert(bid_id, bid);
        self.auction_bids
            .entry(auction_id)
            .or_default()
            .push(bid_id);

        tracing::debug!(bid_id = %bid_id, auction_id = %auction_id, "bid committed");
        Ok(bid_id)
    }

    // ── Advance to reveal ──────────────────────────────────────────────────

    /// Transition an auction from Open → Reveal phase.
    ///
    /// After this call no new bids can be committed.
    pub fn advance_to_reveal(&mut self, auction_id: AuctionId) -> Result<(), SdbpError> {
        let auction = self
            .auctions
            .get_mut(&auction_id)
            .ok_or(SdbpError::AuctionNotFound(auction_id))?;

        if auction.phase != AuctionPhase::Open {
            return Err(SdbpError::AuctionNotOpen(auction_id));
        }

        auction.phase = AuctionPhase::Reveal;
        tracing::debug!(auction_id = %auction_id, "auction advanced to reveal phase");
        Ok(())
    }

    // ── Reveal bid ─────────────────────────────────────────────────────────

    /// Reveal a bid by providing the actual amount and nonce.
    ///
    /// Verifies commitment == SHA3-256(amount_le_bytes || nonce_utf8_bytes).
    pub fn reveal_bid(
        &mut self,
        bid_id: BidId,
        amount: TokenAmount,
        nonce: String,
    ) -> Result<(), SdbpError> {
        let bid = self.bids.get(&bid_id).ok_or(SdbpError::BidNotFound(bid_id))?;

        if bid.phase != BidPhase::Committed {
            return Err(SdbpError::BidAlreadyRevealed(bid_id));
        }

        let auction_id = bid.auction_id;
        let auction = self
            .auctions
            .get(&auction_id)
            .ok_or(SdbpError::AuctionNotFound(auction_id))?;

        if auction.phase != AuctionPhase::Reveal {
            return Err(SdbpError::AuctionNotInRevealPhase(auction_id));
        }

        // Verify commitment.
        if !verify_bid_commitment(&bid.commitment, amount.amount, &nonce) {
            return Err(SdbpError::CommitmentMismatch(bid_id));
        }

        // Update bid record.
        let bid_mut = self.bids.get_mut(&bid_id).ok_or(SdbpError::BidNotFound(bid_id))?;
        bid_mut.revealed_amount = Some(amount);
        bid_mut.revealed_nonce = Some(nonce);
        bid_mut.phase = BidPhase::Revealed;

        tracing::debug!(bid_id = %bid_id, "bid revealed successfully");
        Ok(())
    }

    // ── Close ──────────────────────────────────────────────────────────────

    /// Close the auction.
    ///
    /// Determines the winner (highest revealed bid ≥ reserve), prepares a
    /// settlement, releases losing escrows.  Returns the `SettlementId`.
    pub fn close(
        &mut self,
        auction_id: AuctionId,
        tokens: &mut TokenMechanics,
        settlement: &mut Settlement,
    ) -> Result<SettlementId, SdbpError> {
        {
            let auction = self
                .auctions
                .get(&auction_id)
                .ok_or(SdbpError::AuctionNotFound(auction_id))?;

            if auction.phase == AuctionPhase::Closed {
                return Err(SdbpError::AuctionAlreadyClosed(auction_id));
            }
        }

        // Collect all revealed bids.
        let bid_ids: Vec<BidId> = self
            .auction_bids
            .get(&auction_id)
            .cloned()
            .unwrap_or_default();

        if bid_ids.is_empty() {
            return Err(SdbpError::AuctionNoBids(auction_id));
        }

        let revealed: Vec<(BidId, u64)> = bid_ids
            .iter()
            .filter_map(|&bid_id| {
                let bid = self.bids.get(&bid_id)?;
                if bid.phase == BidPhase::Revealed {
                    bid.revealed_amount.as_ref().map(|a| (bid_id, a.amount))
                } else {
                    None
                }
            })
            .collect();

        // Find winner: highest bid ≥ reserve.
        let auction = self.auctions.get(&auction_id).ok_or(SdbpError::AuctionNotFound(auction_id))?;
        let reserve_amount = auction.reserve.amount;
        let reserve_token = auction.reserve.token.clone();

        let winner = revealed
            .iter()
            .filter(|(_, amt)| *amt >= reserve_amount)
            .max_by_key(|(_, amt)| *amt);

        let (winning_bid_id, winning_amount) = winner
            .copied()
            .ok_or(SdbpError::ReservePriceNotMet(auction_id))?;

        // Release losing escrows.
        for &bid_id in &bid_ids {
            if bid_id == winning_bid_id {
                continue;
            }
            if let Some(&escrow_id) = self.bid_escrows.get(&bid_id) {
                let _ = tokens.release_escrow(escrow_id);
            }
            if let Some(bid) = self.bids.get_mut(&bid_id) {
                if bid.phase == BidPhase::Revealed {
                    bid.phase = BidPhase::Lost;
                }
            }
        }

        // Mark winning bid.
        let winning_escrow_id = *self
            .bid_escrows
            .get(&winning_bid_id)
            .ok_or(SdbpError::BidNotFound(winning_bid_id))?;
        let winning_bid = self.bids.get_mut(&winning_bid_id).ok_or(SdbpError::BidNotFound(winning_bid_id))?;
        winning_bid.phase = BidPhase::Won;
        let winner_id = winning_bid.bidder_id;

        // Close auction.
        let auction_mut = self.auctions.get_mut(&auction_id).ok_or(SdbpError::AuctionNotFound(auction_id))?;
        auction_mut.phase = AuctionPhase::Closed;
        auction_mut.closed_at = Some(Utc::now());
        let seller_id = auction_mut.seller_id;
        let asset = auction_mut.asset.clone();

        let settlement_id = settlement.prepare(
            auction_id,
            SourceKind::BlindAuction,
            winner_id,
            seller_id,
            asset,
            TokenAmount { token: reserve_token, amount: winning_amount },
            winning_escrow_id,
        );

        tracing::info!(
            auction_id = %auction_id,
            settlement_id = %settlement_id,
            "blind auction closed; settlement prepared"
        );

        Ok(settlement_id)
    }

    // ── Queries ────────────────────────────────────────────────────────────

    pub fn get_auction(&self, id: AuctionId) -> Option<&Auction> {
        self.auctions.get(&id)
    }

    pub fn get_bid(&self, id: BidId) -> Option<&Bid> {
        self.bids.get(&id)
    }

    /// Number of committed bids on an auction (does not reveal individual bids).
    pub fn bid_count(&self, auction_id: AuctionId) -> usize {
        self.auction_bids.get(&auction_id).map_or(0, |v| v.len())
    }

    // ── Snapshot / restore ─────────────────────────────────────────────────

    /// Snapshot all auctions with their bids and escrow IDs.
    /// Used by `SdbpProtocol::into_cli_session()` — non-destructive read.
    pub fn snapshot(&self) -> Vec<(&Auction, Vec<(&Bid, Uuid)>)> {
        self.auctions.values().map(|auction| {
            let bids = self.auction_bids
                .get(&auction.id)
                .map(|ids| {
                    ids.iter().filter_map(|id| {
                        let bid = self.bids.get(id)?;
                        let &escrow_id = self.bid_escrows.get(id)?;
                        Some((bid, escrow_id))
                    }).collect::<Vec<_>>()
                })
                .unwrap_or_default();
            (auction, bids)
        }).collect()
    }

    /// Restore an auction and its bids directly, bypassing phase guards.
    ///
    /// This is the only sanctioned "backdoor" — it is called exclusively from
    /// `SdbpProtocol::restore_from_session()` to reconstruct mid-flight state.
    pub fn restore_auction(&mut self, auction: Auction, bids: Vec<(Bid, Uuid)>) {
        let auction_id = auction.id;
        let bid_ids: Vec<BidId> = bids.iter().map(|(b, _)| b.id).collect();
        for (bid, escrow_id) in bids {
            // Re-register commitments for still-committed bids to block replay.
            if bid.phase == BidPhase::Committed {
                let _ = self.commitments.register(&bid.commitment, &bid.id.to_string());
            }
            self.bid_escrows.insert(bid.id, escrow_id);
            self.bids.insert(bid.id, bid);
        }
        self.auction_bids.insert(auction_id, bid_ids);
        self.auctions.insert(auction_id, auction);
    }
}

// ── Unit tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        commitment::compute_bid_commitment,
        settlement::Settlement,
        token::TokenMechanics,
        types::{DataAsset, DataCategory, TokenAmount, TokenType},
    };

    fn make_asset() -> DataAsset {
        DataAsset::new(
            DataCategory::Behavioral,
            2,
            1024,
            "a".repeat(64),
            "test".into(),
        )
    }

    fn setup() -> (BlindAuction, TokenMechanics, Settlement, ParticipantId) {
        let ba = BlindAuction::new();
        let tm = TokenMechanics::new();
        let s = Settlement::new();
        let seller = Uuid::new_v4();
        (ba, tm, s, seller)
    }

    #[test]
    fn full_auction_lifecycle_single_bidder() {
        let (mut ba, mut tm, mut s, seller) = setup();
        let bidder = Uuid::new_v4();

        // Fund bidder.
        tm.credit(bidder, &TokenAmount::diem(5000)).unwrap();
        tm.credit(seller, &TokenAmount::diem(0)).unwrap();

        // Open auction.
        let auction_id = ba
            .open(seller, make_asset(), TokenAmount::diem(1000))
            .unwrap();

        // Bidder commits.
        let amount = 2000u64;
        let nonce = "sovereign-nonce-xyz";
        let commitment = compute_bid_commitment(amount, nonce).unwrap();
        let bid_id = ba
            .commit_bid(auction_id, bidder, commitment, TokenAmount::diem(2000), &mut tm)
            .unwrap();

        assert_eq!(ba.bid_count(auction_id), 1);

        // Advance to reveal.
        ba.advance_to_reveal(auction_id).unwrap();

        // Reveal.
        ba.reveal_bid(bid_id, TokenAmount::diem(amount), nonce.to_string())
            .unwrap();

        // Close.
        let sid = ba.close(auction_id, &mut tm, &mut s).unwrap();

        // Execute settlement.
        let receipt = s.execute(sid, &mut tm, 0).unwrap();
        assert_eq!(receipt.buyer_id, bidder);
        assert_eq!(receipt.seller_id, seller);
        assert_eq!(tm.available_balance(seller, &TokenType::DIEM), 2000);
    }

    #[test]
    fn non_zero_trace_asset_rejected() {
        let mut ba = BlindAuction::new();
        let mut asset = make_asset();
        asset.zero_trace = false;
        assert!(matches!(
            ba.open(Uuid::new_v4(), asset, TokenAmount::diem(100)),
            Err(SdbpError::AssetNotZeroTrace(_))
        ));
    }

    #[test]
    fn commitment_mismatch_on_reveal() {
        let (mut ba, mut tm, _s, seller) = setup();
        let bidder = Uuid::new_v4();
        tm.credit(bidder, &TokenAmount::diem(1000)).unwrap();

        let auction_id = ba.open(seller, make_asset(), TokenAmount::diem(100)).unwrap();
        let commitment = compute_bid_commitment(500, "real-nonce").unwrap();
        let bid_id = ba
            .commit_bid(auction_id, bidder, commitment, TokenAmount::diem(500), &mut tm)
            .unwrap();

        ba.advance_to_reveal(auction_id).unwrap();

        assert!(matches!(
            ba.reveal_bid(bid_id, TokenAmount::diem(500), "wrong-nonce".to_string()),
            Err(SdbpError::CommitmentMismatch(_))
        ));
    }

    #[test]
    fn reserve_not_met_returns_error() {
        let (mut ba, mut tm, mut s, seller) = setup();
        let bidder = Uuid::new_v4();
        tm.credit(bidder, &TokenAmount::diem(50)).unwrap();

        let auction_id = ba.open(seller, make_asset(), TokenAmount::diem(1000)).unwrap();
        let commitment = compute_bid_commitment(50, "nonce").unwrap();
        let bid_id = ba
            .commit_bid(auction_id, bidder, commitment, TokenAmount::diem(50), &mut tm)
            .unwrap();
        ba.advance_to_reveal(auction_id).unwrap();
        ba.reveal_bid(bid_id, TokenAmount::diem(50), "nonce".to_string()).unwrap();

        assert!(matches!(
            ba.close(auction_id, &mut tm, &mut s),
            Err(SdbpError::ReservePriceNotMet(_))
        ));
    }

    #[test]
    fn multiple_bidders_highest_wins() {
        let (mut ba, mut tm, mut s, seller) = setup();
        let bidder_a = Uuid::new_v4();
        let bidder_b = Uuid::new_v4();
        tm.credit(bidder_a, &TokenAmount::diem(3000)).unwrap();
        tm.credit(bidder_b, &TokenAmount::diem(5000)).unwrap();

        let auction_id = ba.open(seller, make_asset(), TokenAmount::diem(1000)).unwrap();

        let c_a = compute_bid_commitment(2000, "nonce-a").unwrap();
        let bid_a = ba
            .commit_bid(auction_id, bidder_a, c_a, TokenAmount::diem(2000), &mut tm)
            .unwrap();
        let c_b = compute_bid_commitment(4000, "nonce-b").unwrap();
        let bid_b = ba
            .commit_bid(auction_id, bidder_b, c_b, TokenAmount::diem(4000), &mut tm)
            .unwrap();

        ba.advance_to_reveal(auction_id).unwrap();
        ba.reveal_bid(bid_a, TokenAmount::diem(2000), "nonce-a".into()).unwrap();
        ba.reveal_bid(bid_b, TokenAmount::diem(4000), "nonce-b".into()).unwrap();

        let sid = ba.close(auction_id, &mut tm, &mut s).unwrap();
        let receipt = s.execute(sid, &mut tm, 0).unwrap();

        // Bidder B wins.
        assert_eq!(receipt.buyer_id, bidder_b);
        // Bidder A's escrow should have been refunded.
        assert_eq!(tm.available_balance(bidder_a, &TokenType::DIEM), 3000);
    }
}
