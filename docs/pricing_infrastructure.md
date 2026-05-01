# AUTARCH Sovereign — Pricing and Settlement Reference
## Current repository-backed economic reference

**Project:** AUTARCH Sovereign  
**Primary code reference:** `sovereign-escrow\src\settlement.rs`  
**Evidence reference:** `docs\genesis_hash.md`  
**Date:** 2026-04-30

---

## Purpose

This document explains the **economic and settlement behavior that is visible in the repository today**.

It does **not** attempt to serve as:

- a sales forecast
- a financing memorandum
- a binding commercial price sheet
- a substitute for legal terms

Instead, it answers four narrower questions:

1. **What economic constants are visible in code?**
2. **How does the settlement split work today?**
3. **What can be said publicly without outrunning the implementation?**
4. **What still belongs to business policy rather than repository proof?**

---

## What the repository currently supports

The current codebase supports a documented settlement model in `sovereign-escrow\src\settlement.rs`.

That file defines:

- `LICENSE_COST = 300_000` cents (**$3,000.00**)
- `LICENSE_NUMERATOR = 67`
- `USER_NUMERATOR = 30`
- `TREASURY_NUMERATOR = 3`
- `SPLIT_DENOMINATOR = 100`

It also documents and implements two states:

| State | Split |
|---|---|
| **Pre-payoff** | 67% license paydown, 30% user share, 3% treasury |
| **Post-payoff / perpetual** | 97% user share, 3% treasury |

This is the strongest economic claim the repository currently supports directly.

---

## Repository-visible license and business boundary

The source repository is currently distributed under the **Apache License 2.0** at the repo root.

That means this document must distinguish between:

1. **source-code licensing in the repository**
2. **economic or commercial packaging described in project documents**

Any future commercial support, deployment, or institutional licensing terms should be published separately as business terms and must not be confused with the repository's current source license.

---

## Settlement behavior in the current code

### Pre-payoff behavior

Before the debt ledger reaches zero:

- the treasury share is computed first at **3%**
- the user share is computed at **30%**
- the remainder is treated as gross license paydown (**approximately 67%**, absorbing rounding)
- actual paydown is capped at the remaining debt
- any excess above the remaining debt flows back to the user share

This is visible in `execute_settlement()` in `sovereign-escrow\src\settlement.rs`.

### Post-payoff behavior

Once `ledger.is_perpetual` is active:

- treasury remains **3%**
- user share becomes the remainder (**approximately 97%**)
- license paydown becomes **0**

This behavior is also visible in `execute_settlement()`.

---

## Why the split matters

The code-backed significance of the current settlement model is:

- it defines an explicit anti-subscription economic posture
- it keeps user share visible in the settlement flow
- it preserves a constant treasury allocation
- it contains a documented post-payoff steady state rather than an indefinite paydown loop

Those are implementation-visible properties, not just marketing language.

---

## Publicly safe pricing statements

If this repository is described on `hammurabi.click` or other public sites today, the following are the safest evidence-backed statements:

### Supported by code

- The repository contains a settlement model with a **67/30/3 pre-payoff split**
- The repository contains a **$3,000 canonical license cost constant**
- The repository contains a **post-payoff 97/3 steady state**
- The repository contains a settlement path that caps paydown at remaining debt

### Supported by documentation but still operationally separate

- Hammurabi Coding Company is exploring a sovereignty-oriented, anti-subscription economic model
- Trust and assurance materials are available in the repository
- Pricing and packaging for customers should be presented as company policy, not as source-license terms

### Not safe to present as current fact unless separately operationalized

- live commercial pricing tiers
- active institutional procurement packages
- treasury governance promises not backed by actual operational governance
- token market assumptions
- revenue projections
- buyer gateway, marketplace, or onboarding flows not presently implemented end to end

---

## Reproducible economic reference points

The settlement implementation includes code comments giving example trajectories:

- around **$80/month** average settlement implies a multi-year payoff path
- around **$250/month** average settlement implies a shorter payoff path

These should be described publicly as **illustrative code comments / modeled examples**, not as measured operating data.

---

## What this document intentionally does not do

This document does not claim:

- that the commercial business model is finalized
- that customer pricing is contractually published
- that token flows are fully deployed in production
- that the source repository itself is the complete commercial agreement

Those are business, legal, and operational questions that sit outside what the repository alone can prove.

---

## Current public-site guidance

### For `hammurabi.click`

Use this document to support:

- product pricing philosophy
- explanation of the code-backed settlement model
- anti-subscription positioning
- trust-oriented product communication

Do **not** use it as a substitute for:

- final terms of sale
- customer agreements
- investor projections
- token-market promises

### For `hammurabicodingcompany.com`

Use this document as a corporate reference showing:

- the company is trying to align product economics with visible code
- the repository contains a documented settlement model
- commercial positioning is being treated as an engineering and governance subject, not just a marketing subject

### For `code.creator`

Use this document only as a technical reference for developers evaluating:

- settlement logic
- debt-ledger semantics
- code-backed economic invariants

---

## Implementation pointers

| Topic | Source |
|---|---|
| Settlement constants | `sovereign-escrow\src\settlement.rs` |
| Debt ledger behavior | `sovereign-escrow\src\ledger.rs` |
| Trust and assurance packet | `docs\venice\` |
| Genesis evidence | `docs\genesis_hash.md` |
| Compliance mapping | `docs\COMPLIANCE.md` |
| Regulatory reference | `docs\regulatory_compliance.md` |

---

## Evidence note

The current public evidence anchor remains the **v1.4 Genesis seal** published in `docs\genesis_hash.md`.

That evidence is relevant because it supports trust in the repository state being described, but it should not be overstated:

- it supports confidence in the published test log and associated hash
- it does not, by itself, prove a commercial rollout or finalized customer pricing program

---

## Conclusion

The strongest honest statement this repository supports today is:

**AUTARCH contains a visible settlement model with a $3,000 canonical license constant, a 67/30/3 pre-payoff split, and a 97/3 post-payoff state, all implemented in code and suitable for technical review.**

Anything beyond that should be framed as:

- business policy
- future packaging
- legal terms
- or operational rollout work still to be completed outside the repository.
