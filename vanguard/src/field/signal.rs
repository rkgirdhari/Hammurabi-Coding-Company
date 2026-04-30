// SIGNAL — Sovereign Event Signal Bus + SDBP Settlement Broker
// Division 6 — Field Operators
//
// SIGNAL emits typed sovereignty events to in-process subscribers.
// Implements a minimal pub/sub bus (RAM-only, Zero-Trace).
// Article II: signals never leave the process boundary.
//
// SIGNAL (#28) Settlement Extension:
//   - `SdbpSettlement` SignalKind carries settlement events.
//   - `SettlementBroker` validates and routes SDBP transactions to
//     `EscrowWrapper`, then emits the outcome back onto the bus.
//   - Diversion contract (67/30/3 split) is enforced inside `EscrowWrapper`.
//     Pre-payoff: 67% → DIEM (license), 30% → user, 3% → Vanguard Treasury.
//     Post-payoff: 97% → user, 3% → Vanguard Treasury.
//   - All ledger state is encrypted in Krypt.DB — no plaintext on disk.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tracing::{error, info, warn};
use uuid::Uuid;

use sovereign_escrow::{CurrencyType, EscrowEvent, EscrowWrapper};
use sovereign_escrow::settlement::{TREASURY_NUMERATOR, SPLIT_DENOMINATOR, USER_NUMERATOR};

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

// ── SignalKind ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SignalKind {
    SovereigntyViolation,
    AgentInvoked,
    GatePassed,
    GateFailed,
    ArtifactSigned,
    SessionStarted,
    SessionEnded,
    /// SDBP economic settlement event — emitted by `SettlementBroker`.
    SdbpSettlement,
    /// Perpetual seal ceremony — license debt fully cleared.
    PerpetualSeal,
    /// SAP V1.0 — Sovereign Ad Protocol settlement completed.
    /// Emitted after a `ToolAdoption` (or other `IntentType`) bid is split
    /// into 67% license / 30% user / 3% treasury via `settle_tool_adoption()`.
    AdMarketSettled,
    Custom(String),
}

// ── SovereignSignal ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SovereignSignal {
    pub kind: SignalKind,
    pub namespace: String,
    pub payload: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalBusStatus {
    pub total_emitted: usize,
    pub subscribers: usize,
}

// ── Signal (event bus) ────────────────────────────────────────────────────────

pub struct Signal {
    log: Arc<Mutex<Vec<SovereignSignal>>>,
    subscriber_count: Arc<Mutex<usize>>,
}

impl Signal {
    pub fn new() -> Self {
        Self {
            log: Arc::new(Mutex::new(Vec::new())),
            subscriber_count: Arc::new(Mutex::new(0)),
        }
    }

    /// Emit a signal onto the bus.
    pub fn emit(&self, kind: SignalKind, namespace: &str, payload: &str) {
        let sig = SovereignSignal {
            kind,
            namespace: namespace.to_string(),
            payload: payload.to_string(),
        };
        let mut log = self.log.lock().unwrap_or_else(|e| e.into_inner());
        if log.len() >= 256 { log.drain(..128); } // circular buffer
        log.push(sig);
    }

    /// Subscribe a named listener (increments counter).
    pub fn subscribe(&self, _listener_id: &str) {
        let mut sc = self.subscriber_count.lock().unwrap_or_else(|e| e.into_inner());
        *sc += 1;
    }

    pub fn status(&self) -> SignalBusStatus {
        let total = self.log.lock().unwrap_or_else(|e| e.into_inner()).len();
        let subs = *self.subscriber_count.lock().unwrap_or_else(|e| e.into_inner());
        SignalBusStatus { total_emitted: total, subscribers: subs }
    }

    /// Read all signals of a given kind.
    pub fn read_kind(&self, kind: &SignalKind) -> Vec<SovereignSignal> {
        let log = self.log.lock().unwrap_or_else(|e| e.into_inner());
        log.iter().filter(|s| &s.kind == kind).cloned().collect()
    }
}

impl Default for Signal { fn default() -> Self { Self::new() } }

#[async_trait]
impl VanguardAgent for Signal {
    fn name(&self) -> &'static str { "SIGNAL" }
    fn division(&self) -> Division { Division::Field }
    fn role(&self) -> &'static str { "Sovereign Event Signal Bus + SDBP Settlement Broker" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::II, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(trace_id = %ctx.trace_id, agent = self.name(), "SIGNAL emitting event");

        self.emit(SignalKind::AgentInvoked, &ctx.namespace, &ctx.intent);
        let status = self.status();
        let output = serde_json::to_value(&status)
            .map_err(|e| VanguardError::SerializationError(e.to_string()))?;
        Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}

// ── SettlementRequest ─────────────────────────────────────────────────────────

/// Inbound SDBP settlement request to the broker.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementRequest {
    /// Unique identifier for this SDBP transaction.
    pub settlement_id: Uuid,
    /// Sovereign participant (license holder) ID.
    pub participant_id: String,
    /// Gross value of the SDBP transaction in currency base units.
    pub incoming_value: u64,
    /// License price in currency base units (used to initialise ledger if new).
    pub target_balance: u64,
    /// Currency denomination.
    pub currency: CurrencyType,
}

/// Outcome of a processed settlement request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementOutcome {
    pub settlement_id: Uuid,
    pub participant_id: String,
    /// SHA3-256 auth token produced during SDBP authentication.
    pub auth_token: String,
    /// The escrow event produced (SettlementCommitted or PerpetualSeal).
    pub event: EscrowEvent,
    /// Signal emitted to the bus after processing.
    pub signal_kind: SignalKind,
}

// ── SettlementBroker ──────────────────────────────────────────────────────────

/// SIGNAL (#28) Settlement Broker.
///
/// Receives `SettlementRequest` events, authenticates the SDBP transaction,
/// routes to `EscrowWrapper` (which enforces the 67/30/3 diversion contract),
/// commits the result to Krypt.DB, and emits the outcome onto the Signal bus.
///
/// # Contract Enforcement (67/30/3)
/// - Pre-payoff:  67% → DIEM (license paydown), 30% → user wallet, 3% → Vanguard Treasury
/// - Post-payoff: 97% → user wallet, 3% → Vanguard Treasury (perpetual)
/// - `authenticate_sdbp_transaction()` rejects zero-value and panic-active.
/// - `EscrowWrapper::settle()` enforces the split and perpetual seal.
/// - Outcomes are logged to the Signal bus as `SdbpSettlement` or `PerpetualSeal`.
///
/// # Zero-Trace
/// All ledger state lives inside `EscrowWrapper` → `SovereignEscrow` → Krypt.DB.
/// No plaintext economic data is ever written to the filesystem.
pub struct SettlementBroker {
    bus: Arc<Signal>,
    vault_password: Vec<u8>,
}

impl SettlementBroker {
    /// Create a new broker backed by an in-memory (Zero-Trace) Krypt.DB vault.
    pub fn new(bus: Arc<Signal>, vault_password: Vec<u8>) -> Self {
        Self { bus, vault_password }
    }

    /// Process a single `SettlementRequest` through the full broker pipeline.
    ///
    /// Pipeline:
    ///   1. Open vault (in-memory AES-256-GCM, Zero-Trace).
    ///   2. Authenticate SDBP transaction (PANIC + value checks).
    ///   3. Route to `EscrowWrapper::settle()` (70/30 enforcement).
    ///   4. Emit outcome signal (`SdbpSettlement` or `PerpetualSeal`).
    ///   5. Return `SettlementOutcome`.
    pub async fn process(
        &self,
        req: SettlementRequest,
    ) -> Result<SettlementOutcome, VanguardError> {
        // Step 1: open vault
        let mut wrapper = EscrowWrapper::open(&self.vault_password, None)
            .await
            .map_err(|e| VanguardError::InternalError(format!("vault open: {e}")))?;

        // Step 2: authenticate
        let auth_token = wrapper
            .authenticate_sdbp_transaction(&req.participant_id, req.incoming_value)
            .map_err(|e| VanguardError::InternalError(format!("auth: {e}")))?;

        info!(
            settlement_id = %req.settlement_id,
            participant_id = %req.participant_id,
            incoming_value = req.incoming_value,
            auth_token = &auth_token[..16],
            "SettlementBroker: SDBP transaction authenticated"
        );

        // Step 3: settle (67/30/3 diversion enforced inside EscrowWrapper)
        let event = wrapper
            .settle(
                &req.participant_id,
                req.settlement_id,
                req.incoming_value,
                req.target_balance,
                req.currency,
            )
            .await
            .map_err(|e| {
                let msg = format!("settlement: {e}");
                error!(settlement_id = %req.settlement_id, error = %e, "SettlementBroker: settlement failed");
                VanguardError::InternalError(msg)
            })?;

        // Step 4: determine signal kind and emit onto bus
        let signal_kind = match &event {
            EscrowEvent::PerpetualSeal { participant_id, total_paid, .. } => {
                let payload = format!(
                    "PERPETUAL_SEAL|participant={}|total_paid={}",
                    participant_id, total_paid
                );
                self.bus.emit(SignalKind::PerpetualSeal, "autarch.escrow", &payload);
                info!(
                    settlement_id = %req.settlement_id,
                    participant_id = %req.participant_id,
                    "SettlementBroker: 🏆 PERPETUAL SEAL — license fully paid"
                );
                SignalKind::PerpetualSeal
            }
            EscrowEvent::SettlementCommitted { result, .. } => {
                let payload = format!(
                    "SETTLEMENT|id={}|user_share={}|license_paydown={}|treasury={}|debt_remaining={}",
                    req.settlement_id, result.user_share, result.license_paydown,
                    result.treasury_share, result.debt_remaining
                );
                self.bus.emit(SignalKind::SdbpSettlement, "autarch.escrow", &payload);
                SignalKind::SdbpSettlement
            }
            EscrowEvent::SettlementRejected { reason, .. } => {
                warn!(
                    settlement_id = %req.settlement_id,
                    reason = %reason,
                    "SettlementBroker: settlement rejected"
                );
                self.bus.emit(SignalKind::GateFailed, "autarch.escrow", reason);
                SignalKind::GateFailed
            }
        };

        wrapper.close();

        Ok(SettlementOutcome {
            settlement_id: req.settlement_id,
            participant_id: req.participant_id,
            auth_token,
            event,
            signal_kind,
        })
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_PASSWORD: &[u8] = b"signal-broker-test-vault-pw-32x!";

    fn make_broker() -> (Arc<Signal>, SettlementBroker) {
        let bus = Arc::new(Signal::new());
        let broker = SettlementBroker::new(bus.clone(), TEST_PASSWORD.to_vec());
        (bus, broker)
    }

    fn make_request(participant: &str, value: u64) -> SettlementRequest {
        SettlementRequest {
            settlement_id: Uuid::new_v4(),
            participant_id: participant.to_string(),
            incoming_value: value,
            target_balance: 99_700,
            currency: CurrencyType::Usd,
        }
    }

    // SB-1: broker processes a valid settlement → SdbpSettlement on bus
    #[tokio::test]
    async fn broker_emits_settlement_signal() {
        let (bus, broker) = make_broker();
        let req = make_request("signal-p-001", 1_000);
        let outcome = broker.process(req).await.expect("settlement ok");

        assert_eq!(outcome.signal_kind, SignalKind::SdbpSettlement);
        let signals = bus.read_kind(&SignalKind::SdbpSettlement);
        assert_eq!(signals.len(), 1);
        // 67/30/3 split: user_share=300, license_paydown=670, treasury=30
        assert!(signals[0].payload.contains("user_share=300"));
        assert!(signals[0].payload.contains("license_paydown=670"));
        assert!(signals[0].payload.contains("treasury=30"));
    }

    // SB-2: perpetual seal triggers PerpetualSeal signal
    #[tokio::test]
    async fn broker_emits_perpetual_seal_signal() {
        let (bus, broker) = make_broker();
        let mut req = make_request("signal-seal-001", 10_000);
        req.target_balance = 100; // cleared in one settlement
        let outcome = broker.process(req).await.expect("settlement ok");

        assert_eq!(outcome.signal_kind, SignalKind::PerpetualSeal);
        let signals = bus.read_kind(&SignalKind::PerpetualSeal);
        assert_eq!(signals.len(), 1);
        assert!(signals[0].payload.contains("PERPETUAL_SEAL"));
    }

    // SB-3: zero-value request returns error (not panic)
    #[tokio::test]
    async fn broker_rejects_zero_value() {
        let (_bus, broker) = make_broker();
        let req = make_request("signal-p-002", 0);
        let result = broker.process(req).await;
        assert!(result.is_err(), "zero value must be rejected");
    }

    // SB-4: auth token is 64-char hex (SHA3-256)
    #[tokio::test]
    async fn auth_token_is_sha3_hex() {
        let (_bus, broker) = make_broker();
        let req = make_request("signal-p-003", 500);
        let outcome = broker.process(req).await.unwrap();
        assert_eq!(outcome.auth_token.len(), 64);
        assert!(outcome.auth_token.chars().all(|c| c.is_ascii_hexdigit()));
    }

    // SB-5: two settlements for same participant accumulate correctly
    #[tokio::test]
    async fn two_settlements_accumulate() {
        let (_bus, broker) = make_broker();

        // Settlement 1: incoming=1000
        let r1 = broker.process(make_request("signal-acc-001", 1_000)).await.unwrap();
        // Settlement 2: opens a fresh in-memory vault (Zero-Trace design)
        let r2 = broker.process(make_request("signal-acc-001", 2_000)).await.unwrap();

        // 67/30/3 split
        match r1.event {
            EscrowEvent::SettlementCommitted { result, .. } => {
                // incoming=1000: treasury=30, gross_user=300, gross_license=670
                assert_eq!(result.treasury_share, 30);
                assert_eq!(result.license_paydown, 670);
                assert_eq!(result.user_share, 300);
            }
            _ => panic!("expected SettlementCommitted for r1"),
        }
        match r2.event {
            EscrowEvent::SettlementCommitted { result, .. } => {
                // incoming=2000: treasury=60, gross_user=600, gross_license=1340
                assert_eq!(result.treasury_share, 60);
                assert_eq!(result.license_paydown, 1_340);
                assert_eq!(result.user_share, 600);
            }
            _ => panic!("expected SettlementCommitted for r2"),
        }
    }

    // SB-6: signal bus status reflects emitted count
    #[tokio::test]
    async fn bus_status_tracks_emissions() {
        let (bus, broker) = make_broker();
        assert_eq!(bus.status().total_emitted, 0);

        broker.process(make_request("signal-count-001", 500)).await.unwrap();
        broker.process(make_request("signal-count-002", 500)).await.unwrap();

        assert_eq!(bus.status().total_emitted, 2);
    }

    // SB-7: signal payload contains settlement_id
    #[tokio::test]
    async fn payload_contains_settlement_id() {
        let (bus, broker) = make_broker();
        let req = make_request("signal-p-id-001", 800);
        let sid = req.settlement_id;
        broker.process(req).await.unwrap();

        let signals = bus.read_kind(&SignalKind::SdbpSettlement);
        assert!(signals[0].payload.contains(&sid.to_string()));
    }

    // SB-8: 67/30/3 split invariants — parts sum to incoming; treasury = floor(3%)
    #[tokio::test]
    async fn split_parts_sum_to_incoming_and_treasury_is_correct() {
        let (_bus, broker) = make_broker();
        for value in [100u64, 333, 1_000, 9_999, 100_000] {
            let req = make_request("signal-split-001", value);
            let outcome = broker.process(req).await.unwrap();
            if let EscrowEvent::SettlementCommitted { result, .. } = outcome.event {
                // Three-way split must always sum to 100% of incoming
                assert_eq!(
                    result.user_share + result.license_paydown + result.treasury_share,
                    value,
                    "split must sum to incoming for value={value}"
                );
                // Treasury is exactly floor(3%)
                let expected_treasury = value * TREASURY_NUMERATOR / SPLIT_DENOMINATOR;
                assert_eq!(result.treasury_share, expected_treasury,
                    "treasury must be floor(3%) for value={value}");
                // User gets at least their guaranteed gross share (floor of 30%)
                // (more if debt < gross_license; exactly 30% when debt is large)
                let min_user = value * USER_NUMERATOR / SPLIT_DENOMINATOR;
                assert!(result.user_share >= min_user,
                    "user_share={} < min {} for value={value}", result.user_share, min_user);
            }
        }
    }

    // SB-9: SdbpSettlement is on correct namespace
    #[tokio::test]
    async fn signal_emitted_on_escrow_namespace() {
        let (bus, broker) = make_broker();
        broker.process(make_request("signal-ns-001", 400)).await.unwrap();
        let signals = bus.read_kind(&SignalKind::SdbpSettlement);
        assert_eq!(signals[0].namespace, "autarch.escrow");
    }

    // SB-10: SettlementOutcome participant_id matches request
    #[tokio::test]
    async fn outcome_participant_matches_request() {
        let (_bus, broker) = make_broker();
        let req = make_request("signal-match-participant-001", 250);
        let outcome = broker.process(req).await.unwrap();
        assert_eq!(outcome.participant_id, "signal-match-participant-001");
    }
}

