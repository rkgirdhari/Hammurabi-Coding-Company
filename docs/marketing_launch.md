# AUTARCH Sovereign — Public Sites and Content Map
## Up-to-date domain and site-content guide tied to the current codebase

**Company:** Hammurabi Coding Company  
**Project:** AUTARCH Sovereign  
**Source of truth:** current repository state  
**Date:** 2026-04-30

---

## Purpose

This document replaces older launch-style marketing copy with a simpler and more defensible goal:

**define what each public site should say, sell, and support based on the software that actually exists in this repository today.**

It is intentionally narrower than a venture deck or growth plan. It focuses on:

- current working product surfaces
- public site roles
- customer-facing content structure
- industry-specific positioning that stays inside the evidence available in the repo

---

## The three public domains

| Domain | Role | Audience |
|---|---|---|
| **`hammurabi.click`** | Product and customer site | Buyers, operators, support users, update readers |
| **`hammurabicodingcompany.com`** | Corporate authority site | Business stakeholders, investors, partners, executive/corporate reviewers |
| **`code.creator`** | Developer-facing AUTARCH surface | Engineers, integrators, technical evaluators, future contributors |

This split is a **public routing model**. It does not imply all site infrastructure is already deployed from this repository.

---

## What the codebase supports today

The public sites should stay anchored to the working surfaces visible in the repo.

| Surface | Crate / location | Customer-facing description |
|---|---|---|
| **AUTARCH CLI** | `autarch-ide` | Intent-to-application command-line workflow with `build`, `recall`, and `pipeline` surfaces |
| **AUTARCH GUI shell** | `origami-fe` | Native/WASM GUI shell built around the same sovereign pipeline |
| **Validation engine** | `crucible` | Nine Gates validation before trust or release |
| **Artifact provenance** | `genesis` | Signed, hash-anchored artifact and test evidence flows |
| **Encrypted local store** | `krypt-db` | AES-256-GCM protected local persistence and wipe controls |
| **Backend service** | `accordion-be` | Axum-based backend surface for server-appropriate AUTARCH flows |
| **Sovereign shell** | `s-shell` | REPL / terminal workflow under stricter session rules |
| **Trust materials** | `docs\venice\`, `docs\COMPLIANCE.md`, `docs\regulatory_compliance.md`, `docs\genesis_hash.md` | Assurance, compliance mapping, and reproducibility materials |

---

## `hammurabi.click` — product and customer site

### What belongs here

`hammurabi.click` should be the place customers go for:

- product overview
- product pages
- pricing
- licensing
- support
- release notes
- product updates
- trust and assurance entry points

### Recommended information architecture

```text
/
├─ /autarch
├─ /pricing
├─ /licensing
├─ /support
├─ /updates
├─ /trust
├─ /download
├─ /industries
│  ├─ /legal
│  ├─ /healthcare
│  ├─ /government
│  ├─ /private-sector
│  └─ /individual
└─ /contact
```

### What each core page should say

#### `/autarch`

Describe AUTARCH as:

- a local-first creation station
- an intent-to-application workflow
- a system with visible validation and provenance
- a tool with optional external model bridges rather than default cloud dependence

This page should reference the actual repo-backed surfaces:

- `autarch-ide`
- `origami-fe`
- `crucible`
- `genesis`
- `krypt-db`
- `accordion-be`
- `s-shell`

#### `/pricing`

This page should reference `docs\pricing_infrastructure.md` carefully and distinguish:

- **published commercial pricing**
- **source-available repository license**
- **support / deployment / institutional packages**

It should not claim a commercial pricing model is active unless the company is ready to honor it operationally.

#### `/licensing`

This page should clearly separate:

1. **repository source license** — currently `Apache License 2.0`
2. **commercial support / deployment terms** — if offered later
3. **trust / compliance materials** — which do not change the source code license by themselves

#### `/support`

This page should provide:

- support channels
- FAQ links
- troubleshooting entry points
- known limitations
- how to report issues

It should link directly into:

- `docs\KB\faq.md`
- `docs\KB\troubleshooting.md`
- `docs\venice\README.md`

#### `/updates`

This page should communicate:

- release notes
- major documentation updates
- new trust evidence or audit milestones
- product surface changes

It should never outrun the actual repo state.

#### `/trust`

This should be the customer-facing doorway into:

- `docs\venice\`
- `docs\genesis_hash.md`
- `docs\COMPLIANCE.md`
- `docs\regulatory_compliance.md`

This page should explain the difference between:

- code-backed evidence
- internal validation
- compliance mapping
- pending outside review

---

## Industry pages for `hammurabi.click`

These pages should be written as **fit and relevance pages**, not as automatic approval claims.

### `/industries/legal`

Allowed claims:

- local control matters for confidentiality-sensitive work
- visible rules and controlled persistence are relevant to legal operators
- trust and assurance materials are available for review

Avoid:

- “legal approved”
- “bar-certified”
- any claim of automatic suitability for client matter handling

### `/industries/healthcare`

Allowed claims:

- encryption at rest
- local-first design
- audit and trust materials
- compliance mapping references for HIPAA-style review

Avoid:

- “HIPAA certified”
- “ready for PHI by default”
- clinical or medical device claims without validation

### `/industries/government`

Allowed claims:

- inspectability
- sovereignty-oriented architecture
- local control and explicit rules
- trust packet and reproducibility materials

Avoid:

- “government approved”
- “FedRAMP equivalent”
- accreditation claims not backed by an actual authority

### `/industries/private-sector`

Allowed claims:

- reduced cloud dependency
- visible validation
- documented trust model
- adaptable surfaces for internal engineering environments

### `/industries/individual`

Allowed claims:

- local-first computing
- explicit rules
- readable trust materials
- optional external model connectivity instead of silent dependency

This page should speak to independent adults who want more control over their tools.

---

## `hammurabicodingcompany.com` — corporate authority site

### What belongs here

This site should carry:

- company mission
- executive identity
- investor materials
- governance
- trust philosophy
- corporate contact

### Recommended information architecture

```text
/
├─ /about
├─ /mission
├─ /leadership
├─ /governance
├─ /investors
├─ /trust
├─ /compliance
├─ /contact
└─ /news
```

### What should not live here

Do not make `.com` the place for:

- day-to-day customer support
- product release notes
- routine pricing changes
- onboarding and help flows

That belongs on `.click`.

---

## `code.creator` — developer-facing site

### What belongs here

`code.creator` should host the technical AUTARCH surface:

- getting started
- CLI docs
- architecture references
- integration references
- future API and developer tooling

### Recommended information architecture

```text
/
├─ /docs
├─ /cli
├─ /architecture
├─ /validation
├─ /trust
├─ /integrations
└─ /download
```

### Content anchors from this repo

- `README.md`
- `docs\ARCHITECTURE.md`
- `docs\deployment_config.md`
- `docs\genesis_hash.md`
- `docs\venice\`

This site should be the most technical of the three.

---

## Copy rules across all three domains

### Use language tied to evidence

Prefer:

- “implemented in the repository”
- “designed for”
- “mapped to”
- “supported by current code”
- “requires external review”

Avoid:

- “certified” unless a real certifier issued it
- “approved” unless an authority approved it
- “production-ready” unless backed by actual production evidence
- “complete faith” or “no doubt”

### Keep the trust boundary visible

Every public site should preserve the distinction between:

- repository-visible implementation
- internal validation
- compliance mapping
- external audit and legal review

---

## Immediate content publishing order

1. **`hammurabi.click/autarch`** — product overview based on current working surfaces
2. **`hammurabi.click/trust`** — link into the trust and assurance packet
3. **`hammurabi.click/support`** — FAQ, troubleshooting, contact, limitations
4. **`hammurabicodingcompany.com/about`** — company and mission
5. **`hammurabicodingcompany.com/investors`** — corporate-only investor material
6. **`code.creator/docs`** — developer-facing docs and architecture

---

## Current doc alignment notes

As of this revision:

- `README.md` reflects the three-domain public routing model
- `docs\venice\` functions as the trust and assurance packet
- this document functions as the public-site content map

If a future site page conflicts with the current repo state, the site copy should be corrected rather than stretching the code to match the marketing.
