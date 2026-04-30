# AUTARCH Sovereign — Pricing Infrastructure

> **BSM-C v7.0.0** · Genesis Seal v1.4 `DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC` · 534 certified tests
>
> _Last revised against `settlement.rs` constant `LICENSE_COST = 300_000` (cents)._

---

## Table of Contents

1. [Philosophy & Anti-Extraction Clause](#1-philosophy--anti-extraction-clause)
2. [License Tiers](#2-license-tiers)
3. [Earn-to-Own Mechanics](#3-earn-to-own-mechanics)
4. [SDBP — Sovereign Data Buyer Protocol](#4-sdbp--sovereign-data-buyer-protocol)
5. [Tokenomic Split (67/30/3)](#5-tokenomic-split-67303)
6. [DIEM Conversion Rate & VVV Pipeline](#6-diem-conversion-rate--vvv-pipeline)
7. [Vanguard Treasury (3%)](#7-vanguard-treasury-3)
8. [Pricing Infrastructure Code](#8-pricing-infrastructure-code)
9. [Revenue Projections](#9-revenue-projections)
10. [Compliance References](#10-compliance-references)

---

## 1. Philosophy & Anti-Extraction Clause

AUTARCH Sovereign is architected around a **single axiom**: software ownership must be literal, not licensed. Every pricing decision derives from this axiom. The following mechanisms are permanently prohibited:

| Prohibited Model | Reason | Governing Article |
|---|---|---|
| Monthly/annual subscription | Creates perpetual dependency; violates user sovereignty | Article IV §2 |
| Per-seat / concurrent-user pricing | Penalizes collaboration; commoditises human attention | Article IV §3 |
| Usage-based metering | Requires cloud telemetry; violates data sovereignty | Article VII §1 (Krypt.DB) |
| Feature-gated tiers | Fragments the codebase; creates artificial scarcity | Article IV §4 |
| Freemium → upsell funnels | Designed for extraction, not empowerment | Article IV §1 |

**No SQL. No cloud. No telemetry. No subscriptions. Ever.**

The only revenue mechanism is a one-time license acquisition — partially or fully self-funded by the user's own data-intent auctions through SDBP. After the license is paid in full, the user retains 97% of all future SDBP income in perpetuity.

---

## 2. License Tiers

### 2.1 Tier Overview

| Tier | Price (USD) | Price (cents, canonical) | Acquisition Path | Node Cap |
|---|---|---|---|---|
| **Solo** | $3,000 | `300_000` | Upfront payment **or** SDBP earn-to-own | 1 |
| **Node Operator** | $3,000 × 50 = $150,000 | `15_000_000` | Bulk / negotiated, SDBP mesh-accelerated | 50 |
| **Institution** | Custom (contact Vanguard) | `TBD` | Direct settlement, custom SLA | Unlimited |

> **Canonical unit**: All internal accounting uses `i64` cents to avoid floating-point drift. The constant `LICENSE_COST: i64 = 300_000` in `settlement.rs` is the single source of truth for the Solo tier.

### 2.2 Solo Tier — Earn-to-Own

The flagship acquisition path. A user installs AUTARCH Sovereign, begins generating anonymised intent signals through normal IDE usage, and SDBP auctions progressively retire the $3,000 obligation. The software is **fully functional from day one** — the debt is a financial obligation, not a feature lock.

### 2.3 Node Operator Tier

A 50-node mesh license. Each node operates its own SDBP engine; 3% of each node's gross SDBP income flows to the Vanguard Treasury as a mesh-maintenance fee. Node Operators may sub-license individual seats at their discretion under the terms of Article VI.

### 2.4 Institution Tier

Custom pricing negotiated directly with Vanguard. Includes:
- Dedicated BSM-C certification support
- Priority security audit scheduling
- Custom Genesis Seal issuance for fork-verified builds
- White-glove mesh onboarding

---

## 3. Earn-to-Own Mechanics

### 3.1 How the Debt Ledger Works

Every SDBP settlement event triggers a **settlement transaction** recorded in Krypt.DB (local, encrypted, append-only). The 67% DIEM tranche is immediately converted and applied against the outstanding `LICENSE_COST` balance.

```
outstanding_balance(t) = LICENSE_COST − Σ [sdbp_gross(i) × 0.67]  for all i ≤ t
```

The license transitions to **Paid-In-Full** (`PIF`) status the moment `outstanding_balance ≤ 0`.

### 3.2 Repayment Timeline Scenarios

Assumptions: SDBP income is net of Vanguard's 3% before the 67/30 split is applied to the remaining 97%.

| Avg Monthly SDBP Income | Monthly DIEM Applied (67%) | Months to PIF | Total SDBP Gross at PIF |
|---|---|---|---|
| $40 / mo | $26.80 | ~112 months | ~$4,480 |
| $80 / mo | $53.60 | **~56 months** | ~$4,480 |
| $150 / mo | $100.50 | **~30 months** | ~$4,500 |
| $250 / mo | $167.50 | **~18 months** | ~$4,500 |
| $500 / mo | $335.00 | **~9 months** | ~$4,500 |

> The total gross SDBP value required to retire the debt converges to ~$4,478 because only 67% of gross income is applied. The remaining 33% (30% to user VVV + 3% Vanguard) flows regardless of debt status.

### 3.3 Post-Payoff Perpetual Split

Once `outstanding_balance = 0`, the settlement engine re-routes automatically:

| Recipient | Pre-PIF | Post-PIF |
|---|---|---|
| DIEM (license paydown) | 67% | 0% |
| User VVV wallet | 30% | **97%** |
| Vanguard Treasury | 3% | 3% |

The user's wallet share grows from 30% to 97% — a **3.23× multiplier** on take-home income — with no action required. The Vanguard 3% is permanent; it funds ongoing mesh security and BSM-C certification for future releases.

---

## 4. SDBP — Sovereign Data Buyer Protocol

### 4.1 What SDBP Is

SDBP is a **blind auction engine** built into AUTARCH Sovereign's local runtime. It allows authorised data buyers (research institutions, AI labs, analytics firms) to bid on **anonymised, aggregated intent signals** derived from the user's IDE interactions — keystrokes, file-type patterns, refactor frequency, error signatures — with all identifying information stripped before auction.

**No raw data ever leaves the device.** Only a cryptographically-hashed, differentially-private signal bundle is broadcast to the SDBP mesh.

### 4.2 SDBP Auction Lifecycle

```
1. Signal Capture     → Local Krypt.DB write (encrypted)
2. Anonymisation      → Differential privacy layer (ε-DP, Article VII §3)
3. Bundle Formation   → Periodic aggregation (default: 24h window)
4. Blind Auction      → Buyers submit sealed bids to mesh node
5. Settlement         → Winning bid disbursed via 67/30/3 split
6. Ledger Update      → Outstanding balance decremented in Krypt.DB
```

### 4.3 Data Buyer Onboarding

Data buyers interact with SDBP through the Vanguard-operated buyer gateway. Buyers must:
1. Stake VVV tokens as bid collateral
2. Agree to the AUTARCH Data Use Charter (no re-identification, no resale)
3. Accept Vanguard's 3% auction fee (separate from the user-side 3%)

---

## 5. Tokenomic Split (67/30/3)

### 5.1 Split Table

| Tranche | Percentage | Recipient | Purpose |
|---|---|---|---|
| DIEM paydown | **67%** | Venice AI DIEM token burn | Retires license debt; funds local inference credits |
| User VVV | **30%** | User's Venice VVV wallet | Direct user income; usable for inference, staking, or withdrawal |
| Vanguard Treasury | **3%** | Vanguard multisig | Mesh maintenance, security audits, BSM-C certification |

### 5.2 Why 67%?

The 67% figure is calibrated so that:
- At median SDBP income (~$80–$150/mo), the license retires within 18–56 months
- The user retains 30% cash-equivalent income from day one, creating immediate incentive
- DIEM accumulation provides a natural hedge: as Venice AI inference costs rise, the DIEM stockpile offsets them

### 5.3 Split Constants (canonical)

```rust
// src/pricing/constants.rs
pub const LICENSE_COST:        i64 = 300_000;   // cents ($3,000.00)
pub const SPLIT_DIEM:          u32 = 67;        // percent
pub const SPLIT_USER_VVV:      u32 = 30;        // percent
pub const SPLIT_VANGUARD:      u32 = 3;         // percent
pub const SPLIT_DENOMINATOR:   u32 = 100;       // basis
pub const SPLIT_POST_PIF_USER: u32 = 97;        // percent (post-payoff user share)

// Invariant: SPLIT_DIEM + SPLIT_USER_VVV + SPLIT_VANGUARD == SPLIT_DENOMINATOR
```

---

## 6. DIEM Conversion Rate & VVV Pipeline

### 6.1 Token Hierarchy

```
USD (auction settlement)
  └─► VVV  (Venice native token — liquid, tradeable)
        └─► DIEM  (Venice AI inference token — utility-only)
```

SDBP auctions settle in USD-equivalent. The settlement engine performs two conversions:
1. **USD → VVV**: at current Venice DEX spot rate (fetched via local Venice API client, no cloud dependency)
2. **VVV → DIEM**: at Venice's published inference credit rate

### 6.2 Inference Pricing Reference

| Model | Context Window | Approx. DIEM/1M tokens | Primary Use |
|---|---|---|---|
| `qwen-2.5-coder-32b-instruct` | 128K | ~0.20 DIEM | Code completion, refactoring |
| `llama-3.3-70b-instruct` | 128K | ~0.18 DIEM | General reasoning, documentation |
| Future models (BSM-C v8+) | TBD | TBD | — |

> Pricing pulled from Venice AI API at runtime; stored locally in Krypt.DB inference-rate cache. Cache TTL: 1 hour. No network call blocks inference.

### 6.3 VVV → DIEM Conversion in Settlement

```
gross_sdbp_usd     → full auction payment
diem_tranche_usd   = gross_sdbp_usd × 0.67
vvv_spot_rate      = venice_api::get_vvv_usd_rate()     // local cache, non-blocking
diem_per_vvv       = venice_api::get_diem_per_vvv()     // local cache, non-blocking
diem_acquired      = (diem_tranche_usd / vvv_spot_rate) × diem_per_vvv
license_balance   -= (diem_tranche_usd × 100) as i64   // decrement in cents
```

DIEM acquired is deposited into the user's local Venice inference wallet, automatically available for `qwen-2.5-coder` completions.

---

## 7. Vanguard Treasury (3%)

### 7.1 What the 3% Funds

| Budget Line | Allocation (indicative) | Description |
|---|---|---|
| Mesh network maintenance | 40% | P2P infrastructure, relay nodes, DHT upkeep |
| Security audits | 30% | Third-party cryptographic audits of BSM-C releases |
| BSM-C certification | 20% | Genesis Seal issuance, test suite verification (534 tests) |
| Legal & compliance | 10% | Data charter enforcement, GDPR/CCPA alignment |

### 7.2 Treasury Governance

The Vanguard Treasury is a **multisig wallet** (3-of-5 keyholders). No single party controls disbursements. All expenditures above a threshold are published on-chain with a 72-hour veto window for registered Node Operators.

### 7.3 Treasury Inflows at Scale

| Active Nodes | Avg SDBP/node/mo | Gross Monthly SDBP | Vanguard 3% Monthly |
|---|---|---|---|
| 1,000 | $100 | $100,000 | **$3,000** |
| 5,000 | $100 | $500,000 | **$15,000** |
| 10,000 | $100 | $1,000,000 | **$30,000** |

---

## 8. Pricing Infrastructure Code

### 8.1 Module Layout

```
src/
└── pricing/
    ├── mod.rs              // public re-exports
    ├── constants.rs        // LICENSE_COST, SPLIT_*, SPLIT_DENOMINATOR
    ├── settlement.rs       // SettlementEngine — core 67/30/3 logic
    ├── ledger.rs           // Krypt.DB balance tracking
    ├── sdbp.rs             // SDBP auction client & bid evaluation
    └── conversion.rs       // VVV/DIEM rate cache & conversion math
```

### 8.2 `constants.rs`

```rust
//! Canonical pricing constants for AUTARCH Sovereign BSM-C v7.0.0.
//! All monetary values are stored as i64 cents to prevent floating-point drift.

/// Solo license cost in cents ($3,000.00).
/// Single source of truth — referenced by settlement.rs and ledger.rs.
pub const LICENSE_COST: i64 = 300_000;

/// Tokenomic split percentages (must sum to SPLIT_DENOMINATOR).
pub const SPLIT_DIEM:        u32 = 67;
pub const SPLIT_USER_VVV:    u32 = 30;
pub const SPLIT_VANGUARD:    u32 = 3;
pub const SPLIT_DENOMINATOR: u32 = 100;

/// Post-payoff user share (SPLIT_DIEM redirected to user after PIF).
pub const SPLIT_POST_PIF_USER: u32 = 97;

/// Node Operator license multiplier (50 nodes).
pub const NODE_OPERATOR_SEATS: u32 = 50;

/// Rate cache TTL in seconds.
pub const RATE_CACHE_TTL_SECS: u64 = 3_600;

const _SPLIT_INVARIANT: () = assert!(
    SPLIT_DIEM + SPLIT_USER_VVV + SPLIT_VANGUARD == SPLIT_DENOMINATOR,
    "Tokenomic split percentages must sum to 100"
);
```

### 8.3 `settlement.rs` — Core Settlement Engine

```rust
//! Settlement engine: applies SDBP auction proceeds to the license ledger.

use crate::pricing::{
    constants::*,
    conversion::ConversionCache,
    ledger::LicenseLedger,
};

/// Outcome of a single SDBP settlement event.
#[derive(Debug)]
pub struct SettlementResult {
    pub gross_cents:       i64,
    pub diem_cents:        i64,   // 67% pre-PIF, 0% post-PIF
    pub user_vvv_cents:    i64,   // 30% pre-PIF, 97% post-PIF
    pub vanguard_cents:    i64,   // always 3%
    pub balance_after:     i64,   // remaining license obligation (0 = PIF)
    pub pif_triggered:     bool,  // true if this settlement crossed zero
}

pub struct SettlementEngine<'a> {
    ledger:  &'a mut LicenseLedger,
    rates:   &'a ConversionCache,
}

impl<'a> SettlementEngine<'a> {
    pub fn new(ledger: &'a mut LicenseLedger, rates: &'a ConversionCache) -> Self {
        Self { ledger, rates }
    }

    /// Apply a single SDBP auction payment (in cents) to the license ledger.
    pub fn settle(&mut self, gross_cents: i64) -> SettlementResult {
        let pif = self.ledger.is_paid_in_full();

        let vanguard_cents = gross_cents * SPLIT_VANGUARD as i64 / SPLIT_DENOMINATOR as i64;
        let remainder      = gross_cents - vanguard_cents;

        let (diem_cents, user_vvv_cents) = if pif {
            // Post-PIF: entire remainder goes to user VVV wallet
            (0, remainder)
        } else {
            let diem = gross_cents * SPLIT_DIEM as i64 / SPLIT_DENOMINATOR as i64;
            let vvv  = gross_cents * SPLIT_USER_VVV as i64 / SPLIT_DENOMINATOR as i64;
            (diem, vvv)
        };

        let pif_triggered = if !pif && diem_cents > 0 {
            self.ledger.apply_payment(diem_cents)
        } else {
            false
        };

        SettlementResult {
            gross_cents,
            diem_cents,
            user_vvv_cents,
            vanguard_cents,
            balance_after: self.ledger.outstanding_balance(),
            pif_triggered,
        }
    }
}
```

### 8.4 `ledger.rs` — Krypt.DB Balance Tracker

```rust
//! Local, encrypted, append-only license balance ledger (Krypt.DB backed).

use crate::pricing::constants::LICENSE_COST;

pub struct LicenseLedger {
    outstanding: i64,  // cents remaining; 0 = Paid-In-Full
}

impl LicenseLedger {
    pub fn new() -> Self {
        Self { outstanding: LICENSE_COST }
    }

    pub fn load_from_kryptdb() -> Result<Self, LedgerError> {
        // Deserialise from local Krypt.DB encrypted store.
        // Returns Err only if the database is corrupt or tampered.
        todo!("kryptdb::read_balance()")
    }

    /// Apply a DIEM-tranche payment. Returns true if this call triggers PIF.
    pub fn apply_payment(&mut self, diem_cents: i64) -> bool {
        let was_owing = self.outstanding > 0;
        self.outstanding = (self.outstanding - diem_cents).max(0);
        was_owing && self.outstanding == 0
    }

    pub fn outstanding_balance(&self) -> i64 { self.outstanding }
    pub fn is_paid_in_full(&self) -> bool { self.outstanding <= 0 }
}

#[derive(Debug)]
pub struct LedgerError(pub String);
```

### 8.5 `conversion.rs` — VVV/DIEM Rate Cache

```rust
//! Non-blocking Venice API rate cache. TTL: 1 hour. No cloud dependency —
//! rates are fetched from the locally-running Venice inference node.

use std::time::{Duration, Instant};
use crate::pricing::constants::RATE_CACHE_TTL_SECS;

pub struct ConversionCache {
    vvv_usd:    f64,
    diem_per_vvv: f64,
    fetched_at: Instant,
}

impl ConversionCache {
    pub fn get_vvv_usd(&mut self) -> f64 {
        self.refresh_if_stale();
        self.vvv_usd
    }

    pub fn get_diem_per_vvv(&mut self) -> f64 {
        self.refresh_if_stale();
        self.diem_per_vvv
    }

    /// Convert a USD-denominated amount into DIEM units.
    pub fn usd_to_diem(&mut self, usd: f64) -> f64 {
        let vvv_amount = usd / self.get_vvv_usd();
        vvv_amount * self.get_diem_per_vvv()
    }

    fn refresh_if_stale(&mut self) {
        let ttl = Duration::from_secs(RATE_CACHE_TTL_SECS);
        if self.fetched_at.elapsed() > ttl {
            // Non-blocking local Venice API call; falls back to cached value on failure.
            if let Ok((vvv, diem)) = venice_api::fetch_rates() {
                self.vvv_usd      = vvv;
                self.diem_per_vvv = diem;
                self.fetched_at   = Instant::now();
            }
        }
    }
}
```

---

## 9. Revenue Projections

### 9.1 Assumptions

- Average SDBP income per node: $100/month (conservative)
- License uptake: 100% Solo earn-to-own (most conservative for Vanguard)
- No upfront payment revenue modelled (bonus if it occurs)

### 9.2 Monthly Ecosystem Flows at Scale

| Metric | 1,000 Nodes | 5,000 Nodes | 10,000 Nodes |
|---|---|---|---|
| Gross SDBP / month | $100,000 | $500,000 | $1,000,000 |
| DIEM tranche (67%) | $67,000 | $335,000 | $670,000 |
| User VVV take-home (30%) | $30,000 | $150,000 | $300,000 |
| Vanguard Treasury (3%) | **$3,000** | **$15,000** | **$30,000** |
| Annual Vanguard inflow | **$36,000** | **$180,000** | **$360,000** |

### 9.3 License Retirement Velocity at Scale

At 1,000 nodes all in earn-to-own at $80/mo avg SDBP income:

| Month | Nodes at PIF (cumulative) | Nodes post-PIF (97% split) |
|---|---|---|
| 18 | ~0 (early adopters) | ~0 |
| 36 | ~180 | ~180 |
| 56 | ~500 | ~500 |
| 72 | ~850 | ~850 |

Post-PIF nodes generate **3.23× more user-side income**, increasing SDBP participation incentive and mesh data quality — a flywheel effect.

### 9.4 Upfront License Revenue (Supplement)

If even 10% of users pay $3,000 upfront at each scale tier:

| Scale | Upfront Buyers | One-Time Revenue |
|---|---|---|
| 1,000 nodes | 100 | $300,000 |
| 5,000 nodes | 500 | $1,500,000 |
| 10,000 nodes | 1,000 | $3,000,000 |

Upfront payments bypass the earn-to-own ledger entirely; the 67/30/3 SDBP split begins immediately in post-PIF configuration (97/3).

---

## 10. Compliance References

| Article | Title | Pricing Implication |
|---|---|---|
| Article IV §1 | Anti-Extraction Principle | Prohibits freemium, upsell, and attention-harvesting models |
| Article IV §2 | Subscription Prohibition | No recurring fees; one-time license only |
| Article IV §3 | Per-Seat Prohibition | License covers the human, not the machine |
| Article IV §4 | Feature Completeness | All features ship in every tier; no artificial gates |
| Article VI | Sub-Licensing (Node Operators) | Node Operators may sub-license under defined terms |
| Article VII §1 | Krypt.DB Sovereignty | All financial data stored locally, encrypted, append-only |
| Article VII §3 | Differential Privacy | SDBP signals anonymised before leaving device |

---

## Appendix A — Key Constants Quick Reference

| Constant | Value | File |
|---|---|---|
| `LICENSE_COST` | `300_000` (i64 cents) | `src/pricing/constants.rs` |
| `SPLIT_DIEM` | `67` | `src/pricing/constants.rs` |
| `SPLIT_USER_VVV` | `30` | `src/pricing/constants.rs` |
| `SPLIT_VANGUARD` | `3` | `src/pricing/constants.rs` |
| `SPLIT_POST_PIF_USER` | `97` | `src/pricing/constants.rs` |
| `NODE_OPERATOR_SEATS` | `50` | `src/pricing/constants.rs` |
| `RATE_CACHE_TTL_SECS` | `3_600` | `src/pricing/constants.rs` |

## Appendix B — Genesis Seal

```
BSM-C v7.0.0 · Genesis Seal v1.4
SHA-256: DE8593075E09B7B42B096E513BD27E5CB95798F3FF500F9EF2B97B40EC611BBC
Tests:   534 (all passing)
```

Any build whose test suite does not reproduce this seal is not an authorised AUTARCH Sovereign distribution. Node Operators must verify the seal before onboarding nodes to the SDBP mesh.

---

*AUTARCH Sovereign — Own your tools. Own your data. Own your future.*
