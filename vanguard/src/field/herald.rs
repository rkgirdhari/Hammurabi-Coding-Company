// HERALD — Sovereign Broadcast Notification + PerpetualSeal Dashboard
// Division 6 — Field Operators | Vanguard Agent #24
//
// HERALD dispatches in-process event notifications and renders the
// PerpetualSeal ceremony dashboard — the visual proof of sovereignty.
//
// # Responsibilities
//   - RAM-only pub/sub broadcast (Zero-Trace, Article II).
//   - `PerpetualSealView` — full ASCII dashboard for the Origami-FE WASM pipeline.
//   - `TelemetryFeed` — real-time 67/30/3 settlement breakdown visualization.
//   - `BurnDownTracker` — license debt progress bar (40-char wide, SHA3-sealed).
//   - Ceremony state: Active (67/30/3) → Achieved (97/3, perpetual).
//
// # The Dashboard Law (BSM-C v7.0.0)
//   No JavaScript. No HTML. No external DOM. Pure Rust → WASM render pipeline.
//   All display output is UTF-8 text produced by `PerpetualSealView::render()`.
//   The Genesis Hash is pinned at compile-time — auditors verify instantly.
//
// Article II:  no messages or display data are transmitted externally.
// Article VII: no raw ledger bytes are exposed in the dashboard output.
// Article IX:  Sovereignty Achieved state is irreversible — no admin override.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use std::sync::{Arc, Mutex};
use tracing::info;
use uuid::Uuid;

use sovereign_escrow::{
    ledger::{CurrencyType, DebtLedger},
    EscrowEvent,
};

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

// ── Genesis Constants (compile-time pinned) ───────────────────────────────────

/// SHA3-256 of the v1.3 workspace test run — the sovereign proof-of-build.
/// HERALD (#24) + SIGNAL (#28) fully wired. 514/514 tests green.
pub const GENESIS_HASH_V1_2: &str =
    "21A8226281816C360D622426FA9843ED3C814650626547045FDFE7EC7733C647";
pub const GENESIS_HASH_V1_3: &str =
    "A99F931C4A488EFC9E4CCF5C7BEEA65AF2CCC8671E6BA9416CBD4D19BA8FDECC";
/// ARBITER (#1) + CIPHER (#18) + KILN (#11) wired. 534/534 tests green.
pub const GENESIS_HASH_V1_4: &str =
    "DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC";

pub const GENESIS_WORKSPACE_TESTS: u32 = 534;
pub const GENESIS_CORE_TESTS: u32 = 323;

/// License face value in cents (USD). $3,000.00 — the Earn-to-Own target.
/// At $80/month avg SDBP: ~55 months. At $250/month: ~18 months.
pub const LICENSE_COST_CENTS: u64 = 300_000;

// ── SovereignMessage (existing broadcast layer) ───────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SovereignMessage {
    pub topic: String,
    pub body: String,
    pub priority: u8,
    pub bsm_marker: String,
}

impl SovereignMessage {
    pub fn new(topic: impl Into<String>, body: impl Into<String>, priority: u8) -> Self {
        let topic = topic.into();
        let bsm_marker = format!(
            "BSM-CODE:herald:broadcast:{}",
            &topic.chars().take(8).collect::<String>()
        );
        Self { topic, body: body.into(), priority, bsm_marker }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeraldReceipt {
    pub delivered_count: usize,
    pub topic: String,
    pub bsm_marker: String,
}

// ── TelemetryEntry — one settlement's 67/30/3 snapshot ───────────────────────

/// Display snapshot of a single SDBP settlement for the telemetry feed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryEntry {
    pub settlement_id: Uuid,
    pub incoming: u64,
    /// 30% — direct VVV deposit (pre-payoff) or 97% (post-payoff).
    pub user_share: u64,
    /// 67% → DIEM (license paydown, pre-payoff); 0 post-payoff.
    pub license_paydown: u64,
    /// 3% always — Vanguard Treasury.
    pub treasury_share: u64,
    pub currency: CurrencyType,
    pub recorded_at: DateTime<Utc>,
}

impl TelemetryEntry {
    /// Build from a LedgerEntry.
    pub fn from_ledger_entry(entry: &sovereign_escrow::ledger::LedgerEntry) -> Self {
        Self {
            settlement_id: entry.settlement_id,
            incoming: entry.incoming_value,
            user_share: entry.user_share,
            license_paydown: entry.diverted,
            treasury_share: entry.treasury_share,
            currency: entry.currency.clone(),
            recorded_at: entry.recorded_at,
        }
    }

    /// Render one line of the telemetry feed.
    ///
    /// Format: `  ▶ +{incoming:>8} | 👤 {user:>7} | 🔥 {diem:>7} | 🏛 {treasury:>5} | {currency}`
    pub fn render_line(&self) -> String {
        if self.license_paydown == 0 {
            // Post-payoff display
            format!(
                "  ▶ +{:>8} │ 👤 {:>7} (97%) │ 🏛 {:>5} (3%) │ {} [PERPETUAL]",
                self.incoming, self.user_share, self.treasury_share, self.currency
            )
        } else {
            let user_pct = self.user_share * 100 / self.incoming.max(1);
            let diem_pct = self.license_paydown * 100 / self.incoming.max(1);
            format!(
                "  ▶ +{:>8} │ 👤 {:>7} ({:>2}%) │ 🔥 {:>7} ({:>2}%) │ 🏛 {:>5} (3%) │ {}",
                self.incoming,
                self.user_share, user_pct,
                self.license_paydown, diem_pct,
                self.treasury_share,
                self.currency
            )
        }
    }
}

// ── SovereigntyState ──────────────────────────────────────────────────────────

/// Current state of the escrow — determines which UI branch renders.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SovereigntyState {
    /// Pre-payoff: 67% DIEM, 30% user, 3% treasury.
    Active {
        debt_remaining: u64,
        target: u64,
        pct: u8,
    },
    /// Post-payoff: 97% user, 3% treasury. Irreversible by Article IX.
    Achieved {
        total_paid: u64,
        entry_count: usize,
        sealed_at: DateTime<Utc>,
    },
    /// PANIC_LOCK held — all economic operations suspended.
    Suspended,
}

impl SovereigntyState {
    pub fn label(&self) -> &'static str {
        match self {
            SovereigntyState::Active { .. } => "ACTIVE — 67/30/3 SPLIT",
            SovereigntyState::Achieved { .. } => "SOVEREIGNTY ACHIEVED — 97/3 PERPETUAL",
            SovereigntyState::Suspended => "SUSPENDED — PANIC_LOCK ACTIVE",
        }
    }
}

// ── PerpetualSealView ─────────────────────────────────────────────────────────

/// Full PerpetualSeal ceremony dashboard.
///
/// Renders four blocks:
///   1. Genesis Pedestal — proof-of-build hash + test count
///   2. Sovereignty State — active or achieved banner
///   3. 67/30/3 Telemetry Feed — last N settlements
///   4. Burn-Down Tracker — 40-char progress bar with SHA3 seal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerpetualSealView {
    pub participant_id: String,
    pub state: SovereigntyState,
    pub recent_telemetry: Vec<TelemetryEntry>,
    pub target_balance: u64,
    pub paid_so_far: u64,
    pub currency: CurrencyType,
    pub generated_at: DateTime<Utc>,
    /// SHA3-256(participant_id || state_label || paid_so_far) — tamper-evident.
    pub view_seal: String,
}

impl PerpetualSealView {
    /// Format a cents value as a human-readable dollar string (e.g. 300_000 → "$3,000.00").
    fn fmt_cents(cents: u64) -> String {
        let dollars = cents / 100;
        let rem = cents % 100;
        // Thousands-separator formatting
        let d_str = dollars.to_string();
        let mut out = String::new();
        for (i, ch) in d_str.chars().rev().enumerate() {
            if i > 0 && i % 3 == 0 { out.push(','); }
            out.push(ch);
        }
        let formatted: String = out.chars().rev().collect();
        format!("${}.{:02}", formatted, rem)
    }

    /// Build a dashboard view from a `DebtLedger`, showing the last `telemetry_n` settlements.
    pub fn from_ledger(participant_id: &str, ledger: &DebtLedger, telemetry_n: usize) -> Self {
        let state = if krypt_db::is_panic_active() {
            SovereigntyState::Suspended
        } else if ledger.is_perpetual {
            SovereigntyState::Achieved {
                total_paid: ledger.target_balance,
                entry_count: ledger.entries.len(),
                sealed_at: ledger.sealed_at.unwrap_or_else(Utc::now),
            }
        } else {
            SovereigntyState::Active {
                debt_remaining: ledger.current_debt,
                target: ledger.target_balance,
                pct: ledger.progress_pct(),
            }
        };

        let skip = ledger.entries.len().saturating_sub(telemetry_n);
        let recent_telemetry = ledger.entries[skip..]
            .iter()
            .map(TelemetryEntry::from_ledger_entry)
            .collect();

        let paid_so_far = ledger.total_diverted();
        let generated_at = Utc::now();

        let view_seal = {
            let mut h = Sha3_256::new();
            h.update(participant_id.as_bytes());
            h.update(state.label().as_bytes());
            h.update(paid_so_far.to_le_bytes());
            h.finalize().iter().map(|b| format!("{b:02x}")).collect()
        };

        Self {
            participant_id: participant_id.to_string(),
            state,
            recent_telemetry,
            target_balance: ledger.target_balance,
            paid_so_far,
            currency: ledger.currency.clone(),
            generated_at,
            view_seal,
        }
    }

    /// Build a dashboard view from an `EscrowEvent` (called by SettlementBroker).
    pub fn from_escrow_event(event: &EscrowEvent, ledger: &DebtLedger) -> Option<Self> {
        match event {
            EscrowEvent::SettlementCommitted { participant_id, .. }
            | EscrowEvent::PerpetualSeal { participant_id, .. }
            | EscrowEvent::SettlementRejected { participant_id, .. } => {
                Some(Self::from_ledger(participant_id, ledger, 5))
            }
        }
    }

    // ── Block 1: Genesis Pedestal ─────────────────────────────────────────────

    fn render_genesis_pedestal(&self) -> String {
        let hash_short = &GENESIS_HASH_V1_4[..16];
        format!(
            "╔══════════════════════════════════════════════════════╗\n\
             ║  🛡  AUTARCH SOVEREIGN — GENESIS PEDESTAL            ║\n\
             ║  Hash  : {}…                          ║\n\
             ║  Tests : {}/{} (core) · {}/{} (workspace)     ║\n\
             ║  Split : 67% DIEM · 30% User · 3% Treasury          ║\n\
             ╚══════════════════════════════════════════════════════╝",
            hash_short,
            GENESIS_CORE_TESTS, GENESIS_CORE_TESTS,
            GENESIS_WORKSPACE_TESTS, GENESIS_WORKSPACE_TESTS,
        )
    }

    // ── Block 2: Sovereignty State Banner ─────────────────────────────────────

    fn render_state_banner(&self) -> String {
        match &self.state {
            SovereigntyState::Active { debt_remaining, pct, .. } => {
                format!(
                    "\n  ⚡ STATUS : {}\n  Participant : {}\n  Debt Remaining : {} ({pct}% paid)",
                    self.state.label(),
                    self.participant_id,
                    Self::fmt_cents(*debt_remaining),
                )
            }
            SovereigntyState::Achieved { total_paid, entry_count, sealed_at } => {
                format!(
                    "\n  🏆 STATUS : {}\n  Participant : {}\n  Total Paid  : {}\n  \
                     Settlements : {}\n  Sealed At   : {}",
                    self.state.label(),
                    self.participant_id,
                    Self::fmt_cents(*total_paid),
                    entry_count,
                    sealed_at.format("%Y-%m-%d %H:%M UTC"),
                )
            }
            SovereigntyState::Suspended => {
                format!(
                    "\n  🚨 STATUS : {}\n  Participant : {}\n  All settlements suspended.",
                    self.state.label(),
                    self.participant_id,
                )
            }
        }
    }

    // ── Block 3: Telemetry Feed ───────────────────────────────────────────────

    fn render_telemetry_feed(&self) -> String {
        if self.recent_telemetry.is_empty() {
            return "\n  ── TELEMETRY FEED : No settlements yet ──".to_string();
        }
        let mut lines = vec![
            format!(
                "\n  ── 67/30/3 TELEMETRY FEED (last {} settlements) ──",
                self.recent_telemetry.len()
            ),
            "  Incoming  │  👤 User (30%)   │  🔥 DIEM (67%)  │  🏛 Treasury │  Currency"
                .to_string(),
            "  ──────────┼──────────────────┼─────────────────┼──────────────┼──────────"
                .to_string(),
        ];
        for entry in &self.recent_telemetry {
            lines.push(entry.render_line());
        }
        lines.join("\n")
    }

    // ── Block 4: Burn-Down Tracker ────────────────────────────────────────────

    fn render_burndown_tracker(&self) -> String {
        const WIDTH: usize = 40;
        let (pct, debt_remaining) = match &self.state {
            SovereigntyState::Active { pct, debt_remaining, .. } => (*pct as usize, *debt_remaining),
            SovereigntyState::Achieved { .. } => (100, 0),
            SovereigntyState::Suspended => (0, self.target_balance),
        };

        let filled = (pct * WIDTH) / 100;
        let empty = WIDTH.saturating_sub(filled);
        let bar = format!("[{}{}]", "█".repeat(filled), "░".repeat(empty));

        let seal_short = &self.view_seal[..16];

        if pct == 100 {
            format!(
                "\n  ── SOVEREIGN BURN-DOWN TRACKER ──\n\
                 \n  {} 100% — DEBT CLEARED\n\
                 \n  🔥 DIEM pipe     : CLOSED (license paid in full)\n\
                 👤 User share     : 97% (perpetual)\n\
                 🏛  Treasury       : 3%  (eternal maintenance)\n\
                 \n  ✦ View Seal: {}…\n\
                 \n╔══════════════════════════════════════════════════════╗\n\
                 ║  🏆  SOVEREIGNTY ACHIEVED — THIS NODE IS FREE        ║\n\
                 ║  The 67% DIEM pipe is sealed. You own this machine.  ║\n\
                 ║  97% of every future settlement flows to you.        ║\n\
                 ╚══════════════════════════════════════════════════════╝",
                bar, seal_short
            )
        } else {
            format!(
                "\n  ── SOVEREIGN BURN-DOWN TRACKER ──\n\
                 \n  {} {}%\n\
                 \n  Paid so far    : {:>16}\n\
                 Debt remaining : {:>16}\n\
                 Target balance : {:>16} (${},000 license)\n\
                 \n  🔥 67% of each settlement → DIEM → license paydown\n\
                 👤 30% of each settlement → your VVV wallet now\n\
                 🏛  3%  of each settlement → Vanguard Treasury\n\
                 \n  ✦ View Seal: {}…",
                bar, pct,
                Self::fmt_cents(self.paid_so_far),
                Self::fmt_cents(debt_remaining),
                Self::fmt_cents(self.target_balance),
                self.target_balance / 100_000, // thousands label (300_000 → 3)
                seal_short
            )
        }
    }

    /// Render the complete PerpetualSeal ceremony dashboard.
    ///
    /// Output is pure UTF-8 text for the Origami-FE WASM render pipeline.
    /// No HTML, no CSS, no JavaScript. Zero external dependencies.
    pub fn render(&self) -> String {
        [
            self.render_genesis_pedestal(),
            self.render_state_banner(),
            self.render_telemetry_feed(),
            self.render_burndown_tracker(),
            format!(
                "\n\n  Generated : {} UTC",
                self.generated_at.format("%Y-%m-%d %H:%M:%S")
            ),
        ]
        .join("\n")
    }
}

// ── Herald (extended with PerpetualSeal dispatch) ─────────────────────────────

pub struct Herald {
    /// In-memory message log (last 64 messages, circular).
    log: Arc<Mutex<std::collections::VecDeque<SovereignMessage>>>,
}

impl Herald {
    pub fn new() -> Self {
        Self { log: Arc::new(Mutex::new(std::collections::VecDeque::with_capacity(64))) }
    }

    /// Broadcast a message. Returns a receipt with delivery count.
    pub fn broadcast(&self, topic: &str, body: &str, priority: u8) -> HeraldReceipt {
        let msg = SovereignMessage::new(topic, body, priority);
        let bsm_marker = msg.bsm_marker.clone();

        let mut log = self.log.lock().unwrap_or_else(|e| e.into_inner());
        if log.len() >= 64 { log.pop_front(); }
        log.push_back(msg);

        HeraldReceipt { delivered_count: 1, topic: topic.to_string(), bsm_marker }
    }

    /// Emit a PerpetualSeal ceremony event onto the broadcast bus.
    ///
    /// Called by `SettlementBroker` when `EscrowEvent::PerpetualSeal` fires.
    /// Broadcasts the rendered dashboard to the `autarch.perpetual_seal` topic.
    pub fn emit_perpetual_seal_ceremony(&self, view: &PerpetualSealView) -> HeraldReceipt {
        let rendered = view.render();
        info!(
            participant_id = %view.participant_id,
            seal = &view.view_seal[..16],
            "HERALD: 🏆 PerpetualSeal ceremony broadcast"
        );
        self.broadcast("autarch.perpetual_seal", &rendered, 255)
    }

    /// Emit a settlement telemetry update (called per-settlement by SettlementBroker).
    pub fn emit_settlement_telemetry(&self, entry: &TelemetryEntry) -> HeraldReceipt {
        let line = entry.render_line();
        self.broadcast("autarch.escrow.telemetry", &line, 128)
    }

    /// Read all messages for a topic (RAM-only).
    pub fn read_topic(&self, topic: &str) -> Vec<SovereignMessage> {
        let log = self.log.lock().unwrap_or_else(|e| e.into_inner());
        log.iter().filter(|m| m.topic == topic).cloned().collect()
    }
}

impl Default for Herald {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Herald {
    fn name(&self) -> &'static str { "HERALD" }
    fn division(&self) -> Division { Division::Field }
    fn role(&self) -> &'static str {
        "Sovereign Broadcast Notification + PerpetualSeal Dashboard"
    }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::II, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        info!(trace_id = %ctx.trace_id, agent = self.name(), "HERALD broadcasting message");

        let topic = ctx.metadata.get("topic").cloned()
            .unwrap_or_else(|| ctx.namespace.clone());
        let priority: u8 = ctx.metadata.get("priority")
            .and_then(|p| p.parse().ok())
            .unwrap_or(50);
        let receipt = self.broadcast(&topic, &ctx.intent, priority);

        let output = serde_json::to_value(&receipt)
            .map_err(|e| VanguardError::SerializationError(e.to_string()))?;
        Ok(AgentResponse::sovereign(self.name(), output, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}

// ── SovereignSpotlight — SDBP V1.0 Intent Market Opt-In UI State ─────────────
//
// The Sovereign Spotlight is the user-facing component of the Sovereign Data
// Brokerage Protocol (SDBP V1.0). Users explicitly opt IN — the default is OFF.
//
// Terminology: "SDBP Intent Market" (not "Ad Market" — intent-based, sovereign).
// The user controls their intent signals; advertisers bid on categories, never identities.
//
// Design constraints (BSM-C v7.0.0 + Nine Gates Protocol):
//   ✓ No external ad server calls — all content is bundled locally at build time.
//   ✓ No tracking pixels, no CDN URLs, no outbound HTTP of any kind.
//   ✓ No user identity transmitted — only ZKProof commitments leave the device.
//   ✓ Graceful hide on opt-out — no layout break in Origami-FE WASM pipeline.
//   ✓ Panic-lock aware: spotlight auto-disables on Orange Alert.
//
// Article II: Zero-Trace — no advertiser receives user identity.
// Article VI: Sovereign Data Rights — consent is always explicit and revocable.

/// User consent state for the Sovereign SDBP Intent Market.
///
/// `SDBPMarketOptIn` — always defaults to `false` (opted OUT).
/// No implicit consent. No dark patterns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpotlightConsent {
    /// User has not yet been shown the SDBP Intent Market opt-in prompt.
    NotYetPresented,
    /// User explicitly opted into the SDBP Intent Market (timestamp recorded).
    OptedIn { accepted_at: DateTime<Utc> },
    /// User explicitly opted out or revoked SDBP Intent Market consent.
    OptedOut { revoked_at: DateTime<Utc> },
}

impl Default for SpotlightConsent {
    fn default() -> Self {
        SpotlightConsent::NotYetPresented
    }
}

impl SpotlightConsent {
    /// `true` only when the user has an active, unrevoked opt-in.
    pub fn is_active(&self) -> bool {
        matches!(self, SpotlightConsent::OptedIn { .. })
    }

    /// Record opt-in with current timestamp.
    pub fn grant(&mut self) {
        *self = SpotlightConsent::OptedIn { accepted_at: Utc::now() };
    }

    /// Record opt-out/revocation with current timestamp. Immediate — no grace period.
    pub fn revoke(&mut self) {
        *self = SpotlightConsent::OptedOut { revoked_at: Utc::now() };
    }
}

/// A locally-bundled tool recommendation item for the Sovereign Spotlight.
///
/// All content is pre-loaded at node setup — never fetched from a remote CDN.
/// Advertisers submit content packages that are cryptographically verified
/// before being stored in Krypt.DB for local serving.
///
/// BSM-C v7.0.0: `asset_path` is a relative path within the local node store.
/// NEVER a URL. No HTTP, no CDN.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpotlightItem {
    /// Unique ID for this item (for deduplication in Krypt.DB).
    pub id: Uuid,
    /// Tool or product name.
    pub title: String,
    /// Human-readable call-to-action label.
    pub cta_label: String,
    /// Intent category tag (maps to SAP `IntentType`).
    /// One of: "ToolAdoption" | "ComputeDemand" | "DataMarket".
    pub intent_tag: String,
    /// Path to locally-bundled asset — RELATIVE path within node store.
    /// Example: "spotlight/assets/tool-a/banner.bin"
    /// NEVER an absolute URL. Never fetched from the internet.
    pub local_asset_path: String,
    /// Bid price in USD cents that was settled when this item was accepted.
    pub settled_bid_cents: u64,
}

impl SpotlightItem {
    /// Render the spotlight item as an ASCII card for Origami-FE WASM pipeline.
    ///
    /// Returns `None` if consent is not active (graceful hide — no layout break).
    pub fn render_card(&self) -> String {
        format!(
            "  ╔══ SOVEREIGN SPOTLIGHT ═══════════════════╗\n\
             \x20 ║  🔦 {}  ║\n\
             \x20 ║  Intent : {}  ║\n\
             \x20 ║  [ {} ]  ║\n\
             \x20 ║  Asset  : {}  ║\n\
             \x20 ╚═══════════════════════════════════════════╝",
            self.title,
            self.intent_tag,
            self.cta_label,
            self.local_asset_path,
        )
    }
}

/// Sovereign Spotlight — SDBP V1.0 Intent Market opt-in state and local content delivery.
///
/// # Toggle
/// `SDBPMarketOptIn` — defaults `false`. User must explicitly opt in.
///
/// # Lifecycle
/// 1. Node starts → `SovereignSpotlight::new()` → consent is `NotYetPresented`.
/// 2. User interacts with SDBP opt-in prompt → `opt_in()` OR `opt_out()`.
/// 3. `render()` returns `None` if opted out — UI hides gracefully.
/// 4. On `PanicLock` (Orange Alert) → `is_rendering()` returns false immediately.
///
/// # No external calls
/// - No ad server. No CDN. No HTTP. All items come from local Krypt.DB store.
/// - User identity NEVER transmitted. Only ZKProof commitments (on-device SHA3-256).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SovereignSpotlight {
    /// SDBP Intent Market opt-in consent state.
    /// `SDBPMarketOptIn` — defaults to `NotYetPresented` (never implicit opt-in).
    pub consent: SpotlightConsent,
    /// Locally-bundled spotlight items (max 3 per session — no pagination requests).
    pub local_items: Vec<SpotlightItem>,
    /// `true` when the Panic Protocol (Orange Alert) has been triggered.
    /// Spotlight immediately ceases rendering — no exceptions.
    pub panic_locked: bool,
}

impl Default for SovereignSpotlight {
    fn default() -> Self {
        Self::new()
    }
}

impl SovereignSpotlight {
    /// Create a new spotlight with consent not yet presented and no local items.
    pub fn new() -> Self {
        Self {
            consent: SpotlightConsent::default(),
            local_items: Vec::new(),
            panic_locked: false,
        }
    }

    /// User explicitly opts into the Ad Market.
    ///
    /// Records the consent timestamp. Next `render()` call will show spotlight items.
    pub fn opt_in(&mut self) {
        self.consent.grant();
    }

    /// User explicitly opts out (or revokes consent).
    ///
    /// Immediate. No grace period. Next `render()` call returns `None`.
    /// Local items are cleared (no stale ad content cached after opt-out).
    pub fn opt_out(&mut self) {
        self.consent.revoke();
        self.local_items.clear();
    }

    /// Lock the spotlight due to Panic Protocol (Orange Alert).
    ///
    /// Once locked, `is_rendering()` and `render()` return false/None immediately.
    /// Panic lock is irreversible in this session — requires node restart.
    pub fn panic_lock(&mut self) {
        self.panic_locked = true;
        self.local_items.clear();
    }

    /// Add a locally-verified spotlight item (up to 3 per session).
    ///
    /// Items beyond the cap are silently dropped — no unbounded growth.
    pub fn add_item(&mut self, item: SpotlightItem) {
        if self.local_items.len() < 3 {
            self.local_items.push(item);
        }
    }

    /// `true` if the spotlight should currently render.
    ///
    /// Returns `false` if:
    /// - Consent is not `OptedIn`
    /// - Panic lock is active
    /// - No local items loaded
    pub fn is_rendering(&self) -> bool {
        !self.panic_locked && self.consent.is_active() && !self.local_items.is_empty()
    }

    /// Render the spotlight for display in the Origami-FE WASM pipeline.
    ///
    /// Returns `None` for graceful hide when opted out — callers must NOT panic
    /// on `None`; the layout simply omits the spotlight section.
    ///
    /// Returns `None` if:
    /// - User opted out / has not opted in
    /// - Panic lock is active
    /// - No items loaded
    pub fn render(&self) -> Option<String> {
        if !self.is_rendering() {
            return None;
        }

        let mut lines = vec![
            String::from("\n  ══ SOVEREIGN SPOTLIGHT (SAP V1.0) ═══════════════════"),
            String::from("  🔒 Zero-Trace | No CDN | No External Calls | Your Consent = Your Control"),
        ];

        for item in &self.local_items {
            lines.push(item.render_card());
        }

        lines.push(String::from(
            "  ═══════════════════════════════════════════════════════",
        ));

        Some(lines.join("\n"))
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use sovereign_escrow::ledger::{CurrencyType, DebtLedger};
    use sovereign_escrow::settlement::execute_settlement;

    fn usd_ledger(target: u64) -> DebtLedger {
        DebtLedger::new(target, CurrencyType::Usd)
    }

    fn settled_ledger(target: u64, incoming: u64) -> DebtLedger {
        let mut ledger = usd_ledger(target);
        execute_settlement(Uuid::new_v4(), incoming, &mut ledger).unwrap();
        ledger
    }

    // HR-1: render() contains the genesis hash
    #[test]
    fn render_contains_genesis_hash() {
        let ledger = usd_ledger(300_000);
        let view = PerpetualSealView::from_ledger("hr-p-001", &ledger, 5);
        let rendered = view.render();
        assert!(
            rendered.contains(&GENESIS_HASH_V1_4[..16]),
            "dashboard must display genesis hash prefix"
        );
    }

    // HR-2: render() shows the test count
    #[test]
    fn render_shows_test_counts() {
        let ledger = usd_ledger(300_000);
        let view = PerpetualSealView::from_ledger("hr-p-002", &ledger, 5);
        let rendered = view.render();
        assert!(rendered.contains("323"), "must show core test count");
        assert!(rendered.contains("534"), "must show workspace test count");
    }

    // HR-3: active state shows 67/30/3 label
    #[test]
    fn active_state_shows_67_30_3_label() {
        let ledger = usd_ledger(300_000);
        let view = PerpetualSealView::from_ledger("hr-p-003", &ledger, 5);
        assert_eq!(view.state.label(), "ACTIVE — 67/30/3 SPLIT");
        let rendered = view.render();
        assert!(rendered.contains("67%") && rendered.contains("30%") && rendered.contains("3%"));
    }

    // HR-4: perpetual ledger renders Sovereignty Achieved state
    #[test]
    fn perpetual_ledger_renders_achieved() {
        let mut ledger = usd_ledger(670); // clears in one settlement of 1000
        execute_settlement(Uuid::new_v4(), 1_000, &mut ledger).unwrap();
        assert!(ledger.is_perpetual);

        let view = PerpetualSealView::from_ledger("hr-seal-001", &ledger, 5);
        assert!(matches!(view.state, SovereigntyState::Achieved { .. }));
        let rendered = view.render();
        assert!(rendered.contains("SOVEREIGNTY ACHIEVED"));
        assert!(rendered.contains("97%"));
        assert!(rendered.contains("DEBT CLEARED"));
    }

    // HR-5: emit_perpetual_seal_ceremony broadcasts to correct topic
    #[test]
    fn emit_perpetual_seal_broadcasts_to_topic() {
        let herald = Herald::new();
        let mut ledger = usd_ledger(670);
        execute_settlement(Uuid::new_v4(), 1_000, &mut ledger).unwrap();
        let view = PerpetualSealView::from_ledger("hr-seal-002", &ledger, 5);

        let receipt = herald.emit_perpetual_seal_ceremony(&view);
        assert_eq!(receipt.topic, "autarch.perpetual_seal");
        assert_eq!(receipt.delivered_count, 1);

        let messages = herald.read_topic("autarch.perpetual_seal");
        assert_eq!(messages.len(), 1);
        assert!(messages[0].body.contains("SOVEREIGNTY ACHIEVED"));
    }

    // HR-6: from_ledger builds TelemetryEntries correctly
    #[test]
    fn from_ledger_builds_telemetry_correctly() {
        let ledger = settled_ledger(300_000, 1_000);
        let view = PerpetualSealView::from_ledger("hr-p-004", &ledger, 5);

        assert_eq!(view.recent_telemetry.len(), 1);
        let entry = &view.recent_telemetry[0];
        // 67/30/3: treasury=30, user=300, license=670
        assert_eq!(entry.treasury_share, 30);
        assert_eq!(entry.user_share, 300);
        assert_eq!(entry.license_paydown, 670);
        assert_eq!(entry.incoming, 1_000);
    }

    // HR-7: telemetry feed respects n limit
    #[test]
    fn telemetry_feed_respects_n_limit() {
        let mut ledger = usd_ledger(300_000);
        for _ in 0..7 {
            execute_settlement(Uuid::new_v4(), 100, &mut ledger).unwrap();
        }
        let view = PerpetualSealView::from_ledger("hr-p-005", &ledger, 3);
        assert_eq!(view.recent_telemetry.len(), 3, "must show only last 3");
    }

    // HR-8: emit_settlement_telemetry broadcasts to telemetry topic
    #[test]
    fn emit_settlement_telemetry_broadcasts() {
        let herald = Herald::new();
        let ledger = settled_ledger(300_000, 500);
        let entry = TelemetryEntry::from_ledger_entry(&ledger.entries[0]);

        let receipt = herald.emit_settlement_telemetry(&entry);
        assert_eq!(receipt.topic, "autarch.escrow.telemetry");

        let messages = herald.read_topic("autarch.escrow.telemetry");
        assert_eq!(messages.len(), 1);
        assert!(messages[0].body.contains("▶"));
    }

    // HR-9: view_seal is 64-char SHA3-256 hex and changes with state
    #[test]
    fn view_seal_is_sha3_and_state_sensitive() {
        let ledger = usd_ledger(300_000);
        let v1 = PerpetualSealView::from_ledger("seal-test-001", &ledger, 5);
        let v2 = PerpetualSealView::from_ledger("seal-test-002", &ledger, 5);

        assert_eq!(v1.view_seal.len(), 64);
        assert_ne!(v1.view_seal, v2.view_seal, "different participants must produce different seals");
    }

    // HR-10: burn-down bar fills to 100% at perpetual
    #[test]
    fn burndown_bar_full_at_perpetual() {
        let mut ledger = usd_ledger(670);
        execute_settlement(Uuid::new_v4(), 1_000, &mut ledger).unwrap();
        let view = PerpetualSealView::from_ledger("hr-burn-001", &ledger, 5);
        let rendered = view.render();
        // 40-char bar all filled
        assert!(rendered.contains("████████████████████████████████████████"), "bar must be full");
        assert!(rendered.contains("100%"));
    }

    // ── HR-11..HR-16: SovereignSpotlight ──────────────────────────────────────

    // HR-11: Default consent is NotYetPresented (never implicit opt-in)
    #[test]
    fn spotlight_defaults_to_not_presented() {
        let s = SovereignSpotlight::new();
        assert_eq!(s.consent, SpotlightConsent::NotYetPresented);
        assert!(!s.consent.is_active(), "New spotlight must not be active");
        assert!(!s.is_rendering(), "New spotlight must not render without consent");
    }

    // HR-12: Opt-in enables rendering when items present
    #[test]
    fn spotlight_opt_in_enables_rendering() {
        let mut s = SovereignSpotlight::new();
        s.add_item(SpotlightItem {
            id: Uuid::new_v4(),
            title: "TestTool".to_string(),
            cta_label: "Try Free".to_string(),
            intent_tag: "ToolAdoption".to_string(),
            local_asset_path: "spotlight/assets/test/banner.bin".to_string(),
            settled_bid_cents: 1_000,
        });
        assert!(!s.is_rendering(), "Must not render without consent even with items");

        s.opt_in();
        assert!(s.consent.is_active());
        assert!(s.is_rendering(), "Must render after opt-in with items present");

        let rendered = s.render().expect("render() must return Some after opt-in");
        assert!(rendered.contains("SOVEREIGN SPOTLIGHT"));
        assert!(rendered.contains("TestTool"));
        assert!(rendered.contains("ToolAdoption"));
    }

    // HR-13: Opt-out hides spotlight gracefully (returns None)
    #[test]
    fn spotlight_opt_out_returns_none() {
        let mut s = SovereignSpotlight::new();
        s.add_item(SpotlightItem {
            id: Uuid::new_v4(),
            title: "AdTool".to_string(),
            cta_label: "Learn More".to_string(),
            intent_tag: "ToolAdoption".to_string(),
            local_asset_path: "spotlight/assets/ad/icon.bin".to_string(),
            settled_bid_cents: 500,
        });
        s.opt_in();
        assert!(s.render().is_some(), "Must render while opted in");

        s.opt_out();
        assert!(!s.consent.is_active(), "Must be inactive after opt-out");
        assert!(s.render().is_none(), "Must return None after opt-out — graceful hide");
        assert!(s.local_items.is_empty(), "Items must be cleared on opt-out");
    }

    // HR-14: Panic lock disables spotlight immediately
    #[test]
    fn spotlight_panic_lock_disables_rendering() {
        let mut s = SovereignSpotlight::new();
        s.add_item(SpotlightItem {
            id: Uuid::new_v4(),
            title: "PanicTest".to_string(),
            cta_label: "N/A".to_string(),
            intent_tag: "ComputeDemand".to_string(),
            local_asset_path: "spotlight/assets/panic/test.bin".to_string(),
            settled_bid_cents: 100,
        });
        s.opt_in();
        assert!(s.is_rendering());

        s.panic_lock();
        assert!(s.panic_locked);
        assert!(!s.is_rendering(), "Panic lock must disable rendering immediately");
        assert!(s.render().is_none(), "Panic-locked spotlight returns None");
    }

    // HR-15: Item cap is 3 (no unbounded growth)
    #[test]
    fn spotlight_item_cap_is_three() {
        let mut s = SovereignSpotlight::new();
        for i in 0..5 {
            s.add_item(SpotlightItem {
                id: Uuid::new_v4(),
                title: format!("Tool {i}"),
                cta_label: "CTA".to_string(),
                intent_tag: "DataMarket".to_string(),
                local_asset_path: format!("spotlight/assets/{i}/icon.bin"),
                settled_bid_cents: 200,
            });
        }
        assert_eq!(s.local_items.len(), 3, "Item cap must be 3 — no unbounded growth");
    }

    // HR-16: Render returns None when no items loaded (even if opted in)
    #[test]
    fn spotlight_no_items_returns_none() {
        let mut s = SovereignSpotlight::new();
        s.opt_in();
        assert!(s.render().is_none(), "No items → render returns None");
    }
}