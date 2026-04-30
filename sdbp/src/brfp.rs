// AUTARCH Sovereign — SDBP Blind Request for Proposal (BRFP)
//
// Lifecycle:
//   submit_rfp(requirements)       → ProposalId   (requestor submits blind RFP)
//   respond_rfp(proposal_id, offer)→ OfferId       (provider submits blind offer)
//   match_rfp(proposal_id)         → Vec<OfferId>  (protocol returns matching offers)
//   select_offer(proposal_id, oid) → SettlementId  (requestor selects; settlement prepared)
//
// Zero-Trace: provider/requestor identities are never cross-exposed.

use std::collections::HashMap;

use uuid::Uuid;

use crate::{
    error::SdbpError,
    settlement::Settlement,
    token::TokenMechanics,
    types::{
        DataCategory, DataOffer, DataRequirements, OfferId, ParticipantId, Proposal, ProposalId,
        ProposalPhase, SettlementId, SourceKind, TokenType,
    },
};

// ── BRFP engine ───────────────────────────────────────────────────────────────

/// Manages all active Blind RFPs.
#[derive(Debug, Default)]
pub struct BlindRfp {
    proposals: HashMap<ProposalId, Proposal>,
    /// ProposalId → Vec<OfferId>
    proposal_offers: HashMap<ProposalId, Vec<OfferId>>,
    /// OfferId → DataOffer
    offers: HashMap<OfferId, DataOffer>,
}

impl BlindRfp {
    pub fn new() -> Self {
        Self::default()
    }

    // ── Submit RFP ─────────────────────────────────────────────────────────

    /// Anonymous requestor submits data requirements.  Returns a `ProposalId`.
    pub fn submit_rfp(
        &mut self,
        requestor_id: ParticipantId,
        requirements: DataRequirements,
    ) -> Result<ProposalId, SdbpError> {
        validate_requirements(&requirements)?;
        let proposal = Proposal::new(requestor_id, requirements);
        let id = proposal.id;
        self.proposals.insert(id, proposal);
        self.proposal_offers.insert(id, Vec::new());
        tracing::debug!(proposal_id = %id, "blind RFP submitted");
        Ok(id)
    }

    // ── Respond to RFP ─────────────────────────────────────────────────────

    /// Anonymous provider submits an offer in response to an open proposal.
    pub fn respond_rfp(
        &mut self,
        proposal_id: ProposalId,
        provider_id: ParticipantId,
        offer: DataOffer,
    ) -> Result<OfferId, SdbpError> {
        let proposal = self
            .proposals
            .get(&proposal_id)
            .ok_or(SdbpError::ProposalNotFound(proposal_id))?;

        if proposal.phase != ProposalPhase::Open {
            return Err(SdbpError::ProposalNotOpen(proposal_id));
        }

        // Asset must be zero-trace.
        if !offer.asset.zero_trace {
            return Err(SdbpError::AssetNotZeroTrace(offer.asset.id));
        }

        // Offer proposal_id must match.
        if offer.proposal_id != proposal_id {
            return Err(SdbpError::OfferProposalMismatch(offer.id, proposal_id));
        }

        let offer_id = offer.id;
        self.offers.insert(offer_id, offer);
        self.proposal_offers
            .entry(proposal_id)
            .or_default()
            .push(offer_id);

        tracing::debug!(offer_id = %offer_id, proposal_id = %proposal_id, "offer submitted to RFP");
        Ok(offer_id)
    }

    // ── Match RFP ──────────────────────────────────────────────────────────

    /// Return the IDs of offers that satisfy the proposal's requirements.
    ///
    /// Matching criteria:
    ///  - Asset category is in `requirements.categories`.
    ///  - Asset `sovereignty_class` ≥ `requirements.min_sovereignty_class`.
    ///  - `asking_price` ≤ `requirements.max_budget` (same token type).
    ///  - Asset `size_bytes` within `[min_size_bytes, max_size_bytes]` (0 = unbounded).
    pub fn match_rfp(&self, proposal_id: ProposalId) -> Result<Vec<OfferId>, SdbpError> {
        let proposal = self
            .proposals
            .get(&proposal_id)
            .ok_or(SdbpError::ProposalNotFound(proposal_id))?;

        if proposal.phase == ProposalPhase::Finalized
            || proposal.phase == ProposalPhase::Cancelled
        {
            return Err(SdbpError::ProposalAlreadyFinalized(proposal_id));
        }

        let reqs = &proposal.requirements;

        let matching: Vec<OfferId> = self
            .proposal_offers
            .get(&proposal_id)
            .map(|ids| ids.as_slice())
            .unwrap_or_default()
            .iter()
            .filter_map(|&offer_id| {
                let offer = self.offers.get(&offer_id)?;
                if offer_matches(offer, reqs) {
                    Some(offer_id)
                } else {
                    None
                }
            })
            .collect();

        if matching.is_empty() {
            return Err(SdbpError::NoMatchingOffers(proposal_id));
        }

        Ok(matching)
    }

    // ── Select offer ───────────────────────────────────────────────────────

    /// Requestor selects a matching offer.  Prepares a settlement, locks escrow,
    /// and transitions the proposal to Finalized.  Returns the `SettlementId`.
    pub fn select_offer(
        &mut self,
        proposal_id: ProposalId,
        offer_id: OfferId,
        tokens: &mut TokenMechanics,
        settlement: &mut Settlement,
    ) -> Result<SettlementId, SdbpError> {
        // Validate proposal state.
        {
            let proposal = self
                .proposals
                .get(&proposal_id)
                .ok_or(SdbpError::ProposalNotFound(proposal_id))?;

            if proposal.phase == ProposalPhase::Finalized {
                return Err(SdbpError::ProposalAlreadyFinalized(proposal_id));
            }
            if proposal.phase != ProposalPhase::Open
                && proposal.phase != ProposalPhase::Matching
            {
                return Err(SdbpError::ProposalNotOpen(proposal_id));
            }
        }

        // Validate offer.
        let (requestor_id, provider_id, asset, asking_price) = {
            let proposal = self.proposals.get(&proposal_id).ok_or(SdbpError::ProposalNotFound(proposal_id))?;
            let offer = self
                .offers
                .get(&offer_id)
                .ok_or(SdbpError::OfferNotFound(offer_id))?;

            if offer.proposal_id != proposal_id {
                return Err(SdbpError::OfferProposalMismatch(offer_id, proposal_id));
            }

            (
                proposal.requestor_id,
                offer.provider_id,
                offer.asset.clone(),
                offer.asking_price.clone(),
            )
        };

        // Lock escrow from requestor.
        let escrow_id = tokens.lock_escrow(requestor_id, &asking_price)?;

        // Prepare settlement.
        let sid = settlement.prepare(
            proposal_id,
            SourceKind::BlindRfp,
            requestor_id,
            provider_id,
            asset,
            asking_price,
            escrow_id,
        );

        // Finalize proposal.
        let proposal = self.proposals.get_mut(&proposal_id).ok_or(SdbpError::ProposalNotFound(proposal_id))?;
        proposal.phase = ProposalPhase::Finalized;
        proposal.finalized_at = Some(chrono::Utc::now());

        tracing::info!(
            proposal_id = %proposal_id,
            offer_id = %offer_id,
            settlement_id = %sid,
            "RFP offer selected; settlement prepared"
        );

        Ok(sid)
    }

    // ── Queries ────────────────────────────────────────────────────────────

    pub fn get_proposal(&self, id: ProposalId) -> Option<&Proposal> {
        self.proposals.get(&id)
    }

    pub fn get_offer(&self, id: OfferId) -> Option<&DataOffer> {
        self.offers.get(&id)
    }

    pub fn offer_count(&self, proposal_id: ProposalId) -> usize {
        self.proposal_offers
            .get(&proposal_id)
            .map_or(0, |v| v.len())
    }

    // ── Snapshot / restore ─────────────────────────────────────────────────

    /// Snapshot all proposals with their associated offers.
    pub fn snapshot(&self) -> Vec<(&Proposal, Vec<&DataOffer>)> {
        self.proposals.values().map(|proposal| {
            let offers = self.proposal_offers
                .get(&proposal.id)
                .map(|ids| ids.iter().filter_map(|id| self.offers.get(id)).collect::<Vec<_>>())
                .unwrap_or_default();
            (proposal, offers)
        }).collect()
    }

    /// Restore a proposal and its offers directly, bypassing phase guards.
    /// Called only from `SdbpProtocol::restore_from_session()`.
    pub fn restore_proposal(&mut self, proposal: Proposal, offers: Vec<DataOffer>) {
        let proposal_id = proposal.id;
        let offer_ids: Vec<OfferId> = offers.iter().map(|o| o.id).collect();
        self.proposal_offers.insert(proposal_id, offer_ids);
        for offer in offers {
            self.offers.insert(offer.id, offer);
        }
        self.proposals.insert(proposal_id, proposal);
    }
}

// ── Matching logic ─────────────────────────────────────────────────────────────

fn offer_matches(offer: &DataOffer, reqs: &DataRequirements) -> bool {
    // Category must be in requirements list.
    if !reqs.categories.contains(&offer.asset.category) {
        return false;
    }

    // Sovereignty class must meet minimum.
    if offer.asset.sovereignty_class < reqs.min_sovereignty_class {
        return false;
    }

    // Price must be within budget and same token type.
    if offer.asking_price.token != reqs.max_budget.token {
        return false;
    }
    if offer.asking_price.amount > reqs.max_budget.amount {
        return false;
    }

    // Size bounds (0 = unconstrained).
    if reqs.min_size_bytes > 0 && offer.asset.size_bytes < reqs.min_size_bytes {
        return false;
    }
    if reqs.max_size_bytes > 0 && offer.asset.size_bytes > reqs.max_size_bytes {
        return false;
    }

    true
}

fn validate_requirements(reqs: &DataRequirements) -> Result<(), SdbpError> {
    if reqs.categories.is_empty() {
        return Err(SdbpError::ProtocolState(
            "DataRequirements must specify at least one category".to_string(),
        ));
    }
    if reqs.min_sovereignty_class == 0 || reqs.min_sovereignty_class > 5 {
        return Err(SdbpError::SovereigntyClassTooLow {
            class: reqs.min_sovereignty_class,
            minimum: 1,
        });
    }
    Ok(())
}

// ── Unit tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        settlement::Settlement,
        token::TokenMechanics,
        types::{DataAsset, DataCategory, DataOffer, DataRequirements, TokenAmount, TokenType},
    };

    fn make_requirements(budget: u64) -> DataRequirements {
        DataRequirements {
            categories: vec![DataCategory::Behavioral],
            min_sovereignty_class: 1,
            max_budget: TokenAmount::diem(budget),
            min_size_bytes: 0,
            max_size_bytes: 0,
            specification: "test spec".to_string(),
        }
    }

    fn make_offer(proposal_id: ProposalId, price: u64) -> DataOffer {
        let asset = DataAsset::new(
            DataCategory::Behavioral,
            2,
            2048,
            "b".repeat(64),
            "test offer asset".into(),
        );
        DataOffer::new(
            proposal_id,
            Uuid::new_v4(),
            asset,
            TokenAmount::diem(price),
            String::new(),
        )
    }

    #[test]
    fn full_brfp_lifecycle() {
        let mut brfp = BlindRfp::new();
        let mut tokens = TokenMechanics::new();
        let mut settlement = Settlement::new();

        let requestor = Uuid::new_v4();
        tokens.credit(requestor, &TokenAmount::diem(5000)).unwrap();

        // Submit RFP.
        let proposal_id = brfp
            .submit_rfp(requestor, make_requirements(3000))
            .unwrap();

        // Provider responds.
        let offer = make_offer(proposal_id, 1500);
        let offer_id = brfp
            .respond_rfp(proposal_id, Uuid::new_v4(), offer)
            .unwrap();

        // Match.
        let matches = brfp.match_rfp(proposal_id).unwrap();
        assert!(matches.contains(&offer_id));

        // Select.
        let sid = brfp
            .select_offer(proposal_id, offer_id, &mut tokens, &mut settlement)
            .unwrap();

        // Execute settlement.
        let receipt = settlement.execute(sid, &mut tokens, 0).unwrap();
        assert_eq!(receipt.buyer_id, requestor);
        assert_eq!(receipt.amount.amount, 1500);
    }

    #[test]
    fn over_budget_offer_does_not_match() {
        let mut brfp = BlindRfp::new();
        let requestor = Uuid::new_v4();
        let proposal_id = brfp.submit_rfp(requestor, make_requirements(1000)).unwrap();
        let offer = make_offer(proposal_id, 2000); // over budget
        brfp.respond_rfp(proposal_id, Uuid::new_v4(), offer).unwrap();

        assert!(matches!(
            brfp.match_rfp(proposal_id),
            Err(SdbpError::NoMatchingOffers(_))
        ));
    }

    #[test]
    fn wrong_category_does_not_match() {
        let mut brfp = BlindRfp::new();
        let requestor = Uuid::new_v4();
        let proposal_id = brfp.submit_rfp(requestor, make_requirements(5000)).unwrap();

        // Offer with Medical asset — proposal wants Behavioral only.
        let mut asset = DataAsset::new(
            DataCategory::Medical,
            2,
            512,
            "c".repeat(64),
            "medical data".into(),
        );
        asset.zero_trace = true;
        let offer = DataOffer::new(
            proposal_id,
            Uuid::new_v4(),
            asset,
            TokenAmount::diem(100),
            String::new(),
        );
        brfp.respond_rfp(proposal_id, Uuid::new_v4(), offer).unwrap();

        assert!(matches!(
            brfp.match_rfp(proposal_id),
            Err(SdbpError::NoMatchingOffers(_))
        ));
    }

    #[test]
    fn finalized_proposal_cannot_be_selected_again() {
        let mut brfp = BlindRfp::new();
        let mut tokens = TokenMechanics::new();
        let mut settlement = Settlement::new();
        let requestor = Uuid::new_v4();
        tokens.credit(requestor, &TokenAmount::diem(5000)).unwrap();

        let proposal_id = brfp.submit_rfp(requestor, make_requirements(5000)).unwrap();
        let offer = make_offer(proposal_id, 100);
        let offer_id = brfp.respond_rfp(proposal_id, Uuid::new_v4(), offer).unwrap();
        brfp.select_offer(proposal_id, offer_id, &mut tokens, &mut settlement)
            .unwrap();

        // Second selection attempt must fail.
        let offer2 = make_offer(proposal_id, 200);
        let offer_id2 = {
            // We need to bypass the Open check to insert another offer for the test.
            // In production the proposal would already be Finalized.
            brfp.offers.insert(offer2.id, offer2.clone());
            offer2.id
        };
        assert!(matches!(
            brfp.select_offer(proposal_id, offer_id2, &mut tokens, &mut settlement),
            Err(SdbpError::ProposalAlreadyFinalized(_))
        ));
    }
}
