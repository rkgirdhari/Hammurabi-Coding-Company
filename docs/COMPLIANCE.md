# AUTARCH OS — Compliance Mapping

**Version:** 4.0.0
**Maintained by:** Hammurabi Coding Company

---

## Overview

AUTARCH OS is designed for deployment in regulated environments. This document maps
Constitution Articles to relevant regulatory frameworks.

---

## FDA 21 CFR Part 11 (Electronic Records)

| Requirement | AUTARCH Implementation | Status |
| --- | --- | --- |
| Audit trails | Genesis Merkle log (`genesis-log.json`) | ✓ Implemented |
| Electronic signatures | ML-DSA-65 + Ed25519 signing via `genesis sign` (NIST FIPS 204/RFC 8032) | ✓ Implemented |
| System access controls | Accordion-BE server-side auth (Article I.2) | ✓ Implemented |
| Record integrity | AES-256-GCM + Merkle verification | ✓ Implemented |
| Audit trail immutability | Merkle tree (tamper-evident) | ✓ Implemented |
| Computer-generated time stamps | `chrono::Utc::now()` in genesis entries | ✓ Implemented |

**Stub note:** Full 21 CFR Part 11 validation requires a validated system deployment
in a GxP environment. The stubs above provide the technical foundation.

---

## HIPAA (Health Information Privacy)

| Requirement | AUTARCH Implementation | Status |
| --- | --- | --- |
| No PHI in logs | Tracing to stdout only, no PII fields | ✓ Implemented |
| Encryption at rest | AES-256-GCM (Krypt.DB) | ✓ Implemented |
| Encryption in transit | TLS via reqwest (rustls-tls) | ✓ Implemented |
| Access control | Server-side Accordion-BE auth | ✓ Implemented |
| Audit controls | Merkle log + structured tracing | ✓ Implemented |
| Automatic logoff | ZeroTraceSession drops on process end | ✓ Implemented |

---

## SOX (Sarbanes-Oxley, Section 404)

| Requirement | AUTARCH Implementation | Status |
| --- | --- | --- |
| Access controls | Constitution Article I + Accordion-BE auth | ✓ Implemented |
| Audit trail | Genesis Merkle log | ✓ Implemented |
| Change management | Signed git tags + CHANGELOG.md | ✓ Implemented |
| Separation of duties | Manual release gate (`manual.yml`) | ✓ Implemented |

---

## GDPR

| Requirement | AUTARCH Implementation | Status |
| --- | --- | --- |
| Data minimization | Zero-Trace: no behavioral data collected | ✓ Implemented |
| Right to erasure | `ZeroTraceSession::wipe()` + DB vacuum | ✓ Implemented |
| No cross-border transfer | No third-party analytics | ✓ Implemented |
| Consent | No tracking without explicit consent | ✓ Implemented (by prohibition) |

---

## Compliance Stubs (Human Validation Required)

The following require environment-specific configuration before regulatory use:

```rust
// HIPAA — annotate PHI fields in schemas
// TODO: Human Validation Required
#[cfg(feature = "hipaa")]
#[derive(PHIField)]  // custom derive — not yet implemented
pub struct PatientData { ... }

// FDA 21 CFR Part 11 — validated system declaration
// TODO: Human Validation Required
pub const VALIDATED_SYSTEM: &str = env!("FDA_VALIDATION_ID", "Not set");

// SOX — segregation of duties enforcement
// TODO: Human Validation Required — integrate with corporate IAM
```
