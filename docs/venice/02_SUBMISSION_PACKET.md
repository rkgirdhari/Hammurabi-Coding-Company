# AUTARCH Sovereign - Trust and Assurance Dossier
## Evidence-first packet for regulated and sovereignty-sensitive evaluation

**Project:** AUTARCH Sovereign  
**Author:** R.K. Girdhari, Hammurabi Coding Company  
**Date:** 2026-04-30  
**Contact:** hcc@hammurabicodingcompany.com

---

## Table of Contents

1. [Trust Standard](#1-trust-standard)
2. [What Is Directly Provable From The Repository](#2-what-is-directly-provable-from-the-repository)
3. [How To Reproduce The Main Technical Evidence](#3-how-to-reproduce-the-main-technical-evidence)
4. [Internal Validation Already Documented](#4-internal-validation-already-documented)
5. [Security And Sovereignty Controls Visible In Code](#5-security-and-sovereignty-controls-visible-in-code)
6. [Regulatory and Sector Readiness](#6-regulatory-and-sector-readiness)
7. [Why This Matters For Legal, Healthcare, Government, Private Sector, And Individuals](#7-why-this-matters-for-legal-healthcare-government-private-sector-and-individuals)
8. [Trust Model For Future Hammurabi Software](#8-trust-model-for-future-hammurabi-software)
9. [Explicit Limitations And Human Validation Requirements](#9-explicit-limitations-and-human-validation-requirements)
10. [Conclusion](#10-conclusion)

---

## 1. Trust Standard

The correct trust target for a system like AUTARCH is not emotional certainty. It is **auditable technical confidence**.

This dossier therefore separates claims into four classes:

| Claim Class | Meaning |
|:---|:---|
| **Implemented** | Supported directly by repository code or committed documents |
| **Reproducible** | Can be independently re-run or rechecked from the repository |
| **Mapped** | Connected to a regulatory or policy framework in documentation |
| **Pending human validation** | Requires counsel, auditors, hardware, certification, or deployment review |

Any trustworthy review of Hammurabi Coding Company should keep those classes distinct.

### 1.1 Planned public domain split

The public-facing identity for this work is intended to separate product, corporate, and developer surfaces:

| Domain | Intended role |
|:---|:---|
| **`hammurabi.click`** | Product, pricing, licensing, customer support, updates, and industry-facing product communication |
| **`hammurabicodingcompany.com`** | Corporate mission, executive identity, investor materials, and business authority |
| **`code.creator`** | Developer-facing AUTARCH, technical documentation, and future integration surfaces |

This domain model is included here because trust depends not only on code, but also on a clear separation of product communication, business identity, and developer-facing materials.

---

## 2. What Is Directly Provable From The Repository

The following points are visible in repository materials and are suitable for direct inspection.

### 2.1 Constitutional operating model exists

`CONSTITUTION.md` declares the project's core operating rules, including:

- **Zero Cloud**
- **Zero Trace**
- **Zero Cost**
- mandatory `sovereignty.init()`
- Nine Gates enforcement
- explicit release and session rules

These are visible in `CONSTITUTION.md`.

### 2.2 Intent parsing exists

`ramgenie\src\intent\parser.rs` implements:

- deterministic local parsing
- an AI-assisted parsing mode
- RAM-only parse history
- schema-oriented structured output

This supports the claim that AUTARCH is designed to transform user intent into structured application flow.

### 2.3 Gated external connectivity exists

The repository documents and implements an explicit bridge posture in `autarch-core\src\sovereignty.rs`, where:

- `NetworkGuard::from_env()` is initialized
- `BridgeTierGate::from_env()` is initialized
- the session model describes isolation by default

This supports the claim that external connectivity is meant to be visible and policy-controlled.

### 2.4 CLI workflow exists

`autarch-ide\src\main.rs` exposes command surfaces for:

- `build`
- `recall`
- `pipeline`

This supports the claim that AUTARCH provides an inspectable, developer-facing workflow rather than a hidden runtime only.

### 2.5 Local security wipe and panic controls exist

`krypt-db\src\security_wipe.rs` contains:

- security file initialization and verification
- wipe state checking
- wipe execution
- panic lock behavior

This supports the claim that the project includes an explicit compromise-response mechanism rather than relying on informal operating assumptions.

### 2.6 Cryptographic and zero-trace positioning is documented

Visible repository materials include:

- `docs\genesis_hash.md`
- `audit_report.md`
- `docs\COMPLIANCE.md`
- `docs\regulatory_compliance.md`

These provide a documented trust surface for cryptographic evidence, internal audit posture, and compliance mapping.

---

## 3. How To Reproduce The Main Technical Evidence

The strongest current public proof artifact is the **v1.4 Genesis hash** described in `docs\genesis_hash.md`.

That document publishes:

- the source log: `docs/test-run-v1.4.log`
- the expected SHA3-256 hash
- the workspace test count

The published verification command is:

```powershell
$env:PATH = "C:\ProgramData\mingw64\mingw64\bin;" + $env:PATH
$env:CARGO_TARGET_DIR = "C:\autarch-target"
cd "D:\AUTARCH Sovereign"
cargo +stable-x86_64-pc-windows-gnu test --workspace 2>&1 | Tee-Object -FilePath "docs\test-run-v1.4.log"
python -c "import hashlib; data=open('docs/test-run-v1.4.log','rb').read(); print(hashlib.sha3_256(data).hexdigest().upper())"
```

### What this proves

If reproduced successfully under the stated conditions, it supports confidence that:

- the referenced test run occurred
- the published hash corresponds to the published log
- the repository is being treated as an evidence-bearing system rather than a pure narrative artifact

### What this does not prove

It does **not** by itself prove:

- legal compliance
- production readiness in every environment
- medical or governmental certification
- institutional deployment approval

That distinction is essential to credible trust.

---

## 4. Internal Validation Already Documented

The repository already contains internal validation material that contributes to trust.

### 4.1 Zero-Trace audit report

`audit_report.md` states:

- Nine Gates passed
- zero-trace score reported
- sovereignty status reported
- hardware and external validation gaps called out explicitly

Whether every statement in that report survives third-party review is a separate question, but its existence matters because it demonstrates a documented self-audit discipline.

### 4.2 Compliance mapping

`docs\COMPLIANCE.md` maps AUTARCH controls to:

- FDA 21 CFR Part 11
- HIPAA
- SOX
- GDPR

This is valuable as a **readiness map**, not as a substitute for certification.

### 4.3 Regulatory reference framework

`docs\regulatory_compliance.md` goes further and discusses:

- GDPR
- CCPA
- COPPA
- digital asset regulation questions
- DPA and notice templates
- action-required items for counsel review

That improves trust because it shows the project is not pretending legal review is unnecessary.

### 4.4 Roadmap transparency

`docs\ROADMAP.md` explicitly lists implemented areas, stubs, hardware blockers, and unresolved work. Trust increases when unfinished areas are named instead of hidden.

---

## 5. Security And Sovereignty Controls Visible In Code

The repository supports several strong trust signals for sovereignty-focused users.

### 5.1 Explicit constitutional law in public

Many systems hide their real operating rules in contracts or dashboards. AUTARCH exposes its intended operating rules in `CONSTITUTION.md`. Even where enforcement is incomplete, the governing model is visible and reviewable.

### 5.2 Zero-trace and no-telemetry defaults are expressed

Feature flags such as `zero-trace` and `no-telemetry` are present in crates such as `scos-kernel\Cargo.toml`. This does not prove absence of every issue, but it does show that anti-telemetry is treated as a first-class engineering concern.

### 5.3 Session lifecycle is explicit

`autarch-core\src\sovereignty.rs` defines a `SovereignSession`, wipe behavior on drop, network guard setup, and bridge gate setup. This supports the claim that session boundaries and root-of-trust behavior are not left to accidental runtime behavior.

### 5.4 Wipe behavior is explicit

`krypt-db\src\security_wipe.rs` provides concrete logic for:

- panic state checking
- security-file verification
- zeroization of in-memory secrets
- destruction of the security file

For high-sensitivity environments, visible incident-response code matters more than generic security language.

---

## 6. Regulatory and Sector Readiness

AUTARCH should be described as **designed for regulated and sovereignty-sensitive environments**, not as automatically approved for them.

### 6.1 Legal sector

AUTARCH is relevant to legal environments because the repo is oriented toward:

- local control
- minimized external transmission
- visible audit and integrity concepts
- explicit data-handling rules

That makes it technically aligned with the needs of confidentiality-sensitive legal workflows.

### 6.2 Healthcare

AUTARCH is relevant to healthcare because repository materials emphasize:

- encryption at rest
- audit trails
- controlled persistence
- zero-trace posture

However, **healthcare suitability is not the same as HIPAA certification**. Deployment architecture, administrative safeguards, organizational policy, and counsel review remain necessary.

### 6.3 Government

AUTARCH is relevant to government and public-sector contexts because it emphasizes:

- sovereignty
- inspectability
- local control
- explicit rules
- cryptographic integrity

However, government adoption would still require procurement review, security accreditation, and environment-specific validation.

### 6.4 Private sector

AUTARCH is relevant to private-sector buyers that want:

- reduced cloud dependency
- clearer data boundaries
- inspectable controls
- stronger local trust posture

This is especially relevant in industries where ordinary SaaS assumptions create legal, security, or reputational risk.

### 6.5 Individuals

AUTARCH is also relevant to individuals who want to regain sovereignty over their tools. For that audience, the key trust value is that the project is trying to move control, storage, and decision points closer to the user instead of further away.

---

## 7. Why This Matters For Legal, Healthcare, Government, Private Sector, And Individuals

Across all of these audiences, the core trust question is the same:

**Can this system be inspected closely enough that its operator does not have to depend on marketing claims alone?**

AUTARCH matters if the answer increasingly becomes yes.

For regulated or high-sensitivity users, trust grows when the system:

- minimizes hidden transmission
- publishes its rules
- maps its controls to recognizable frameworks
- provides reproducible technical evidence
- distinguishes implemented controls from pending human validation

That is the path to serious institutional credibility.

---

## 8. Trust Model For Future Hammurabi Software

If Hammurabi Coding Company intends to earn durable trust beyond AUTARCH, then future software should inherit the same assurance pattern:

1. **public constitutional or policy baseline**
2. **reproducible build or test evidence**
3. **clear trust boundaries**
4. **regulatory mapping where relevant**
5. **plainly documented limitations**
6. **external audit path**

This dossier therefore functions not only as a review of AUTARCH, but as a proposed **trust standard** for future Hammurabi-made software.

That standard is only credible if it remains stricter than marketing pressure.

---

## 9. Explicit Limitations And Human Validation Requirements

The following limits must be stated plainly.

### 9.1 Public repository evidence is necessary but not sufficient

A repository can demonstrate seriousness, transparency, and reproducibility. It cannot by itself replace:

- counsel
- formal certification
- procurement review
- external audit
- production deployment evidence

### 9.2 Compliance mapping is not compliance approval

`docs\COMPLIANCE.md` and `docs\regulatory_compliance.md` are valuable readiness materials, but they are not legal opinions or certification artifacts.

### 9.3 Hardware and environment gaps remain

`docs\ROADMAP.md` explicitly lists areas where hardware-backed or environment-specific validation is still pending, including real TPM, YubiKey, and certain deployment paths.

### 9.4 Internal audit is not external audit

`audit_report.md` contributes to trust, but trust becomes materially stronger only when outside reviewers can confirm or challenge the same claims independently.

### 9.5 Domain use requires domain governance

Legal, healthcare, and government use require sector-specific controls that extend beyond code:

- policies
- contracts
- operator training
- incident procedures
- retention rules
- procurement and oversight

This dossier should strengthen those reviews, not pretend to eliminate them.

---

## 10. Conclusion

The strongest honest claim this dossier can make is this:

AUTARCH Sovereign provides a **serious, inspectable, evidence-bearing foundation** for trust in R.K. Girdhari, Hammurabi Coding Company, and sovereignty-focused software development.

That trust is strongest where the claims are:

- visible
- reproducible
- mapped to concrete controls
- limited to what the evidence really supports

If Hammurabi Coding Company continues to hold future software to the same standard, then trust can accumulate on the basis that matters most in high-stakes industries:

**not belief without evidence, but confidence built from evidence that survives scrutiny.**
