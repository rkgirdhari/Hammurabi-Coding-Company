# AUTARCH Sovereign — Security Hardening Guide

**Classification:** Internal — Sovereign Operator Eyes Only  
**Version:** BSM-C v7.0.0  
**Document Revision:** 1.0.0  
**Last Updated:** 2025-07-24  

---

> *"The machine is the perimeter. The perimeter is absolute."*  
> — AUTARCH Sovereign Security Charter, Article I

---

## Table of Contents

1. [Threat Model](#1-threat-model)  
2. [Nine Gates Protocol](#2-nine-gates-protocol)  
3. [Panic Protocol — Orange Alert](#3-panic-protocol--orange-alert)  
4. [Krypt.DB Hardening](#4-kryptdb-hardening)  
5. [Post-Quantum Security — ML-DSA-65](#5-post-quantum-security--ml-dsa-65)  
6. [Zero-Trace Enforcement — Article IV](#6-zero-trace-enforcement--article-iv)  
7. [ARBITER Code Sovereignty Scan](#7-arbiter-code-sovereignty-scan)  
8. [Rate Limiting & Input Validation](#8-rate-limiting--input-validation)  
9. [Network Security](#9-network-security)  
10. [Incident Response](#10-incident-response)  
11. [Forbidden Patterns Checklist](#11-forbidden-patterns-checklist)  

---

## 1. Threat Model

AUTARCH Sovereign is explicitly engineered against the following adversary classes. All security architecture decisions flow from this threat model.

### 1.1 Adversary Classes

| Threat Class | Description | Primary Attack Vector | AUTARCH Countermeasure |
|---|---|---|---|
| **Cloud Extraction** | Any attempt to exfiltrate data to remote infrastructure — intentional or via dependency | Network egress, telemetry libraries, cloud SDKs | Zero-cloud architecture; ARBITER scan; TERMINUS forbidden-pattern gate |
| **Forensic Artifact Recovery** | Post-session recovery of agent activity, query history, or credential remnants from disk | Swap files, OS temp dirs, SQLite WAL files, crash dumps | Article IV Zero-Trace; ephemeral-only state; RAM wipe on Panic |
| **Surveillance Capitalism** | Embedded analytics, fingerprinting, or behavioral telemetry in third-party crates | Transitive dependency injection via `localStorage`, `analytics.*`, `sentry`, etc. | ARBITER extractive-pattern scoring; forbidden crate manifest |
| **Rogue Process Injection** | Unauthorized code execution within the AUTARCH process space — malicious agents, DLL injection, supply-chain compromise | Dynamic linking, unsafe Rust FFI, arbitrary plugin execution | Gate 5 integrity check; `#![forbid(unsafe_code)]` by policy; agent identity seals |
| **Credential Interception** | Capture of vault passwords, SovereignToken signing keys, or Venice API credentials in transit or at rest | Plaintext logging, memory scraping, swap exposure | AES-256-GCM at-rest; RAM wipe; no credential logging |
| **Agent Identity Spoofing** | Forged or replayed SovereignToken claims to impersonate authorized agents | Token replay, weak signing, cross-session credential reuse | ML-DSA-65 signing; SHA3-256 seals; session-scoped token rejection |
| **Dependency Poisoning** | Malicious or compromised crate introduced via `Cargo.lock` update | Supply-chain attack on crates.io | Cargo lock pinning; TERMINUS scan; no `*` version wildcards |
| **SQL Injection / Database Escape** | Exploitation of a SQL interface to exfiltrate or corrupt the ledger | SQL client libraries in dependency tree | Article VII vault-only policy; Gate 9 SQL connection trigger |

### 1.2 Non-Adversary Assumptions

AUTARCH does **not** currently defend against:

- Full physical hardware compromise (e.g., cold-boot RAM extraction after a powered-on session)
- Operator-level OS rootkits installed prior to first run
- Hardware key-loggers capturing vault passwords at entry time

These are accepted residual risks. The Panic Protocol mitigates hardware-level exposure post-compromise detection.

---

## 2. Nine Gates Protocol

The Nine Gates Protocol is the core security enforcement stack. Gates execute in sequence during startup, session transition, and on-demand audit. A failure at any gate halts execution and may escalate to Orange Alert.

### 2.1 Gate Definitions

| Gate | Name | Trigger | Check Performed | Failure Action |
|---|---|---|---|---|
| **Gate 1** | Identity Seal Verification | Session start, agent registration | Validates SHA3-256 identity seal against agent manifest; rejects any seal with hash mismatch | Session rejected; agent quarantined |
| **Gate 2** | Vault Integrity Check | Startup, pre-transaction | Verifies Krypt.DB sled ring is accessible; confirms AES-256-GCM tree checksums are intact | Vault locked; write operations suspended |
| **Gate 3** | Dependency Sovereignty Audit | Build time, CI pipeline | TERMINUS scans `Cargo.lock` and `Cargo.toml` for forbidden dependencies | Build aborted; violation report generated |
| **Gate 4** | Source Extractive Scan | Pre-commit, build time | ARBITER scans modified source files for extractive identifiers (see §7) | Commit blocked; score logged |
| **Gate 5** | Process Integrity Assertion | Runtime, periodic | Confirms no unexpected dynamic libraries loaded; validates binary checksum if available | Process halted; Orange Alert candidate |
| **Gate 6** | Ledger Merkle Validation | Before every settlement | SHA3-256 Merkle root of ledger entries re-derived and compared to stored root | Settlement blocked; ledger frozen |
| **Gate 7** | SovereignToken Expiry Enforcement | Every agent invocation | Validates token is within session scope; rejects cross-session token reuse | Invocation rejected; token revoked |
| **Gate 8** | Zero-Trace Compliance Check | Session teardown | Confirms no plaintext ephemeral state persisted to disk; clears in-memory buffers | Warning logged locally to Merkle audit trail |
| **Gate 9** | SQL Connection Prohibition | Runtime, code path entry | TERMINUS detects any live SQL connection attempt or SQL client initialization | **Immediate process termination; Orange Alert triggered** |

### 2.2 Gate Sequencing

```
Session Start
     │
  [Gate 1] Identity Seal ──FAIL──► Quarantine
     │PASS
  [Gate 2] Vault Integrity ──FAIL──► Lock Vault
     │PASS
  [Gate 5] Process Integrity ──FAIL──► Orange Alert
     │PASS
  Normal Operation
     │
  [Gate 7] (per invocation) ──FAIL──► Reject + Revoke
  [Gate 6] (per settlement) ──FAIL──► Block Settlement
     │
  Session Teardown
     │
  [Gate 8] Zero-Trace ──FAIL──► Local Audit Warning
```

Build-time gates (Gate 3, Gate 4) run outside the process lifecycle and block artifact production.

### 2.3 Gate Audit Trail

Every gate execution — pass or fail — is recorded to the local Merkle-hashed audit trail (Article IV). Records include:

- Gate number and name
- Timestamp (monotonic, not wall clock to prevent replay correlation)
- Result (`PASS` / `FAIL`)
- Truncated context hash (no raw data)

Audit records **never leave the machine.**

---

## 3. Panic Protocol — Orange Alert

The Orange Alert is the last-resort security response. It is not a graceful shutdown — it is a destructive countermeasure.

### 3.1 Trigger Conditions

Orange Alert is triggered automatically by any of the following:

| Trigger | Source | Rationale |
|---|---|---|
| Gate 9 Failure (SQL connection detected) | TERMINUS runtime hook | SQL in AUTARCH indicates a compromised dependency or injected code |
| Gate 5 Failure (process integrity violation) | Runtime integrity monitor | Unauthorized code in process space |
| `is_panic_active()` returns `true` on vault access | Krypt.DB internal check | Vault-level tamper detection |
| Manual operator invocation | Operator hotkey / CLI flag | Deliberate emergency wipe |
| Consecutive Gate 1 failures exceeding threshold | Identity gate monitor | Brute-force agent identity spoofing |

### 3.2 Orange Alert Sequence

```
ORANGE ALERT TRIGGERED
        │
Step 1: Settlement Lock
        │  All pending SDBP auction bids and settlement operations are
        │  atomically cancelled. No partial settlement persists.
        │
Step 2: Agent Token Revocation
        │  All active SovereignTokens are invalidated in memory.
        │  Token registry zeroed.
        │
Step 3: Ephemeral RAM Wipe
        │  All heap allocations tagged as sensitive (vault keys, agent
        │  payloads, CIPHER nonces, query context) are overwritten with
        │  zeros, then random bytes, then zeros (3-pass).
        │
Step 4: Krypt.DB Write Lock
        │  Sled ring transitions to read-only. No further writes permitted
        │  until operator re-authenticates with vault password.
        │
Step 5: Vault Key Zeroing
        │  In-memory AES-256-GCM key material is overwritten.
        │  Vault is inaccessible until cold re-derivation from passphrase.
        │
Step 6: Process Termination
           AUTARCH process exits with status code 137 (SIGKILL equivalent).
           No crash dump written.
```

### 3.3 Settlement Lock Mechanism

When Orange Alert fires, settlement lock works as follows:

- All in-flight SDBP auction rounds are marked `CANCELLED` in the local ledger before vault write-lock
- The cancellation record is Merkle-appended to the audit trail with the `PANIC` flag
- No SovereignToken can authorize a settlement until the operator re-derives vault access and explicitly clears the panic state
- Clearing panic state requires vault password re-entry and a new Gate 1–5 full pass

### 3.4 Post-Alert Recovery

After a Panic Protocol execution:

1. **Do not restart AUTARCH on a machine you do not trust.** The panic may have been triggered by hardware/OS compromise.
2. Boot from a clean, verified OS image before re-running AUTARCH.
3. Re-derive vault from passphrase — all in-memory key material was wiped.
4. Review the local Merkle audit trail for the triggering event.
5. Rotate all SovereignToken signing keypairs (see §5.4).
6. If Gate 9 triggered the panic, identify and remove the offending crate before rebuilding.

---

## 4. Krypt.DB Hardening

Krypt.DB is the exclusive persistent storage layer. It wraps the Sled embedded database with per-tree AES-256-GCM encryption. No other storage mechanism is permitted (Article VII).

### 4.1 AES-256-GCM Configuration

| Parameter | Value | Notes |
|---|---|---|
| Algorithm | AES-256-GCM | NIST SP 800-38D compliant |
| Key size | 256 bits | Derived via Argon2id from vault passphrase |
| Nonce size | 96 bits (12 bytes) | Per-record unique; never reused |
| Authentication Tag | 128 bits | Stored inline with ciphertext |
| Nonce Generation | CSPRNG (OS entropy) | `getrandom` crate; no counter-based nonces |
| Key Scope | Per-tree | Each Sled tree has its own AES-256-GCM key |
| Key Derivation | Argon2id | `m=65536, t=3, p=4`; salt stored in vault header |

**Nonce reuse is a catastrophic failure.** The per-record CSPRNG nonce policy is non-negotiable. Never implement counter-based nonces in Krypt.DB.

### 4.2 Vault Password Policy

| Requirement | Minimum Standard |
|---|---|
| Length | ≥ 20 characters |
| Character classes | Upper, lower, digit, symbol — all required |
| Entropy | ≥ 80 bits estimated |
| Storage | Never stored anywhere — derived at runtime only |
| Transmission | Never transmitted — local derivation only |
| Change frequency | Rotate after any suspected compromise; no maximum age enforced |

### 4.3 Tree Isolation

Each Sled tree in the ring stores a logically isolated data domain. Trees are:

- **Separately keyed** — compromise of one tree's key does not expose others
- **Separately checksummed** — Gate 2 validates each tree independently
- **Not cross-queryable** — no join operations; no shared cursors across trees

| Tree Name | Contents | Access Control |
|---|---|---|
| `agent_registry` | SovereignToken metadata, identity seals | Gate 1 enforced |
| `ledger` | SDBP auction records, settlement history | Gate 6 Merkle-validated |
| `audit_trail` | Gate execution records, Merkle root chain | Append-only; no delete |
| `session_state` | Ephemeral runtime state (cleared on exit) | Gate 8 enforced |
| `vault_meta` | Argon2id salt, version header | Read-only post-derivation |

### 4.4 `is_panic_active()` Integration

Every Krypt.DB write path must call `is_panic_active()` before executing. This check:

1. Reads the panic flag from a memory-mapped atomic (not from disk)
2. Returns `true` immediately if the flag is set
3. If `true`, the calling code must abort the write and propagate the panic

```rust
// Required pattern for every Krypt.DB write operation
fn write_record(tree: &Tree, key: &[u8], value: &[u8]) -> Result<(), VaultError> {
    if is_panic_active() {
        return Err(VaultError::PanicActive);
    }
    // ... encryption + write
}
```

Any write path that bypasses `is_panic_active()` is a security defect.

### 4.5 Forbidden Krypt.DB Patterns

- ❌ Reusing a nonce across any two records in the same tree
- ❌ Storing the vault password or derived key in plaintext anywhere
- ❌ Opening a tree without providing the tree-specific AES key
- ❌ Exposing raw Sled `Db` or `Tree` handles outside the `krypt_db` module
- ❌ Implementing a "debug mode" that disables encryption

---

## 5. Post-Quantum Security — ML-DSA-65

AUTARCH uses ML-DSA-65 (Module Lattice Digital Signature Algorithm, NIST FIPS 204) for all SovereignToken signing. This provides security against both classical and quantum adversaries.

### 5.1 Why ML-DSA-65

| Property | ML-DSA-65 Value |
|---|---|
| Security Level | NIST Level 3 (equivalent to AES-192) |
| Public Key Size | 1,952 bytes |
| Signature Size | 3,293 bytes |
| Quantum Resistance | Yes — lattice-based; not broken by Shor's algorithm |
| Classical Security | ~128 bits against best known attacks |

Ed25519 and RSA are **not used** for identity signing. They are forbidden by Article V of the Security Charter.

### 5.2 Key Generation

```
Key Generation Requirements:
  - Source: OS CSPRNG only (getrandom)
  - Generation: At agent registration time, never pre-generated
  - Storage: Private key encrypted with AES-256-GCM in agent_registry tree
  - Export: Private key never leaves Krypt.DB in plaintext
  - Backup: Operator is responsible for vault backup (not AUTARCH's concern)
```

### 5.3 SovereignToken Lifecycle

```
Agent Registration
        │
  [ML-DSA-65 keypair generated]
        │
  [Public key + agent metadata → SHA3-256 identity seal]
        │
  [Identity seal stored in agent_registry tree]
        │
  [Private key stored encrypted in agent_registry tree]
        │
Session Invocation
        │
  [Gate 1: seal verified against stored hash]
        │
  [Gate 7: token session scope validated]
        │
  [CIPHER encrypts payload with per-invocation AES-256-GCM nonce]
        │
  [Agent signs payload with ML-DSA-65 private key]
        │
  [Recipient verifies signature with public key from sealed registry]
        │
Session End / Orange Alert
        │
  [Token invalidated; private key zeroed from memory]
```

### 5.4 Cross-Session Rejection Proof

A SovereignToken is **session-scoped**. It cannot be reused across sessions. Enforcement:

1. Each token is bound to a `session_id` (a CSPRNG-generated 256-bit value created at session start)
2. Gate 7 compares the token's embedded `session_id` against the current session's `session_id`
3. Mismatch → immediate rejection, token revoked from registry
4. The `session_id` is **never persisted** — it exists only in RAM for the duration of the session

This means a captured token from session N is cryptographically useless in session N+1.

### 5.5 Key Rotation

Rotate ML-DSA-65 keypairs:

- After any Orange Alert event
- After suspected vault password compromise
- When decommissioning an agent identity
- At operator discretion (no maximum key age, but annual rotation is recommended)

Rotation procedure: re-register the agent (generates new keypair), revoke the old identity seal, Merkle-append the rotation event to the audit trail.

---

## 6. Zero-Trace Enforcement — Article IV

Article IV prohibits any audit or operational data from leaving the local machine. "Leaving" includes network transmission, cloud sync, crash reporting, and OS-mediated telemetry.

### 6.1 Data That Never Touches Disk

| Data Category | Lifecycle | Enforcement |
|---|---|---|
| Agent query context | RAM only; wiped at invocation end | Gate 8 teardown |
| CIPHER nonces | RAM only; wiped after payload delivery | CIPHER module policy |
| Vault-derived AES keys | RAM only; wiped on panic or session end | Krypt.DB key management |
| ML-DSA-65 private keys (active session) | RAM only after decryption from vault | Agent invocation lifecycle |
| SovereignToken claims (in-flight) | RAM only | Gate 7 + session teardown |
| SDBP bid evaluation state | RAM only during auction round | Settlement lock mechanism |

### 6.2 Ephemeral State Lifetime

```
Data enters RAM
      │
      │ [Used for its purpose]
      │
      ├── Normal path: zeroed at scope end (Drop implementation)
      │
      └── Panic path: immediate 3-pass wipe (Orange Alert Step 3)
```

All sensitive types must implement `ZeroizeOnDrop` (via the `zeroize` crate). This is a code review requirement, not optional.

### 6.3 Audit Trail — Local Merkle Chain

The audit trail is the **only** persistent record of gate and session activity. It is:

- Stored in the `audit_trail` Sled tree (AES-256-GCM encrypted)
- Append-only — no record may be deleted or modified
- Merkle-chained with SHA3-256: each record includes the hash of the previous record
- Verifiable locally: operator can recompute the Merkle root at any time
- **Never transmitted** — no remote log aggregation, no SIEM export, no syslog forwarding

If a request arises to export the audit trail (e.g., for compliance), the operator exports the encrypted blob. The decryption key stays with the operator.

### 6.4 OS-Level Zero-Trace Recommendations

These are operator responsibilities outside AUTARCH's process:

| Recommendation | Rationale |
|---|---|
| Disable OS crash dumps / Windows Error Reporting | Crash dumps capture process memory including in-RAM key material |
| Disable swap / pagefile, or encrypt it | Swap can capture vault keys paged out from RAM |
| Disable OS-level telemetry (Windows Diagnostics, etc.) | Prevents behavioral fingerprinting of AUTARCH usage |
| Run AUTARCH from an encrypted volume | Protects Krypt.DB files at rest when powered off |
| Do not use cloud-synced directories | Krypt.DB files must not reside in Dropbox, OneDrive, iCloud, etc. |

---

## 7. ARBITER Code Sovereignty Scan

ARBITER (Agent #1) is the extractive-pattern scanner. It runs at Gate 4 (pre-commit / build time) and produces a sovereignty score for every modified source file.

### 7.1 Extractive Identifier Categories

| Category | Identifier Patterns | Violation Weight |
|---|---|---|
| **Browser Storage** | `localStorage`, `sessionStorage`, `indexedDB`, `cookies` | Critical (10) |
| **Telemetry & Analytics** | `analytics`, `telemetry`, `mixpanel`, `amplitude`, `segment`, `datadog`, `sentry`, `bugsnag`, `rollbar` | Critical (10) |
| **Cloud SDKs** | `aws-sdk`, `azure-sdk`, `gcloud`, `firebase`, `supabase`, `s3::`, `blob::` | Critical (10) |
| **Remote Logging** | `remote_log`, `log_to_server`, `send_logs`, `upload_logs`, `loggly`, `papertrail` | High (7) |
| **Fingerprinting** | `deviceId`, `fingerprintjs`, `device_fingerprint`, `hardware_id` (when transmitted) | High (7) |
| **Network Egress (unexpected)** | `reqwest::` outside approved modules, `hyper::Client` outside Venice bridge | Medium (5) |
| **SQL Clients** | `sqlx`, `diesel`, `postgres`, `mysql`, `sqlite` (as crate imports) | Critical (10) — also Gate 9 |
| **Crash Reporters** | `sentry`, `crashlytics`, `backtrace-server` | High (7) |
| **Tracking Pixels / Beacons** | `beacon`, `pixel`, `track_event`, `track_page` | High (7) |

### 7.2 Sovereignty Score

```
Score = Sum of violation weights across all flagged identifiers in the file

Score Bands:
  0        → SOVEREIGN (pass)
  1–4      → ADVISORY (pass with warning; logged to audit trail)
  5–9      → CAUTION (blocked; human review required)
  10+      → CRITICAL VIOLATION (build aborted; Orange Alert candidate)
```

A file scoring **Critical** does not automatically trigger Orange Alert, but the violation is escalated to the operator and blocks all artifact production until resolved.

### 7.3 Approved Exceptions

Some patterns may appear in AUTARCH legitimately (e.g., `reqwest` in the Venice API bridge). Exceptions are:

- Declared in a `.arbiter-allow` file at the crate root
- Scoped to specific file paths (not blanket exemptions)
- Reviewed and signed by the operator (SHA3-256 hash of the allow file stored in the audit trail)
- **Never** exempt Category: Browser Storage or SQL Clients — these have no legitimate use in AUTARCH

### 7.4 Continuous Enforcement

ARBITER is not a one-time scan. It runs on:

- Every `git commit` (pre-commit hook)
- Every CI build
- Every `cargo build` in development mode (via build script integration)
- On-demand via `arbiter scan <path>`

---

## 8. Rate Limiting & Input Validation

### 8.1 SDBP Auction Bid Validation

All bids submitted to the Sovereign Decentralized Bid Protocol must pass validation before entering the auction round:

| Field | Constraint | Rejection Behavior |
|---|---|---|
| `bid_value` | `0 < bid_value ≤ MAX_BID_VALUE` (compile-time constant) | Bid rejected; bidder flagged |
| `agent_id` | Must match a registered, sealed agent identity | Bid rejected; Gate 1 re-check triggered |
| `session_id` | Must match current session (Gate 7 check) | Bid rejected; token revoked |
| `bid_timestamp` | Within ±30s of auction round open time (monotonic) | Bid rejected; replay suspected |
| `payload_size` | ≤ `MAX_PAYLOAD_BYTES` | Bid rejected; large payload attack mitigated |
| `signature` | Valid ML-DSA-65 signature over bid fields | Bid rejected; identity violation logged |

### 8.2 Settlement Value Bounds

Settlement values are validated at Gate 6 before any ledger write:

```
settlement_value MUST satisfy:
  - settlement_value > 0
  - settlement_value ≤ ledger_balance(agent_id)   // no overdraft
  - settlement_value = sum(winning_bids)           // conservation check
  - Merkle proof valid over all included bids
```

Any settlement failing these bounds is rejected and the failure is Merkle-appended to the audit trail.

### 8.3 Input Validation General Rules

| Rule | Application |
|---|---|
| All string inputs: max length enforced | Prevents heap allocation DoS |
| All numeric inputs: checked arithmetic only | `checked_add`, `checked_mul`; no panics on overflow |
| All byte slices from external sources: length-prefixed and bounds-checked before use | Prevents buffer over-read |
| No `unwrap()` on external input deserialization | Use `?` or explicit error handling |
| Deserialization: `serde` with `#[serde(deny_unknown_fields)]` on all wire formats | Prevents injection via unrecognized fields |

---

## 9. Network Security

AUTARCH is offline-first. Network access is the exception, not the default, and every network surface is explicitly constrained.

### 9.1 Permitted Network Surfaces

| Surface | Protocol | Direction | Scope |
|---|---|---|---|
| Venice API Bridge | HTTPS/TLS 1.3 | Outbound only | LLM inference requests; no data exfiltration |
| Local IPC (inter-agent) | Unix domain socket / named pipe | Loopback only | Agent-to-agent payload exchange |
| SDBP Auction Bus | Local IPC | Loopback only | Bid submission and settlement; no external peers |

**All other network access is forbidden.**

### 9.2 Venice API Bridge TLS Configuration

| Parameter | Required Value |
|---|---|
| TLS Version | 1.3 minimum (1.2 rejected) |
| Certificate Validation | Full chain validation; no `danger_accept_invalid_certs` |
| SNI | Enforced; connections without valid SNI rejected |
| Certificate Pinning | Pin Venice API leaf certificate; alert on pin mismatch |
| Timeout (connect) | 10 seconds maximum |
| Timeout (response) | 60 seconds maximum |
| Redirect Policy | No follows (disable `redirect::Policy::default()`) |
| Proxy | Explicitly disabled; no `HTTP_PROXY` / `HTTPS_PROXY` env var honored |
| Request body | Encrypted at CIPHER layer before TLS (defense in depth) |

Certificate pin mismatch must trigger an Orange Alert — it indicates either a MITM attack or a supply-chain compromise of the Venice endpoint.

### 9.3 Local IPC Firewall Rules

| Rule | Enforcement |
|---|---|
| Named pipe / socket created with owner-only permissions (`0600`) | OS-level; set at socket creation |
| Connections from PIDs outside the AUTARCH process group rejected | Verified via OS credential passing (`SO_PEERCRED` on Unix; handle-based on Windows) |
| No listening on `0.0.0.0` or `::` under any configuration | Hardcoded; not configurable |
| IPC payloads CIPHER-encrypted (AES-256-GCM, per-invocation nonce) | CIPHER module enforces at send/receive |
| IPC payload signature verified (ML-DSA-65) before processing | Gate 7 enforces per invocation |

### 9.4 CIPHER Inter-Agent Payload Encryption

CIPHER (Agent #18) encrypts every inter-agent payload:

```
Per Invocation:
  1. Generate 96-bit nonce via CSPRNG
  2. Derive per-invocation AES-256-GCM key from session key + nonce (HKDF-SHA3-256)
  3. Encrypt payload
  4. Prepend nonce to ciphertext
  5. Sign (nonce ‖ ciphertext) with sender's ML-DSA-65 private key
  6. Transmit (nonce ‖ ciphertext ‖ signature)

On Receipt:
  1. Verify ML-DSA-65 signature
  2. Extract nonce
  3. Derive per-invocation key (same HKDF derivation)
  4. Decrypt and authenticate ciphertext
  5. Process plaintext payload (never log it)
  6. Zero plaintext buffer after use
```

---

## 10. Incident Response

### 10.1 Orange Alert Escalation Procedure

```
Detection Event
      │
      ▼
Automated: Orange Alert fires (§3)
      │
      ▼
AUTARCH process terminates (exit 137)
      │
      ▼
Operator Action Required:
  1. Do not restart on current machine until it is verified clean
  2. Capture the physical machine state if forensic analysis is needed
  3. Boot from verified clean OS image
  4. Review encrypted audit trail on a trusted machine
  5. Identify root cause from audit trail Merkle entries
  6. Proceed to Key Rotation (§10.2) before any re-deployment
```

### 10.2 Key Rotation Procedure

Perform after any Orange Alert or suspected compromise:

| Step | Action |
|---|---|
| 1 | Generate new vault passphrase (≥ 20 chars, ≥ 80 bits entropy) |
| 2 | Re-derive Krypt.DB Argon2id keys with new passphrase + new salt |
| 3 | Re-encrypt all Sled trees with new per-tree AES-256-GCM keys |
| 4 | Re-generate ML-DSA-65 keypairs for all active agents |
| 5 | Re-seal all agent identities (new SHA3-256 seals) |
| 6 | Invalidate all previous session IDs |
| 7 | Merkle-append a `KEY_ROTATION` event to the audit trail with timestamp and operator attestation |
| 8 | Run full Gate 1–9 pass before resuming operations |

Old key material must be overwritten (3-pass) before disposal.

### 10.3 Forensic Cleanup

If AUTARCH was running on a machine that may be compromised:

| Area | Cleanup Action |
|---|---|
| RAM | Wiped by Orange Alert (Step 3); verify OS swap/pagefile was disabled or encrypted |
| Krypt.DB files | Vault-encrypted; attacker cannot read without passphrase; still rotate passphrase |
| OS temp directories | Audit for any AUTARCH-related files; delete with secure erase |
| OS event logs | Review for evidence of unauthorized process injection |
| Network logs | Review for unexpected outbound connections during AUTARCH session |
| Cargo build artifacts | `target/` directory may contain intermediate binaries; delete if untrusted |

### 10.4 Reporting

AUTARCH's Zero-Trace policy (Article IV) means **no incident data is sent anywhere automatically.** Incident reporting, if required for organizational compliance, is conducted manually by the operator using the local audit trail as the source of truth. The encrypted audit trail blob may be shared with authorized parties; the decryption passphrase is not.

---

## 11. Forbidden Patterns Checklist

This is the definitive list. The presence of any item below in `Cargo.toml`, `Cargo.lock`, or source code is a Gate 3 / Gate 4 / Gate 9 violation.

### 11.1 Forbidden Crates

| Crate | Category | Gate |
|---|---|---|
| `sqlx` | SQL client | Gate 3 + Gate 9 |
| `diesel` | SQL ORM | Gate 3 + Gate 9 |
| `postgres` | PostgreSQL client | Gate 3 + Gate 9 |
| `mysql` | MySQL client | Gate 3 + Gate 9 |
| `rusqlite` | SQLite client | Gate 3 + Gate 9 |
| `tokio-postgres` | Async PostgreSQL | Gate 3 + Gate 9 |
| `sentry` | Crash / error reporting | Gate 3 |
| `datadog-metrics` | Telemetry | Gate 3 |
| `opentelemetry` | Observability / telemetry | Gate 3 |
| `mixpanel` | Analytics | Gate 3 |
| `amplitude` | Analytics | Gate 3 |
| `firebase` | Cloud platform | Gate 3 |
| `aws-sdk-*` | Cloud platform | Gate 3 |
| `azure_*` | Cloud platform | Gate 3 |
| `google-cloud-*` | Cloud platform | Gate 3 |
| `supabase` | Cloud platform / SQL | Gate 3 + Gate 9 |
| `wasm-bindgen` (when used with `localStorage`) | Browser storage | Gate 4 |
| `web-sys` (when accessing storage APIs) | Browser storage | Gate 4 |
| `log4rs` with remote appender | Remote logging | Gate 3 |
| `tracing-opentelemetry` | Remote telemetry | Gate 3 |

### 11.2 Forbidden Source Patterns

| Pattern | Language/Context | Reason |
|---|---|---|
| `localStorage.setItem` | JS/WASM | Browser storage exfiltration |
| `sessionStorage.*` | JS/WASM | Browser storage exfiltration |
| `document.cookie` | JS/WASM | Cookie-based tracking |
| `navigator.sendBeacon` | JS/WASM | Background data exfiltration |
| `fetch(` to non-Venice endpoints | JS/WASM | Unauthorized network egress |
| `PgPool::connect` | Rust | SQL connection — Gate 9 |
| `SqliteConnection::*` | Rust | SQL connection — Gate 9 |
| `println!` containing key material | Rust | Credential leakage via stdout |
| `dbg!` in production paths | Rust | Unintended data logging |
| `unwrap()` on network/vault results | Rust | Panic-induced data exposure risk |
| `unsafe` blocks outside approved FFI modules | Rust | Process integrity risk |
| Hardcoded secrets / API keys | Any | Credential exposure |
| `env::var("*_KEY")` logged or printed | Rust | Credential leakage |
| `reqwest::Client` outside Venice bridge module | Rust | Unauthorized network egress |
| `std::fs::write` to paths outside vault data dir | Rust | Zero-trace violation |

### 11.3 Forbidden Configuration Patterns

| Pattern | Reason |
|---|---|
| `version = "*"` in `Cargo.toml` | Unpinned dependencies; supply-chain risk |
| `[patch.crates-io]` without operator review | Can silently replace vetted crates |
| `debug = true` in release profile | Embeds symbol names; aids reverse engineering |
| `panic = "unwind"` in release (prefer `abort`) | Unwind can expose stack data |
| `RUST_BACKTRACE=1` in production | Stack traces may contain sensitive data |
| Disabled TLS verification (`danger_accept_invalid_certs`) | MITM vulnerability |
| World-readable permissions on Krypt.DB files | Allows offline brute-force |
| AUTARCH data directory in a cloud-synced path | Zero-trace violation |

---

## Appendix A — Article Cross-Reference

| Article | Topic | Sections in This Document |
|---|---|---|
| Article I | Machine Perimeter | §1, §9 |
| Article IV | Zero-Trace | §6, §10.3 |
| Article V | Signing Algorithm Mandates | §5 |
| Article VII | Vault-Only Storage | §4, §11.1 |

## Appendix B — Security Contact & Escalation

All security findings within AUTARCH Sovereign are handled by the sovereign operator directly. There is no remote security team, no bug bounty program, and no external escalation path — consistent with the offline-first, zero-cloud mandate. Findings should be documented in the local audit trail and remediated by the operator using the procedures in §10.

---

*End of AUTARCH Sovereign Security Hardening Guide — BSM-C v7.0.0*  
*This document is sovereign. It does not leave the machine.*
