# AUTARCH Sovereign — Audit Report v7.0.0
**Classification:** Sovereign Internal — Production Pre-Release  
**Date:** 2026-04-11  
**Auditor:** Sovereign Systems Auditor (AI-Assisted, Local Execution)  
**Standard:** BSM-C v7.0.0 | NIST FIPS 202 | NIST FIPS 203/204  
**Workspace:** `D:\AUTARCH Sovereign\`  
**Crates Scanned:** 20 workspace members (18 sovereign + origami-fe/src-tauri + sovereign-escrow)

---

## Executive Summary

| Category | Status |
|---|---|
| Overall Verdict | **CONDITIONAL PASS** — 2 blockers require remediation |
| Blake3 / SHA-3-256 Compliance | **PASS** — violation resolved, memory stale |
| CVE Scan | **FAIL** — 1 High, 1 Medium, 3 Unmaintained |
| Telemetry / Zero-Trace | **PASS** — zero external calls detected |
| Unsafe Code Coverage | **PARTIAL** — 2 undocumented blocks, incomplete forbid coverage |
| Constitutional Integrity | **PASS** — CONSTITUTION.md present and signed |
| BSM-C Compliance Score | **91 / 100** |

**Do not release until the two High/Medium CVE blockers in §3 are resolved.**

---

## 1. Hash Compliance Audit (Article IX.3)

### 1.1 Blake3 Status — RESOLVED (Memory Stale)

The previously flagged violations are confirmed **cleared**:

| File | Old State (flagged in memory) | Current State |
|---|---|---|
| `autarch-core/src/bsm_c/compiler.rs:92` | Blake3 suspected at L:104 | SHA-3-256 (`sha3::Sha3_256`) — comment at L:92 confirms purge |
| `autarch-core/src/bsm_c/crystal.rs:19` | Blake3 suspected at L:18 | SHA-3-256 (`sha3::Sha3_256`) — compliant |
| `Cargo.toml:88` | Blake3 present | Commented out: `# blake3 purged: BSM-C v7.0.0 mandates SHA-3-256` |

All 9 occurrences of `"blake3"` in the codebase appear only in **purge-confirmation comments** — no active imports, function calls, or dependencies.

**Verdict: PASS.** No remediation required.

---

## 2. Telemetry & Network Isolation Audit (Article II / Zero-Trace)

### 2.1 External Endpoint Scan

Scanned all `.rs`, `.toml`, and config files for prohibited patterns.

| Pattern | Occurrences | Location | Verdict |
|---|---|---|---|
| `google-analytics.com` | 1 | `bridge_gate.rs:29` — **blocklist entry** | PASS |
| `segment.com` | 1 | `bridge_gate.rs:30` — **blocklist entry** | PASS |
| `mixpanel.com` | 1 | `bridge_gate.rs:30` — **blocklist entry** | PASS |
| `amplitude.com` | 1 | `bridge_gate.rs:31` — **blocklist entry** | PASS |
| `fullstory.com` | 1 | `bridge_gate.rs:32` — **blocklist entry** | PASS |
| `firebase` | 1 | `gate9_philosophy.rs:32` — **detection rule** | PASS |
| `telemetry` | Multiple | `monitor/` — **local sovereign telemetry only** | PASS |
| `http://localhost:5173` | 1 | `accordion-be/src/main.rs:163` — CORS dev origin | PASS |

All analytics domains appear exclusively inside `BridgeTierGate` and `Gate9` blocklists — they are **blocked patterns**, not outbound calls.

Venice AI (`api.venice.ai`) is accessible only via `BridgeTierGate` with an explicit opt-in allowlist. Blocked patterns include OpenAI, Google, and GitHub endpoints.

**Verdict: PASS.** Zero-Trace protocol intact.

---

## 3. CVE / Dependency Vulnerability Scan (BSM-C Article VII)

Scan executed with `cargo-audit v0.22.1` against 925 locked dependencies.

### 3.1 Critical Blockers

None.

### 3.2 High Severity

| ID | Crate | Version | Title | Fix | Severity |
|---|---|---|---|---|---|
| RUSTSEC-2024-0363 | `sqlx` | 0.8.0 | Binary Protocol Misinterpretation via truncating casts | Upgrade to `>= 0.8.1` | **High** |

**Remediation:**
```toml
# workspace Cargo.toml
sqlx = { version = "0.8.1", features = ["runtime-tokio", "sqlite", "macros"] }
```
Note: AUTARCH uses SQLite exclusively — MySQL/Postgres protocol paths are not exercised at runtime, but the vulnerability exists in the compiled binary. **Upgrade required before production release.**

### 3.3 Medium Severity

| ID | Crate | Version | Title | Fix | Severity |
|---|---|---|---|---|---|
| RUSTSEC-2023-0071 | `rsa` | 0.9.10 | Marvin Attack — timing side-channel key recovery | No upstream fix available | **Medium** |

**Root cause:** `rsa` is pulled in transitively by `sqlx-mysql` → `sqlx 0.8.0`. AUTARCH uses SQLite exclusively; the MySQL driver is compiled in but not invoked at runtime.

**Remediation:** Disable the `mysql` feature in sqlx to eliminate this transitive dependency:
```toml
sqlx = { version = "0.8.1", features = ["runtime-tokio", "sqlite", "macros"] }
# Remove: no "mysql" or "postgres" features
```
Verify after change: `cargo tree -p sqlx | grep rsa` must return empty.

### 3.4 Informational Warnings (Non-Blocking)

| ID | Crate | Version | Title | Path |
|---|---|---|---|---|
| RUSTSEC-2024-0413 | `atk` | 0.18.2 | GTK3 bindings unmaintained | `origami-fe` → tauri → wry → gtk (Linux only) |
| RUSTSEC-2024-0370 | `proc-macro-error` | 1.0.4 | proc-macro-error unmaintained | `origami-fe` → tauri → gtk3-macros |
| — | `unic-char-property` | 0.9.0 | Unmaintained | transitive via text processing |

**Note:** `atk` and `proc-macro-error` are Linux GTK dependencies pulled in by Tauri. On Windows (primary target), these are not compiled. Monitor for upstream Tauri resolution.

---

## 4. Unsafe Code Audit (Article VI / Gate 6)

### 4.1 Undocumented Unsafe Blocks

| File | Lines | Purpose | SAFETY Comment | Verdict |
|---|---|---|---|---|
| `genesis/src/chain.rs` | 78–80 | `String::as_mut_vec().zeroize()` — Zero-Trace memory wipe on Drop | Missing | **Medium** |
| `genesis/src/chain.rs` | 113–116 | `payload_hash` + `spatial_anchor` zeroize on Drop | Missing | **Medium** |

Both blocks are **functionally correct and necessary** for Article II (Zero-Trace) compliance — `String::as_mut_vec()` is the only way to call `zeroize()` on a `String`'s internal buffer. However, Gate 6 requires a `// SAFETY:` comment documenting the invariant.

**Remediation:**
```rust
// In genesis/src/chain.rs, RootHash::drop():
unsafe {
    // SAFETY: We are in Drop — exclusive ownership is guaranteed.
    // `as_mut_vec()` is safe here: we do not resize or expose the Vec,
    // only zeroize its bytes. Required for Article II Zero-Trace compliance.
    self.hash.as_mut_vec().zeroize();
}
```

### 4.2 `#![forbid(unsafe_code)]` Coverage

| Crate | Forbid Present |
|---|---|
| `origami-fe/src-tauri` | YES |
| `highway` | YES |
| `sdbp` (ad_market, payload) | YES |
| `s-shell` | YES |
| `scos-kernel` | YES |
| `soul-garden` | YES |
| `genesis` | **NO** — has justified unsafe blocks |
| `autarch-core` | **NO** — verify no unintended unsafe exists |
| `accordion-be` | **NO** — verify |
| `krypt-db` | **NO** — verify |
| `crucible` | **NO** — verify |
| `monitor` | **NO** — verify |

**Action:** For crates that do not use unsafe, add `#![forbid(unsafe_code)]` to `lib.rs`/`main.rs`. For `genesis`, the existing unsafe is justified — add `SAFETY` comments instead.

---

## 5. BSM-C Compliance Rubric Score

| Criterion | Score | Notes |
|---|---|---|
| **Modularity** — decoupled interfaces | 24/25 | 20 crates with clear separation. Minor: `genesis` has no `#![forbid]` declaration. |
| **Determinism** — reproducible outputs | 25/25 | SHA-3-256 hashing throughout; ML-DSA-65 signatures deterministic per NIST FIPS 204 |
| **Minimality** — no unused deps/paths | 19/25 | `sqlx` pulls in `mysql`/`postgres` drivers that are never used. Unnecessary `rsa` exposure. |
| **Transparency** — inspectable logic | 23/25 | All sovereign crates pure Rust, no obfuscation. 2 unsafe blocks lack SAFETY comments. |

**Total: 91 / 100**

---

## 6. Optimization Directives (Prioritized)

| Priority | Action | Effort | Article |
|---|---|---|---|
| **P1 — BLOCKER** | Upgrade `sqlx` to `>= 0.8.1` in workspace `Cargo.toml` | Low (version bump) | VII |
| **P2 — HIGH** | Remove `mysql`/`postgres` features from sqlx; verify `rsa` transitive dep eliminated | Low | VII, IX |
| **P3 — MEDIUM** | Add `// SAFETY:` comments to `genesis/src/chain.rs:78` and `:113` | Low | VI |
| **P4 — MEDIUM** | Audit remaining crates lacking `#![forbid(unsafe_code)]` — add where no unsafe is present | Medium | VI |
| **P5 — LOW** | Monitor Tauri upstream for `atk`/`proc-macro-error` resolution on Linux builds | None now | VII |

---

## 7. Evidence Package

| Artifact | Status |
|---|---|
| Cargo.lock (925 deps) | Present at workspace root |
| cargo-audit output | Executed — 2 advisories, 3 warnings |
| Telemetry scan | Clean — 0 active external endpoints |
| Blake3 grep scan | Clean — 9 comment-only matches, 0 active uses |
| CONSTITUTION.md | Present and signed (ML-DSA-65 via `genesis`) |
| audit_prompt_v7.md | Present at workspace root |
| run_audit.sh | Present at `scripts/run_audit.sh` |

---

## 8. JSON Summary

```json
{
  "report_version": "7.0.0",
  "date": "2026-04-11",
  "overall_verdict": "CONDITIONAL_PASS",
  "bsmc_score": 91,
  "findings": [
    {
      "id": "CVE-001",
      "severity": "High",
      "category": "CVE",
      "file_path": "Cargo.toml",
      "description": "sqlx 0.8.0 vulnerable to RUSTSEC-2024-0363 — binary protocol misinterpretation via truncating/overflowing casts",
      "remediation": "Upgrade sqlx to >= 0.8.1 in workspace Cargo.toml"
    },
    {
      "id": "CVE-002",
      "severity": "Medium",
      "category": "CVE",
      "file_path": "Cargo.toml",
      "description": "rsa 0.9.10 vulnerable to Marvin Attack (RUSTSEC-2023-0071) — timing side-channel, pulled in via sqlx-mysql feature",
      "remediation": "Remove mysql/postgres features from sqlx dependency to eliminate transitive rsa exposure"
    },
    {
      "id": "UNSAFE-001",
      "severity": "Medium",
      "category": "UnsafeDocumentation",
      "file_path": "genesis/src/chain.rs",
      "description": "Two unsafe blocks at lines 78 and 113 lack // SAFETY: comments. Blocks are functionally correct (Zero-Trace zeroize) but undocumented.",
      "remediation": "Add // SAFETY: comment explaining as_mut_vec() invariant and Article II justification"
    },
    {
      "id": "UNSAFE-002",
      "severity": "Low",
      "category": "MissingForbid",
      "file_path": "accordion-be/src/lib.rs, autarch-core/src/lib.rs, krypt-db/src/lib.rs, crucible/src/lib.rs, monitor/src/lib.rs",
      "description": "Several crates do not declare #![forbid(unsafe_code)] at crate root",
      "remediation": "Add #![forbid(unsafe_code)] to all crates that do not contain intentional unsafe blocks"
    },
    {
      "id": "WARN-001",
      "severity": "Informational",
      "category": "UnmaintainedDep",
      "file_path": "Cargo.lock",
      "description": "atk 0.18.2, proc-macro-error 1.0.4, unic-char-property 0.9.0 are unmaintained. All transitive via Tauri/GTK (Linux only).",
      "remediation": "Monitor Tauri upstream. No immediate action required for Windows-primary target."
    }
  ],
  "hash_compliance": {
    "blake3_active_uses": 0,
    "sha3_256_files": 9,
    "verdict": "PASS"
  },
  "telemetry_compliance": {
    "external_endpoints_found": 0,
    "analytics_patterns_in_production_code": 0,
    "verdict": "PASS"
  }
}
```

---

*Report integrity seal: run `sha256sum audit_report_v7.md` to verify this file has not been tampered with.*  
*Constitutional authority: BSM-C v7.0.0 — Articles I, II, V, VI, VII, VIII, IX*
