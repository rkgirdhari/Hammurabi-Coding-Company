# BSM-C v7.0.0 Certification Program
## Blockchain Sovereign Manifest-Constitution — Sovereign Developer Certificate (BSDC v7.0)

**Issuing Authority:** AUTARCH Sovereign Institute  
**Document Version:** 7.0.0  
**Classification:** Public — Candidate Reference  
**Effective Date:** 2025  
**Supersedes:** BSDC v6.x (all prior versions deprecated)

---

## Table of Contents

1. [Certification Overview](#1-certification-overview)
2. [3-Day Workshop Curriculum](#2-3-day-workshop-curriculum)
3. [Exam Format & Scoring](#3-exam-format--scoring)
4. [Sample Exam Questions](#4-sample-exam-questions)
5. [Practical Labs](#5-practical-labs)
6. [Instructor Guide](#6-instructor-guide)
7. [Certification Maintenance](#7-certification-maintenance)
8. [Business Model & Pricing](#8-business-model--pricing)
9. [Accreditation Path — BSM-C Auditor Track](#9-accreditation-path--bsm-c-auditor-track)

---

## 1. Certification Overview

### 1.1 What Is the BSM-C Sovereign Developer Certificate?

The **BSM-C Sovereign Developer Certificate (BSDC v7.0)** is the premier professional credential for engineers who design, build, audit, and deploy systems in full compliance with the **Blockchain Sovereign Manifest-Constitution v7.0.0** — the governing architectural law of the AUTARCH Sovereign IDE.

BSM-C is not a framework. It is a constitution. It defines absolute, non-negotiable constraints on how sovereign software systems are constructed: from cryptographic identity to economic mandates, from zero-trace logging to forensic artifact prevention. A BSDC holder has demonstrated, through written examination and live deployment, that they can build systems that obey every Article of that constitution without exception.

This credential is awarded only to candidates who pass all three components of the certification assessment: **written theory**, **code sovereignty audit**, and **live node deployment**. There is no partial certification. A system is either sovereign or it is not.

### 1.2 Who Should Pursue This Certification?

| Role | Relevance |
|---|---|
| **Rust Engineers** | Core audience — BSM-C mandates Rust's Result-first, no-panic programming model |
| **Security Engineers** | Article V (Nine Gates), Article VII (Krypt.DB), Article X (Agent Identity) are directly in scope |
| **DevOps Practitioners** | ThinkPad-class node deployment, ARBITER audit pipelines, offline-first infrastructure |
| **Senior Developers — Privacy-First Systems** | Building data-sovereign applications where cloud extraction is architecturally forbidden |
| **Blockchain / Cryptography Engineers** | PerpetualSeal, KilnSeal, ML-DSA-65 agent identity, SHA-3-256 tamper evidence |
| **Compliance & Audit Professionals** | Sovereignty audit methodology, BSM-C Living Registry, violation classification |

**Prerequisites:** Candidates must have working proficiency in Rust (ownership model, traits, `Result`/`Option` ergonomics, async), familiarity with AES-GCM symmetric encryption, and a conceptual understanding of Merkle trees. No blockchain background is required.

### 1.3 What Does BSDC v7.0 Prove?

A certified BSDC v7.0 holder has demonstrated the ability to:

- **Interpret** all Nine Articles of BSM-C v7.0.0 and apply them to novel architectural decisions
- **Build** a compliant `VanguardAgent` implementation from a Division specification
- **Conduct** a formal BSM-C sovereignty audit using ARBITER scan tooling
- **Deploy** a functioning AUTARCH node to a ThinkPad-class offline machine
- **Identify and classify** BSM-C violations (Severity 1–3) in existing codebases
- **Write** a KilnSeal ceremony with verified Merkle anchor inclusion
- **Configure** Krypt.DB with AES-256-GCM and prove Zero-Trace compliance
- **Reason** about the SDBP economic mandate and its enforcement at the system layer

> **Credential ID Format:** `BSDC-7-[YYYY]-[XXXXXX]`  
> All credentials are recorded in the **BSM-C Living Registry** — a locally-anchored, append-only ledger maintained by certified AUTARCH nodes.

---

## 2. 3-Day Workshop Curriculum

The BSDC certification workshop is a **72-hour intensive program** delivered over 3 consecutive days. Each day combines structured lectures, architecture deep-dives, code walkthroughs, and lab sessions. All environments run air-gapped on ThinkPad-class hardware. No cloud dependencies are introduced at any point during instruction — candidates experience sovereignty constraints as operational reality, not theory.

**Cohort Size:** 12 candidates maximum (ensures individual instructor attention during live labs)  
**Environment:** Offline ThinkPad nodes pre-loaded with AUTARCH Sovereign IDE, Rust toolchain, and ARBITER audit CLI  
**Materials Provided:** BSM-C v7.0.0 reference text, lab workbooks, architecture diagrams, ARBITER violation seed corpus

---

### Day 1 — Articles I–V: Sovereignty Fundamentals, Zero-Trace, and the Nine Gates

**Theme:** *What it means to be sovereign, and why every architectural decision is a constitutional one.*

---

#### Session 1.1 — The Constitution (2 hours)

**Lecture: Why BSM-C Exists**

- The failure modes of cloud-first architecture: extraction by design, log exfiltration, vendor lock-in as a security model
- AUTARCH's founding thesis: the machine is the sovereign, not the service
- How BSM-C codifies this as law, not preference
- The relationship between the Nine Articles, the Vanguard Agents, and the AUTARCH runtime
- Reading the BSM-C: how to interpret constitutional language in an engineering context

**Article I — Data Sovereignty Is Absolute**

> *No data originating within an AUTARCH node may be extracted to any cloud endpoint, remote service, or third-party infrastructure without explicit, cryptographically-witnessed user consent recorded in the PerpetualSeal ledger.*

- What "absolute" means in practice: no telemetry, no crash reports, no update pings, no analytics
- The boundary between a node and the network: constitutional enforcement vs. firewall enforcement
- Compliant data egress patterns: what is permitted, how consent is recorded
- **Anti-patterns:** any SDK or crate that phones home by default; dependency auditing for hidden exfiltration

**Workshop Exercise 1.1:** Audit a provided `Cargo.toml` for crates with known telemetry or cloud dependencies. Classify each finding.

---

#### Session 1.2 — Zero-Trace Protocol (2 hours)

**Article II — Zero-Trace Protocol**

> *No log, trace, diagnostic artifact, or operational record generated by an AUTARCH node may leave the machine boundary. All in-node logging must be ephemeral, memory-resident, or encrypted at rest using Krypt.DB primitives.*

- What constitutes a "trace": structured logs, unstructured `println!`, `eprintln!`, syslog forwarding, OS event logs
- The Zero-Trace compliance matrix: permitted vs. forbidden logging patterns
- Ephemeral in-memory ring buffers: implementation patterns in Rust
- Encrypting operational records with Krypt.DB before any persistence
- The role of the **Protection Division** agents in enforcing Article II at runtime

**Architecture Deep-Dive: The Memory-Resident Log Buffer**

```rust
// Compliant ephemeral trace pattern (Article II)
pub struct ZeroTraceBuffer {
    ring: VecDeque<EncryptedEntry>,
    capacity: usize,
    cipher: Aes256GcmKey,
}

impl ZeroTraceBuffer {
    pub fn push(&mut self, entry: &str) -> Result<(), SovereignError> {
        let encrypted = self.cipher.seal(entry.as_bytes())?;
        if self.ring.len() >= self.capacity {
            self.ring.pop_front();
        }
        self.ring.push_back(encrypted);
        Ok(())
    }
    // No flush-to-disk. No network send. No file handle. Constitutional.
}
```

**Workshop Exercise 1.2:** Identify all Article II violations in a provided Rust module. Classify each as Severity 1, 2, or 3.

---

#### Session 1.3 — Forensic Artifact Prevention (1.5 hours)

**Article IV — Forensic Artifact Prevention**

> *AUTARCH nodes must not generate recoverable forensic artifacts. SQL Write-Ahead Logs, cloud sync caches, browser history residue, swap file exposure, and OS thumbnail caches are all prohibited unless encrypted under Krypt.DB primitives.*

- Why WAL files are a constitutional violation: SQLite's WAL as an unencrypted side-channel
- The Krypt.DB mandate: why AUTARCH replaces SQL entirely (Article VII preview)
- Cloud sync artifacts: `.dropbox`, `OneDriveTemp`, iCloud caches — forbidden at the OS configuration layer
- Swap and hibernation: encrypted swap enforcement as a node provisioning requirement
- Thumbnail and metadata artifacts: EXIF, Windows thumbnail cache, macOS `.DS_Store` — the invisible forensic surface

**Compliant vs. Forbidden Storage Patterns Table:**

| Pattern | Article IV Status | Reason |
|---|---|---|
| SQLite with WAL mode | **FORBIDDEN** | Unencrypted WAL is a recoverable artifact |
| SQLite with WAL disabled | **FORBIDDEN** | Still produces journal files; Article VII mandates Krypt.DB |
| Krypt.DB AES-256-GCM store | **COMPLIANT** | Encrypted at rest, no WAL analogue |
| OS file system (plaintext) | **FORBIDDEN** | Recoverable after deletion |
| Memory-mapped encrypted store | **COMPLIANT** | Ephemeral; no disk artifact |
| Cloud-synced directory | **FORBIDDEN** | Article I + IV compound violation |

---

#### Session 1.4 — The Nine Gates Protocol (2.5 hours)

**Article V — Nine Gates Protocol**

> *All security enforcement in AUTARCH systems is implemented as a sequential nine-layer gate stack. No operation crosses a gate boundary without passing the gate's sovereign verification. Gates may not be bypassed, reordered, or selectively disabled.*

**The Nine Gates — Architecture Reference:**

| Gate | Name | Function |
|---|---|---|
| Gate 1 | **Identity Verification** | ML-DSA-65 agent identity confirmed |
| Gate 2 | **Sovereignty Check** | Caller is a registered Vanguard agent |
| Gate 3 | **Capability Assertion** | Agent holds the required Division capability |
| Gate 4 | **Artifact Integrity** | SHA-3-256 hash of operation payload verified |
| Gate 5 | **Zero-Trace Compliance** | No trace artifacts will be generated by this operation |
| Gate 6 | **Encryption Verification** | All data touched by this operation is under Krypt.DB custody |
| Gate 7 | **PerpetualSeal Consent** | Operation is within scope of user's sealed consent record |
| Gate 8 | **SDBP Economic Gate** | Caller's earn-to-own balance covers this operation |
| Gate 9 | **ARBITER Final Approval** | ARBITER agent signs off on the complete gate stack traversal |

**Implementing the Nine Gates in Rust:**

```rust
pub trait NineGates: Sized {
    fn gate_1_identity(&self, ctx: &OperationContext) -> Result<(), GateViolation>;
    fn gate_2_sovereignty(&self, ctx: &OperationContext) -> Result<(), GateViolation>;
    fn gate_3_capability(&self, ctx: &OperationContext) -> Result<(), GateViolation>;
    fn gate_4_integrity(&self, ctx: &OperationContext) -> Result<(), GateViolation>;
    fn gate_5_zero_trace(&self, ctx: &OperationContext) -> Result<(), GateViolation>;
    fn gate_6_encryption(&self, ctx: &OperationContext) -> Result<(), GateViolation>;
    fn gate_7_consent(&self, ctx: &OperationContext) -> Result<(), GateViolation>;
    fn gate_8_economic(&self, ctx: &OperationContext) -> Result<(), GateViolation>;
    fn gate_9_arbiter(&self, ctx: &OperationContext) -> Result<(), GateViolation>;

    fn traverse(&self, ctx: &OperationContext) -> Result<GatePassport, GateViolation> {
        self.gate_1_identity(ctx)?;
        self.gate_2_sovereignty(ctx)?;
        self.gate_3_capability(ctx)?;
        self.gate_4_integrity(ctx)?;
        self.gate_5_zero_trace(ctx)?;
        self.gate_6_encryption(ctx)?;
        self.gate_7_consent(ctx)?;
        self.gate_8_economic(ctx)?;
        self.gate_9_arbiter(ctx)?;
        Ok(GatePassport::issue(ctx))
    }
}
```

**Workshop Exercise 1.4:** Given a partial gate implementation with two gates stubbed out to always return `Ok(())`, identify the Article V violations and implement the missing gate logic.

---

#### Day 1 Wrap-Up — Constitutional Review (1 hour)

- Group Q&A on Articles I, II, IV, V
- Common architectural mistakes: the Article I/IV compound trap, the "it's just local logging" Article II fallacy
- Preview of Day 2: the economic layer, the vault, and agent identity
- Lab 1 assigned (due end of Day 2 morning): implement a `VanguardAgent` stub for a candidate's chosen Division

---

### Day 2 — Articles VI–X: Economy, Vault, No-Panic, PerpetualSeal, Agent Identity

**Theme:** *How sovereignty is sustained economically, stored cryptographically, expressed through identity, and sealed permanently.*

---

#### Session 2.1 — The SDBP Economic Mandate (2 hours)

**Article VI — SDBP Economic Mandate**

> *The Sovereign Digital Bearer Protocol (SDBP) governs all economic activity within AUTARCH nodes. Value is created through verified contribution and transferred through cryptographically-witnessed bearer instruments. Earn-to-own is the sole legitimate path to capability acquisition.*

- What "earn-to-own" means architecturally: capability flags are not purchased, they are earned through verified output
- SDBP bearer instruments: structure, issuance, verification
- Gate 8 (Economic Gate) revisited: how SDBP balance is checked at operation time without a remote ledger call
- The local SDBP ledger: append-only, encrypted, Merkle-rooted
- Compliant vs. non-compliant economic patterns:
  - **Compliant:** capability earned through `FORGE` Division output, verified by `JUDGE` Division, recorded in PerpetualSeal
  - **Non-compliant:** capability flag set by direct database write; subscription model; trial/freemium bypass

**SDBP Bearer Instrument Structure:**

```rust
pub struct SdbpBearer {
    pub instrument_id: Uuid,
    pub holder_did: AgentDid,           // ML-DSA-65 identity
    pub capability_scope: Vec<CapFlag>, // What this bearer unlocks
    pub earned_at: SovereignTimestamp,  // Node-local, not NTP-synced
    pub merkle_anchor: [u8; 32],        // Anchored in local chain
    pub issuer_signature: MlDsa65Sig,   // JUDGE Division countersignature
}
```

**Workshop Exercise 2.1:** Design the SDBP flow for a new capability — `FIELD_RECON_DEEP`. Specify which Division earns it, which Division verifies it, and how Gate 8 enforces it.

---

#### Session 2.2 — Krypt.DB Sovereignty (2 hours)

**Article VII — Krypt.DB Sovereignty**

> *All persistent state in AUTARCH nodes is managed exclusively through Krypt.DB. SQL databases in any form are forbidden. Krypt.DB provides AES-256-GCM encrypted storage with no write-ahead log, no journal, and no recoverable plaintext artifact.*

- Why SQL is constitutionally forbidden: WAL (Article IV), schema introspection as an attack surface, plaintext query artifacts
- Krypt.DB architecture: encrypted B-tree over raw block storage, no journal file, no temp file emission
- AES-256-GCM in depth: nonce management, key derivation (HKDF), authentication tag verification
- Key management without a cloud KMS: the local sovereign keyring, sealed under the owner's ML-DSA-65 identity
- The Krypt.DB sovereignty proof: how an ARBITER audit verifies Article VII compliance without decrypting data

**AES-256-GCM Compliant Read/Write Pattern:**

```rust
pub struct KryptDb {
    store: EncryptedBlockStore,
    keyring: SovereignKeyring,
}

impl KryptDb {
    pub fn write(&mut self, key: &[u8], value: &[u8]) -> Result<WriteReceipt, KryptError> {
        let nonce = Nonce::generate_sovereign()?; // CSPRNG, never reused
        let sealed = self.keyring.active_key()?.seal_gcm(value, nonce)?;
        self.store.put(key, &sealed)?;
        Ok(WriteReceipt::new(key, &sealed.auth_tag))
    }

    pub fn read(&self, key: &[u8]) -> Result<Vec<u8>, KryptError> {
        let sealed = self.store.get(key)?;
        let plaintext = self.keyring.active_key()?.open_gcm(&sealed)?;
        Ok(plaintext) // Plaintext lives in memory only. Never written back to disk.
    }
}
```

**Workshop Exercise 2.2:** Migrate a provided SQLite-backed Rust module to Krypt.DB. Identify every Article IV and Article VII violation in the original. Verify your migration passes ARBITER's `--krypt-compliance` flag.

---

#### Session 2.3 — No-Panic Architecture (1.5 hours)

**Article VIII — No Panics**

> *All fallible operations in AUTARCH systems must return `Result<T, E>`. Panics, `unwrap()`, `expect()`, and `todo!()` in production code paths are unconstitutional. Panic = sovereignty failure.*

- Why `unwrap()` is a sovereignty violation: uncontrolled thread termination as an attack surface; undefined state after panic
- The `Result`-first programming model: propagation patterns, `?` operator discipline
- Defining a sovereign error hierarchy: `SovereignError`, `GateViolation`, `KryptError`, `AgentError` — typed, actionable, never lossy
- The `#[must_use]` mandate: all `Result` returns must be handled
- ARBITER's `--no-panic` scan: how it detects `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!` in production paths
- Legitimate use of `expect` in test code: the constitutional carve-out and its limits

**Compliant Error Propagation Pattern:**

```rust
// FORBIDDEN (Article VIII violation)
pub fn read_config(path: &Path) -> Config {
    let data = std::fs::read(path).unwrap(); // FORBIDDEN
    serde_json::from_slice(&data).expect("config parse failed") // FORBIDDEN
}

// COMPLIANT
pub fn read_config(path: &Path) -> Result<Config, SovereignError> {
    let data = std::fs::read(path)
        .map_err(|e| SovereignError::ConfigRead { path: path.to_owned(), source: e })?;
    serde_json::from_slice(&data)
        .map_err(|e| SovereignError::ConfigParse { source: e })
}
```

---

#### Session 2.4 — PerpetualSeal & Agent Identity (2.5 hours)

**Article IX — PerpetualSeal**

> *Ownership records in AUTARCH are permanent and irreversible. The PerpetualSeal is a cryptographically-committed, append-only ledger of ownership events. Once sealed, an ownership record cannot be modified, rolled back, or deleted.*

- The PerpetualSeal ledger: structure, Merkle anchoring, local chain root
- The KilnSeal ceremony: the process by which an ownership event is committed to PerpetualSeal
- Irreversibility as a design guarantee: why "delete" is not in Krypt.DB's API for sealed records
- Consent recording: how Article I egress consent is recorded in PerpetualSeal
- The PerpetualSeal Merkle anchor: how any external party can verify a seal without accessing the ledger

**Article X — Agent Identity**

> *All Vanguard agents are identified by ML-DSA-65 public keys. All inter-agent communications are signed with SHA-3-256 tamper evidence. The FM-1 and FM-2 identity gates verify agent identity before any operation is processed.*

- ML-DSA-65: the post-quantum digital signature standard (NIST FIPS 204), why AUTARCH chose it
- The `AgentDid` (Decentralized Identifier): structure, derivation from ML-DSA-65 public key
- SHA-3-256 tamper evidence on message payloads: sign-then-encrypt discipline
- FM-1 gate: first-message identity establishment — the handshake protocol
- FM-2 gate: ongoing session identity assertion — re-verification cadence
- The Vanguard Agent Registry: 30 agents across 7 Divisions, identity anchored in PerpetualSeal

**The 7 Divisions of the Vanguard:**

| Division | Role | Example Agents |
|---|---|---|
| **Judges** | Constitutional enforcement, sovereignty auditing | ARBITER, LEX, TRIBUNAL |
| **Protection** | Zero-Trace enforcement, perimeter security | SENTINEL, WARD, VEIL |
| **Forge** | Build system, artifact production, KilnSeal ceremonies | KILN, ANVIL, HAMMER |
| **Capability** | SDBP earn-to-own, capability flag management | MARSHAL, GRANT, REVOKE |
| **Intelligence** | Pattern recognition, anomaly detection, threat mapping | ORACLE, CIPHER, RECON |
| **Field** | Deployment, node provisioning, ThinkPad configuration | DEPLOY, PROVISION, ANCHOR |
| **Identity** | ML-DSA-65 key management, FM-1/FM-2 gate enforcement | KEYMASTER, HERALD, SIGIL |

**Workshop Exercise 2.4:** Implement the FM-1 handshake for a new `INTELLIGENCE` Division agent. Verify that your implementation correctly rejects a handshake with an invalid ML-DSA-65 signature.

---

#### Day 2 Wrap-Up — Architecture Integration Review (1 hour)

- How Articles VI–X compose with Articles I–V: the full constitutional stack
- Common Day 2 mistake patterns: SDBP bypass via direct capability write; panic in error recovery code; PerpetualSeal record with a soft-delete flag
- Lab 1 review: instructor spot-checks `VanguardAgent` implementations
- Lab 2 briefed: KilnSeal ceremony implementation (due Day 3 morning)

---

### Day 3 — Hands-On: Build, Audit, Deploy

**Theme:** *Prove it. Build a sovereign system, pass the ARBITER scan, deploy it.*

---

#### Session 3.1 — Mini Vanguard Agent Build Sprint (3 hours)

Candidates complete a guided build of a minimal but fully-compliant Vanguard agent from their chosen Division. The agent must:

- Implement the `VanguardAgent` trait in full
- Pass through the Nine Gates (Article V) for every operation
- Use Krypt.DB exclusively for persistence (Article VII)
- Return `Result<T, E>` from every fallible function (Article VIII)
- Register its ML-DSA-65 identity in the local PerpetualSeal ledger (Article X)
- Produce zero recoverable artifacts (Article II + IV)

Instructors circulate, provide targeted feedback, and flag constitutional violations in real time.

---

#### Session 3.2 — ARBITER Sovereignty Scan (1.5 hours)

Candidates run their Day 3 build through the ARBITER CLI sovereignty scanner:

```bash
arbiter scan \
  --target ./my-vanguard-agent \
  --articles I,II,IV,V,VI,VII,VIII,IX,X \
  --krypt-compliance \
  --no-panic \
  --zero-trace \
  --nine-gates \
  --report sovereignty_report.json
```

ARBITER produces a structured violation report. Candidates must resolve all Severity 1 and Severity 2 violations before proceeding to deployment. Severity 3 findings must be documented with a constitutional rationale for deferral (if any).

**ARBITER Violation Severity Classification:**

| Severity | Description | Example | Pass/Fail Impact |
|---|---|---|---|
| **Severity 1** | Constitutional violation — system cannot be sovereign | `unwrap()` in production path; SQL database present | **Fail — must resolve** |
| **Severity 2** | High-risk non-compliance — sovereignty degraded | Missing Nine Gates traversal; unencrypted temp file | **Fail — must resolve** |
| **Severity 3** | Advisory — sovereignty best practice not followed | Suboptimal nonce derivation pattern; missing `#[must_use]` | **Document and justify** |

---

#### Session 3.3 — ThinkPad Node Deployment (2 hours)

Candidates deploy their ARBITER-passing agent to a ThinkPad-class node following the **FIELD Division** deployment protocol:

1. **Node Provisioning:** Verify encrypted swap, disable cloud sync, configure Zero-Trace OS settings
2. **Identity Bootstrap:** Generate ML-DSA-65 keypair, anchor in PerpetualSeal via KilnSeal ceremony
3. **Krypt.DB Initialization:** Initialize encrypted store, verify no SQL artefacts present
4. **Agent Deployment:** Install agent binary, verify Nine Gates are operational
5. **ARBITER Live Scan:** Run ARBITER against the live node (not just the source code)
6. **Sovereignty Certificate:** ARBITER issues a signed `SovereigntyAttestation` for the deployed node

Candidates who complete a clean ThinkPad deployment receive their `SovereigntyAttestation` signed by the instructor's ARBITER instance — a prerequisite for the certification exam.

---

#### Session 3.4 — Certification Exam (2 hours)

Conducted on Day 3 afternoon. See Section 3 for full exam format and scoring.

---

## 3. Exam Format & Scoring

### 3.1 Overview

The BSDC v7.0 certification exam is conducted in three sequential components. All three must be passed; failure in any single component results in a hold on certification pending retake. There is no partial pass.

| Component | Weight | Duration | Format |
|---|---|---|---|
| **Written Theory** | 30% | 45 minutes | 20 multiple-choice + 5 short-answer questions |
| **Code Sovereignty Audit** | 40% | 60 minutes | Audit a provided codebase using ARBITER; produce a classified violation report |
| **Live Deployment** | 30% | 45 minutes | Deploy a provided agent binary to a clean ThinkPad node; achieve a signed `SovereigntyAttestation` |

**Overall Pass Threshold:** 75% weighted average, with no individual component below 65%.

### 3.2 Written Theory (30%)

- 20 multiple-choice questions covering all Nine Articles, Vanguard Division responsibilities, ARBITER violation classification, and constitutional architecture principles
- 5 short-answer questions requiring precise technical explanation (e.g., "Explain why SQL WAL mode is a compound Article IV + Article VII violation")
- Scored: 1 point per multiple-choice; 4 points per short-answer (rubric-graded)
- Maximum: 40 points

### 3.3 Code Sovereignty Audit (40%)

Candidates receive a purposefully non-compliant Rust codebase (~800 lines) containing a seeded set of BSM-C violations across all Nine Articles. The audit component tests:

- **Detection:** Identifying all Severity 1, 2, and 3 violations
- **Classification:** Correctly assigning Article number and severity to each finding
- **Explanation:** Providing a constitutional rationale for each finding
- **Remediation:** Proposing a compliant replacement for each Severity 1 and Severity 2 finding

Scored against the instructor's master violation key. Undetected Severity 1 violations: −8 points each. Undetected Severity 2: −4 points each. Misclassified violations: −2 points each.

### 3.4 Live Deployment (30%)

Candidates deploy a provided agent package to a clean ThinkPad node. Evaluated criteria:

| Criterion | Points |
|---|---|
| Node correctly provisioned (encrypted swap, no cloud sync) | 10 |
| ML-DSA-65 identity generated and anchored in PerpetualSeal | 15 |
| Krypt.DB initialized; no SQL artifacts present on node | 15 |
| All Nine Gates operational (verified by ARBITER live scan) | 20 |
| Zero-Trace compliance (no plaintext logs on disk) | 15 |
| ARBITER-signed `SovereigntyAttestation` successfully issued | 25 |
| **Total** | **100** |

---

## 4. Sample Exam Questions

The following 20 questions are representative of the written theory component. They do not constitute the actual exam question pool.

---

**Q1 — Article I**  
An AUTARCH node is configured to send anonymized crash reports to a vendor-operated endpoint. Which Article does this violate, and why does "anonymization" not constitute a constitutional defence?

> *Expected answer: Article I — Data Sovereignty is Absolute. Anonymization is not a constitutional defence because Article I prohibits any data extraction from the node boundary, not just personally-identifiable data. The constitutional requirement is cryptographically-witnessed, PerpetualSeal-recorded user consent — not technical transformation of the data.*

---

**Q2 — Article II**  
A developer argues that writing logs to an encrypted file on disk does not violate the Zero-Trace Protocol because the data is protected. Is this constitutional? Explain your reasoning.

> *Expected answer: No. Article II requires logs to be ephemeral, memory-resident, or encrypted at rest using Krypt.DB primitives — not arbitrary encryption. Writing to an encrypted file using a non-Krypt.DB mechanism creates a persistent artifact that may be recoverable through the encryption key lifecycle, does not benefit from Krypt.DB's no-artifact guarantees, and potentially violates Article IV through file system residue. Compliance requires Krypt.DB custody or memory-only ephemeral storage.*

---

**Q3 — Article IV**  
List three forensic artifact types that Article IV explicitly prohibits and explain the attack vector each represents.

> *Expected answer (any three from): (1) SQL WAL — unencrypted write-ahead log readable after deletion; (2) Cloud sync cache — data extracted to third-party infrastructure violating Article I+IV; (3) OS thumbnail cache — image metadata extractable without accessing the source file; (4) Swap file — memory contents written to disk in plaintext during memory pressure; (5) Browser history residue — URL and content metadata recoverable after browsing session ends.*

---

**Q4 — Article V**  
In the Nine Gates Protocol, what is the constitutional consequence of allowing Gate 3 (Capability Assertion) to be bypassed by an agent with elevated trust? What vulnerability does this create?

> *Expected answer: Gate bypass is unconstitutional regardless of trust level — Article V states gates may not be bypassed, reordered, or selectively disabled. Bypassing Gate 3 on the basis of trust creates a privilege escalation attack surface: if an agent's identity is compromised (bypassing Gate 1/2), the capability gate is the last defence against unauthorized operations. Removing it collapses the layered security model.*

---

**Q5 — Article V**  
A Nine Gates implementation checks Gate 9 (ARBITER Final Approval) before Gate 4 (Artifact Integrity). Is this constitutional? What is the practical security impact of this reordering?

> *Expected answer: No — gates may not be reordered. The practical impact is that ARBITER approves an operation before verifying the payload's integrity hash, meaning a tampered payload could receive ARBITER approval and then fail integrity verification — but the ARBITER signature is already issued. An attacker could use the ARBITER-signed approval from a valid payload to authorize a tampered payload on a system that only checks the signature, not the full gate traversal.*

---

**Q6 — Article VI**  
What is the constitutional objection to a subscription-based pricing model for AUTARCH capabilities? How does the SDBP earn-to-own mandate differ from this model?

> *Expected answer: A subscription model ties capability access to an ongoing payment to a third party — this introduces a remote dependency (payment processor), creates a path for capability revocation by a non-sovereign party, and is incompatible with Article I (data sovereignty) if payment processing involves cloud infrastructure. SDBP earn-to-own means capability is acquired through verified contribution, recorded locally in the PerpetualSeal ledger, and is irrevocable once earned — the capability flag is a sealed bearer instrument, not a recurring permission.*

---

**Q7 — Article VII**  
Why does Article VII prohibit SQL databases even when the database file is encrypted at the OS level using full-disk encryption?

> *Expected answer: Full-disk encryption protects data at rest on a powered-off machine, but SQL databases generate artifacts — WAL files, journal files, temp files, and query caches — during operation, when the disk is decrypted and these artifacts are plaintext. These operational artifacts violate Article IV. Additionally, SQL schema introspection provides an attack surface even without data access, and SQL query patterns can leak information about data structure. Krypt.DB's AES-256-GCM model encrypts at the record level, generating no operational artifacts.*

---

**Q8 — Article VIII**  
A developer uses `expect("this should never happen")` in a production code path. They argue it is acceptable because the condition is logically impossible given the surrounding code. Is this constitutional?

> *Expected answer: No. Article VIII prohibits `expect()` in production code paths without exception. "Logically impossible" conditions do become possible through data corruption, compiler changes, external crate updates, or adversarial input. An `expect()` panic is uncontrolled thread termination that leaves the system in an undefined state — itself a sovereignty failure. The constitutional requirement is `Result<T, E>` with a typed, actionable error for every fallible code path.*

---

**Q9 — Article IX**  
A PerpetualSeal implementation includes a "soft delete" flag that marks records as deleted without removing them from the ledger. Is this constitutional? What about the reverse: physically removing a record from the ledger?

> *Expected answer: A soft-delete flag is non-compliant because it implies that ownership records can be logically invalidated — contradicting the "permanent and irreversible" mandate of Article IX. The PerpetualSeal ledger is append-only; the only constitutional response to an outdated record is a superseding append. Physical removal of a record is also unconstitutional and breaks Merkle anchor integrity, making the ledger's cryptographic verification fail.*

---

**Q10 — Article X**  
What is the role of SHA-3-256 tamper evidence in inter-agent communication, and why is SHA-2 not an acceptable substitute?

> *Expected answer: SHA-3-256 provides tamper evidence on message payloads — any modification to the message changes its hash, and the hash is included in the ML-DSA-65 signature over the message. SHA-2 is not constitutionally prohibited by the text of Article X, but AUTARCH's architecture specifies SHA-3-256 because it is based on the Keccak sponge construction (structurally different from SHA-2's Merkle-Damgård), making it resistant to length-extension attacks that affect SHA-2 variants. The constitutional mandate is specificity — systems must implement the specified primitive, not a family of related alternatives.*

---

**Q11 — Architecture**  
Describe the constitutional relationship between the ARBITER agent (Judges Division) and the Nine Gates Protocol. Can ARBITER bypass its own Nine Gates traversal to conduct an audit?

> *Expected answer: ARBITER is itself a Vanguard agent and is constitutionally subject to the Nine Gates Protocol for every operation it performs. ARBITER cannot bypass its own gates — doing so would mean that the sovereignty enforcement agent is not itself sovereign, undermining the entire constitutional framework. ARBITER's audit capability is implemented as a Nine Gates-compliant operation with a specific `AUDIT` capability flag in its SDBP bearer instrument.*

---

**Q12 — Architecture**  
What is a `SovereigntyAttestation` and what cryptographic guarantees does it provide?

> *Expected answer: A `SovereigntyAttestation` is an ARBITER-issued, ML-DSA-65-signed document asserting that a deployed node passed a full Nine Articles compliance scan at a specific point in time. It includes: the node's AgentDid, the scan timestamp (sovereign time, not NTP), a hash of the scanned artifacts, the ARBITER agent's own AgentDid and signature, and a Merkle anchor into the local PerpetualSeal ledger. It guarantees that at scan time, no detected violations were present — it does not guarantee future compliance.*

---

**Q13 — Forbidden Patterns**  
A team wants to use a popular Rust logging crate (`tracing` with a file appender) for structured diagnostics. What BSM-C articles does this violate and what is the compliant alternative?

> *Expected answer: Violations: Article II (Zero-Trace — file appender writes logs to disk), Article IV (forensic artifact — log file is recoverable), potentially Article VII (if a non-Krypt.DB file is used for persistence). Compliant alternative: a `ZeroTraceBuffer` (memory-resident ring buffer) with optional Krypt.DB-backed encrypted archival, with no file appender and no network sink.*

---

**Q14 — Forbidden Patterns**  
A developer discovers that their Krypt.DB implementation reuses the same nonce for two different encryption operations using the same key. What is the constitutional and cryptographic consequence?

> *Expected answer: Nonce reuse with AES-256-GCM and the same key is catastrophic: it breaks the confidentiality guarantee entirely (two ciphertexts XORed reveal the plaintext XOR), and also breaks the authentication tag (an attacker can forge tags). This is an Article VII violation (Krypt.DB sovereignty requires correct AES-256-GCM implementation) and an Article VIII violation (the error that caused nonce reuse was likely swallowed rather than returned as a Result). The constitutional fix is CSPRNG-derived nonces with a nonce registry to detect collisions.*

---

**Q15 — Vanguard Agents**  
Which Division is responsible for enforcing Article II (Zero-Trace) at runtime, and how does it interact with the Judges Division during a sovereignty audit?

> *Expected answer: The Protection Division enforces Article II at runtime — its agents (e.g., SENTINEL, WARD) monitor for trace artifact creation events and can terminate operations that would produce non-compliant artifacts. During a Judges Division sovereignty audit (conducted by ARBITER), the Protection Division provides a runtime compliance report to ARBITER via Nine Gates-compliant inter-agent messaging. The Judges Division does not bypass Protection Division gates — it queries them.*

---

**Q16 — Vanguard Agents**  
A new Vanguard agent is being designed for the Intelligence Division. At minimum, what must its `VanguardAgent` trait implementation include to be constitutionally compliant?

> *Expected answer: ML-DSA-65 identity keypair with AgentDid derived from the public key (Article X); Nine Gates traversal for every operation (Article V); Krypt.DB-exclusive persistence (Article VII); Result<T, E> for all fallible functions with no unwrap/expect (Article VIII); PerpetualSeal identity registration via KilnSeal ceremony (Article IX); Zero-Trace logging compliance (Article II); no cloud endpoints in any dependency (Article I).*

---

**Q17 — KilnSeal**  
Describe the KilnSeal ceremony and explain why it is required for PerpetualSeal ledger entries rather than a direct database write.

> *Expected answer: The KilnSeal ceremony is the Forge Division's process for committing an ownership event to the PerpetualSeal ledger. It requires: (1) construction of the event record with all mandatory fields, (2) ML-DSA-65 signature by the committing agent, (3) SHA-3-256 hash of the signed record, (4) Merkle inclusion proof generation (the record is inserted into the local Merkle tree and the new root computed), (5) ARBITER countersignature on the Merkle root update, (6) encrypted storage in Krypt.DB. A direct database write bypasses the Merkle anchoring, the countersignature, and the formal record structure — producing a PerpetualSeal entry that cannot be cryptographically verified and is not constitutionally sealed.*

---

**Q18 — ARBITER**  
What is the difference between an ARBITER source scan and an ARBITER live scan, and when is each appropriate?

> *Expected answer: A source scan (`arbiter scan --target ./src`) analyses source code for constitutional violations — it detects unwrap calls, SQL imports, missing gate implementations, and forbidden logging patterns. A live scan (`arbiter scan --live --node <AgentDid>`) connects to a running node via the Nine Gates protocol and verifies runtime compliance — checking that no plaintext logs are on disk, that Krypt.DB is actually in use (not just imported), that the Nine Gates are actually traversed (not just defined), and that the ML-DSA-65 identity is live and verifiable. Source scans are for development; live scans are for deployment certification.*

---

**Q19 — FM-1 / FM-2 Gates**  
What happens if the FM-2 identity re-verification fails mid-session between two Vanguard agents? What is the constitutionally-correct response?

> *Expected answer: FM-2 failure means the session identity assertion cannot be confirmed — the communicating agent may have been replaced or compromised since FM-1 establishment. The constitutionally-correct response is immediate session termination, logging of the failure event to the Protection Division (not to disk), and notification to the Judges Division (ARBITER) for investigation. The operation being processed at the time of FM-2 failure must be rolled back or aborted — it cannot complete without a valid identity assertion. The session cannot be resumed; a new FM-1 handshake must be initiated.*

---

**Q20 — Composite**  
A team ships a system where: (a) Krypt.DB is used correctly, (b) the Nine Gates are implemented, but Gate 8 always returns `Ok(())` for agents in the Forge Division, and (c) PerpetualSeal entries are created via KilnSeal ceremonies but ARBITER countersignature is skipped for "internal" events. Identify all constitutional violations, their article numbers, and their severity.

> *Expected answer: (a) No violation — Krypt.DB compliant. (b) Severity 1, Article V: Gate 8 returning `Ok(())` unconditionally bypasses the SDBP Economic Gate — gates may not be selectively disabled. This also constitutes an Article VI violation (SDBP mandate is not enforced). (c) Severity 1, Article IX: skipping ARBITER countersignature means PerpetualSeal entries are not properly sealed — they lack the Merkle root countersignature required for cryptographic verifiability, making them constitutionally invalid despite using the KilnSeal process. Additional Article V violation: ARBITER's Gate 9 function is effectively bypassed for "internal" events.*

---

## 5. Practical Labs

Labs are completed during the workshop. Labs 1–3 are assigned for completion during workshop hours; Lab 4 is conducted as a group exercise during Day 3.

---

### Lab 1 — Implement a `VanguardAgent` Trait

**Objective:** Build a minimal but fully-constitutionally-compliant Vanguard agent for a Division of your choice.

**Prerequisites:** Day 1 and Day 2 sessions complete. Rust toolchain on ThinkPad node.

**Deliverable:** A compilable Rust crate containing your `VanguardAgent` implementation, passing `cargo clippy` with no warnings and `arbiter scan --articles I,II,IV,V,VII,VIII,X` with no Severity 1 or 2 violations.

**Specification:**

```rust
pub trait VanguardAgent: Send + Sync {
    /// The agent's unique DID, derived from its ML-DSA-65 public key.
    fn agent_did(&self) -> &AgentDid;

    /// The Division this agent belongs to.
    fn division(&self) -> Division;

    /// The agent's SDBP bearer instrument.
    fn bearer(&self) -> &SdbpBearer;

    /// Execute an operation, traversing the full Nine Gates.
    fn execute(
        &self,
        op: Operation,
        ctx: &OperationContext,
    ) -> Result<OperationReceipt, AgentError>;

    /// Handle an inter-agent message, verifying FM-2 identity.
    fn receive_message(
        &self,
        msg: AgentMessage,
        session: &mut AgentSession,
    ) -> Result<AgentMessage, AgentError>;

    /// Return this agent's sovereignty status.
    fn sovereignty_status(&self) -> SovereigntyStatus;
}
```

**Grading Rubric:**

| Criterion | Points |
|---|---|
| `VanguardAgent` trait fully implemented (no stub methods) | 20 |
| All Nine Gates traversed in `execute()` | 20 |
| Krypt.DB used for all persistence | 15 |
| No `unwrap()`/`expect()` in non-test code | 15 |
| ML-DSA-65 identity correctly initialized | 15 |
| FM-2 verification in `receive_message()` | 10 |
| ARBITER scan passes with 0 Severity 1/2 violations | 5 |
| **Total** | **100** |

---

### Lab 2 — Write a KilnSeal Ceremony and Verify Merkle Anchor

**Objective:** Implement a complete KilnSeal ceremony that produces a verifiable PerpetualSeal entry, and demonstrate Merkle anchor verification.

**Prerequisites:** Lab 1 complete. Understanding of Article IX.

**Deliverable:** A Rust function `kiln_seal_ceremony(event: OwnershipEvent, agent: &dyn VanguardAgent) -> Result<SealedEntry, KilnError>` that produces a `SealedEntry` whose Merkle anchor can be independently verified using the provided `verify_merkle_anchor(entry: &SealedEntry, root: &MerkleRoot) -> Result<bool, VerifyError>` utility.

**Steps:**

1. Construct the `OwnershipEvent` record with all mandatory fields (agent DID, timestamp, capability scope, event type)
2. Sign the serialized event with the agent's ML-DSA-65 private key
3. Compute SHA-3-256 hash of the signed record
4. Insert into the local Merkle tree; compute new root
5. Request ARBITER countersignature on the new Merkle root (via Nine Gates)
6. Store the sealed entry in Krypt.DB
7. Return the `SealedEntry` including the Merkle inclusion proof

**Verification Test:**

```rust
#[test]
fn merkle_anchor_verifies() {
    let event = OwnershipEvent::test_fixture();
    let agent = MockVanguardAgent::forge_division();
    let sealed = kiln_seal_ceremony(event, &agent).expect("ceremony must succeed in test");
    let root = agent.perpetual_seal().current_root();
    assert!(verify_merkle_anchor(&sealed, &root).expect("verification must not error"));
}
```

---

### Lab 3 — Configure Krypt.DB with AES-256-GCM and Prove Zero-Trace

**Objective:** Configure and operate a Krypt.DB instance, then prove to ARBITER that no plaintext artifacts were generated during a write-read-delete cycle.

**Prerequisites:** Day 2 Session 2.2 complete.

**Deliverable:** A Rust binary that:

1. Initializes a Krypt.DB instance in a specified directory
2. Writes 100 test records with random keys and values
3. Reads back 50 randomly-selected records and verifies content integrity via AES-256-GCM authentication tag
4. "Deletes" 25 records (via Krypt.DB's sovereign delete, which overwrites with random bytes before removing the index entry)
5. Runs `arbiter scan --zero-trace --krypt-compliance --target <db_directory>` and achieves a clean result

**Zero-Trace Proof Criteria (ARBITER checks):**

- No `.sql`, `.db`, `.wal`, `.journal`, `.log`, `.tmp` files in the target directory
- No plaintext patterns detectable in any file in the target directory (entropy check)
- Krypt.DB block files present with correct magic bytes and GCM authentication tags intact
- No OS-level file access logs point to plaintext data (requires audit mode on ThinkPad node)

---

### Lab 4 — Run ARBITER Audit on a Codebase with Planted Violations

**Objective:** Practice real-world sovereignty auditing by scanning a provided codebase with known violations and producing a formal audit report.

**Format:** Group exercise — 4 candidates per team. Each team audits a different seeded codebase.

**Deliverable:** A formal `SovereigntyAuditReport` in the ARBITER JSON schema, containing:

- All detected violations with Article number, severity, file path, and line number
- A constitutional rationale for each finding
- Proposed remediation for all Severity 1 and 2 findings
- A BSDC-compliant audit summary with pass/fail recommendation

**Seeded Violation Types (known to instructors; unknown to candidates):**

- 3× Severity 1 violations (one per Article I, VIII, V)
- 5× Severity 2 violations (distributed across Articles II, IV, VII, IX, X)
- 4× Severity 3 violations (advisory findings)

Teams are scored on detection rate, classification accuracy, and remediation quality. The team that produces the highest-quality report (not necessarily the fastest) is recognized.

---

## 6. Instructor Guide

### 6.1 Running the Workshop

**Logistics:**

- Cohort maximum: 12 candidates. Do not exceed this — Day 3 lab sessions require individual instructor attention
- Hardware: Each candidate workstation must be a ThinkPad-class machine (T or X series; P series acceptable). MacBooks and cloud VMs are constitutionally forbidden for workshop use — this is not pedantry, it is the point
- Network: The workshop facility must have no external network access available to candidate workstations. Air-gap discipline is part of the experience
- Setup time: Allow 2 hours before Day 1 for node provisioning. Use the `FIELD-PROVISION` script in the instructor toolkit

**Daily Schedule Template:**

```
Day 1:  09:00–11:00  Session 1.1 (Constitution + Article I)
        11:00–13:00  Session 1.2 (Article II)
        13:00–14:00  Lunch
        14:00–15:30  Session 1.3 (Article IV)
        15:30–18:00  Session 1.4 (Article V + Nine Gates)
        18:00–19:00  Day 1 Wrap-Up + Lab 1 Brief

Day 2:  09:00–11:00  Session 2.1 (Article VI — SDBP)
        11:00–13:00  Session 2.2 (Article VII — Krypt.DB)
        13:00–14:00  Lunch
        14:00–15:30  Session 2.3 (Article VIII — No Panic)
        15:30–18:00  Session 2.4 (Articles IX + X)
        18:00–19:00  Day 2 Wrap-Up + Lab 2 Brief

Day 3:  09:00–12:00  Lab 2 completion + Mini Agent Build Sprint (Session 3.1)
        12:00–13:00  Lunch
        13:00–14:30  ARBITER Sovereignty Scan (Session 3.2)
        14:30–16:30  ThinkPad Deployment (Session 3.3)
        16:30–18:30  Certification Exam (Session 3.4)
        18:30–19:00  Debrief + Certificate Award
```

---

### 6.2 Grading Rubrics

**Written Theory Grading:**
- Multiple choice: machine-scored against answer key
- Short answer: score using the rubric in the Instructor Answer Guide (IAG-7.0). Key criteria for each short answer:
  1. **Correctness:** Does the answer correctly identify the Article and its requirements?
  2. **Constitutional language:** Does the answer reason in terms of the BSM-C, not just general security principles?
  3. **Specificity:** Are technical details (algorithm names, gate numbers, Division names) precise?
  4. **Anti-pattern awareness:** Does the answer identify why the non-compliant pattern fails, not just what the compliant pattern is?

**Code Audit Grading:**
- Run the candidate's `SovereigntyAuditReport` against the master violation key
- Every undetected Severity 1: −8 points (no partial credit)
- Every undetected Severity 2: −4 points
- Misclassified Article (wrong Article number): −2 points per finding
- Misclassified severity (wrong level): −1 point per finding
- Missing remediation for Severity 1/2: −3 points per finding

**Live Deployment Grading:**
- Instructor uses the `arbiter certify --candidate <AgentDid>` command to formally evaluate the candidate's node
- The `SovereigntyAttestation` is only issued if ARBITER's automated checks all pass
- Instructor also manually verifies: swap encryption, no cloud sync processes, no plaintext logs on disk
- The deployment score is binary on the `SovereigntyAttestation` (it's issued or it isn't) but the sub-criteria (see Section 3.4 table) are scored individually so candidates who nearly pass can retake specific components

---

### 6.3 Common Candidate Mistakes

**Day 1 Mistakes:**

1. **"Article I only applies to user data"** — Candidates sometimes argue that metadata (telemetry, performance metrics, crash signatures) is not "data" under Article I. Article I is total: no data leaves the node boundary without consent, regardless of its nature or purported anonymization.

2. **"My logging crate is just for development"** — Candidates import `env_logger` or `tracing` as a dev-dependency and don't understand why ARBITER flags it. The scan checks all dependency paths. An Article II violation in a dev-dependency is still a sovereignty signal, even if not a Severity 1 finding in all configurations.

3. **Gate reordering as "optimization"** — Some candidates with distributed systems backgrounds want to defer expensive gates (Gate 9 ARBITER) to the end as a performance optimization. Article V prohibits this. The sequence is constitutional, not advisory.

**Day 2 Mistakes:**

4. **`unwrap()` in error recovery code** — The most common Article VIII violation in lab code. Candidates correctly remove `unwrap()` from the happy path but then write error handler code like `log_error(e.to_string()).unwrap()`.

5. **PerpetualSeal with a status field** — Candidates design PerpetualSeal entries with a `status: Active | Revoked` field. Article IX forbids logical invalidation of sealed records. Direct the candidate to the append-only supersession pattern.

6. **SDBP as a payment system** — Candidates with fintech backgrounds try to model SDBP as a payment processor integration. SDBP is a local bearer instrument system, not a payment network. There is no remote endpoint.

**Day 3 Mistakes:**

7. **ARBITER source scan ≠ live scan** — Candidates who pass the source scan assume they'll pass the live scan. Run both explicitly. A common failure mode: SQL imported in a crate that isn't used in the source but initializes itself on binary load.

8. **Nonce management in Krypt.DB lab** — Candidates implement a counter-based nonce (sequential integers). This is constitutionally compliant for deterministic nonce schemes but requires a nonce registry to prevent reuse across restarts. CSPRNG nonces are simpler to get right.

9. **FM-1 handshake without timeout** — Candidates implement FM-1 without a handshake timeout. An attacker who can pause the handshake indefinitely can hold the session in an unverified state. FM-1 must include a sovereign-timestamp-based expiry.

---

## 7. Certification Maintenance

### 7.1 Annual Renewal

BSDC v7.0 credentials are valid for **24 months** from the date of issue. Renewal requires:

1. **Renewal Exam:** A 60-minute online written exam covering any Article amendments and new constitutional guidance issued since the previous certification date. Passing threshold: 80% (higher than initial — holders are expected to maintain expertise)
2. **Sovereignty Audit Submission:** Submission of an ARBITER scan report from a real or practice codebase, demonstrating current proficiency. The report must have been generated within 90 days of the renewal date
3. **No Lapse:** Credentials lapsed for more than 6 months require full re-certification (all three exam components)

**Renewal Fee:** $400 USD (covers exam access and BSM-C Living Registry update)

### 7.2 New Article Updates — Constitutional Amendments

BSM-C is a living constitution. When new Articles are ratified or existing Articles are amended:

1. AUTARCH Sovereign Institute publishes a **Constitutional Amendment Notice** to all BSDC holders via the BSM-C Living Registry
2. Amendment notices are signed by the AUTARCH Constitutional Council using ML-DSA-65 keys anchored in the PerpetualSeal genesis block
3. BSDC holders have **90 days** to acknowledge the amendment notice (recorded in their credential record in the Living Registry)
4. Amendments that introduce new mandatory compliance requirements generate a **Technical Advisory** with implementation guidance
5. Amendments that deprecate prior requirements generate a **Sunset Notice** — a 180-day compliance window for systems to be updated

### 7.3 BSM-C Living Registry

The **BSM-C Living Registry** is the canonical record of all BSDC credentials, their validity status, amendment acknowledgments, and audit certifications. It operates as:

- A locally-anchored, append-only Krypt.DB store on each participating AUTARCH node
- Synchronized between nodes via the Vanguard FIELD Division's sovereign gossip protocol — no central server
- Merkle-rooted after every state change, with the root published in the PerpetualSeal ledger
- Queryable by any party with a valid ML-DSA-65 identity, via the Nine Gates protocol

**Credential Lookup:**
```bash
autarch registry query \
  --credential BSDC-7-2025-000042 \
  --verify-chain \
  --output credential_status.json
```

---

## 8. Business Model & Pricing

### 8.1 Per-Seat Workshop Pricing

| Format | Price | Duration | Cohort Size |
|---|---|---|---|
| **Standard Workshop** | **$2,400 / seat** | 3 days (in-person) | 12 max |
| **Private Cohort (Enterprise)** | **$22,000 / cohort** | 3 days (on-site) | Up to 12 seats |
| **Async Online Course** | **$890 / seat** | Self-paced (90 days access) | Unlimited |
| **Retake (single component)** | **$400 / component** | Half-day | Individual |

The standard $2,400 per-seat fee includes:
- All 3 days of instruction (approximately 24 contact hours)
- ThinkPad node for duration of workshop (returned at end)
- Lab workbook and BSM-C v7.0.0 reference text (printed and digital, no cloud copy)
- ARBITER CLI license for 90 days post-certification
- First-year registration in the BSM-C Living Registry
- One free retake of a single failed exam component (within 60 days)

### 8.2 Enterprise Licensing

Organizations deploying AUTARCH at scale may license the certification program for internal delivery:

| License Type | Annual Fee | Includes |
|---|---|---|
| **Enterprise Delivery License** | $45,000/year | Right to deliver up to 4 cohorts/year using licensed instructor materials |
| **Internal Instructor Certification** | $3,500/person | Certifies a BSDC holder to deliver the workshop internally (requires BSDC + 1 year post-cert) |
| **Audit Program License** | $28,000/year | ARBITER CLI site license + right to conduct BSM-C audits for internal systems |

### 8.3 Async Online Version

The async online version covers all lecture content and provides virtual lab environments (QEMU-based ThinkPad simulation, not cloud VMs). Limitations vs. the live workshop:

- No physical ThinkPad deployment — the Live Deployment component is simulated
- Async candidates cannot receive a full BSDC v7.0 — they receive a **BSDC-Async** credential, which is valid for the Written Theory and Code Audit components only
- Upgrading from BSDC-Async to full BSDC v7.0 requires attending a live deployment day ($800, half-day format, cohort-based)
- Async students receive 90 days of access to course materials and the virtual lab environment
- Completion of the online exam (Written Theory + Code Audit components) is required for BSDC-Async issuance

### 8.4 Revenue Model Summary

```
Standard Workshop (12 seats × $2,400):              $28,800 / cohort
Private Enterprise Cohort:                          $22,000 / cohort
Enterprise Delivery License:                        $45,000 / year
Annual Renewal Fees (steady-state):                 $400 / credential / 2 years
Async Enrollment:                                   $890 / seat
Audit Fee (via Accredited Auditor Program):         $4,800–$18,000 / audit
```

---

## 9. Accreditation Path — BSM-C Auditor Track

### 9.1 Overview

BSDC holders who want to conduct formal BSM-C sovereignty audits for third-party organizations — and earn fees for doing so — can pursue the **BSM-C Accredited Auditor (BSAA)** designation.

The BSAA credential authorizes the holder to:
- Conduct official BSM-C sovereignty audits that produce legally-recognized `SovereigntyAttestation` documents
- List themselves in the BSM-C Auditor Registry (publicly queryable via the Living Registry)
- Earn **10% of the audit fee** on every audit conducted under their credential (remaining 90% is the auditor's fee; the 10% is a registry maintenance contribution)
- Supervise junior BSDC holders conducting audits under their oversight

### 9.2 Eligibility Requirements

To apply for BSAA accreditation, a candidate must:

1. Hold a valid BSDC v7.0 credential (not Async-only; full credential required)
2. Have held the BSDC for a minimum of **12 months** since initial certification
3. Have conducted at minimum **2 independent ARBITER audits** with reports submitted to the Living Registry for peer review
4. Pass the **BSAA Accreditation Exam** (3 hours; covers audit methodology, report writing, and constitutional edge cases not covered in the BSDC exam)
5. Receive endorsement from **one current BSAA holder** (reduces risk of unqualified self-certification)

### 9.3 The BSAA Accreditation Exam

The BSAA exam is distinct from the BSDC exam. It focuses on:

- **Audit Methodology:** Planning a sovereignty audit, scoping, evidence collection, chain of custody for audit artifacts
- **Edge Cases and Ambiguity:** Constitutional interpretation in novel architectural contexts not explicitly addressed by existing Article text
- **Reporting Standards:** AUTARCH audit report schema, legal weight of `SovereigntyAttestation` documents, liability considerations
- **Multi-System Audits:** Auditing systems where multiple AUTARCH nodes interact, including Vanguard inter-agent communication audits
- **Violation Remediation Consulting:** How to advise organizations on remediation without providing implementation (auditor independence)

Format: 30 multiple-choice questions (45 min) + 2 extended audit scenarios requiring written analysis (2 hours 15 min)  
Passing threshold: 80%  
Fee: $1,200 (includes one retake)

### 9.4 Audit Fee Structure and 10% Contribution

When a BSAA holder conducts an official audit, the audit fee is negotiated between the auditor and the client. AUTARCH Sovereign Institute publishes **suggested fee ranges** based on system scale:

| System Scale | Suggested Fee Range | 10% Registry Contribution |
|---|---|---|
| Single AUTARCH node (personal/dev) | $480 – $1,200 | $48 – $120 |
| Small organization (2–10 nodes) | $2,400 – $6,000 | $240 – $600 |
| Mid-size organization (11–50 nodes) | $6,000 – $18,000 | $600 – $1,800 |
| Enterprise (50+ nodes, multi-Division) | $18,000 – $60,000+ | $1,800 – $6,000+ |

The 10% registry contribution is submitted by the auditor via the Vanguard CAPABILITY Division's SDBP bearer instrument flow — it is recorded in the PerpetualSeal ledger and serves as the auditor's proof of active practice (used in BSAA renewal assessments).

### 9.5 BSAA Maintenance

BSAA credentials are valid for **24 months**, the same cycle as BSDC. Additional renewal requirements beyond BSDC renewal:

1. Minimum **2 audits per year** conducted and reported to the Living Registry (inactive auditors who fall below this threshold receive a 90-day cure period before credential suspension)
2. **BSAA Renewal Interview:** A 60-minute structured interview with an AUTARCH Sovereign Institute reviewer, evaluating the quality of submitted audit reports from the renewal period
3. Maintain the endorsement relationship — if the endorsing BSAA holder's credential lapses, the endorsee has 90 days to obtain a replacement endorsement from another active BSAA holder

---

## Appendix A — BSM-C v7.0.0 Quick Reference Card

| Article | Title | Core Mandate |
|---|---|---|
| **I** | Data Sovereignty | No data leaves the node without PerpetualSeal-recorded consent |
| **II** | Zero-Trace Protocol | All logs are ephemeral or Krypt.DB-encrypted; nothing written to disk in plaintext |
| **IV** | Forensic Artifact Prevention | No SQL WAL, no cloud sync cache, no recoverable plaintext artifacts |
| **V** | Nine Gates Protocol | All operations traverse all nine gates in sequence; no bypass; no reordering |
| **VI** | SDBP Economic Mandate | Capabilities are earned (earn-to-own), not purchased; SDBP bearer instruments only |
| **VII** | Krypt.DB Sovereignty | AES-256-GCM encrypted storage exclusively; no SQL in any form |
| **VIII** | No Panics | All fallible functions return `Result<T, E>`; no `unwrap`, `expect`, `panic!` |
| **IX** | PerpetualSeal | Ownership records are permanent and irreversible; append-only; Merkle-anchored |
| **X** | Agent Identity | ML-DSA-65 signatures; SHA-3-256 tamper evidence; FM-1/FM-2 gates enforced |

---

## Appendix B — ARBITER CLI Reference

```bash
# Full source sovereignty scan
arbiter scan --target ./src --articles I,II,IV,V,VI,VII,VIII,IX,X --output report.json

# Krypt.DB compliance check only
arbiter scan --target ./data --krypt-compliance

# No-panic scan (Article VIII)
arbiter scan --target ./src --no-panic

# Live node scan
arbiter scan --live --node <AgentDid> --articles all

# Certify a deployment (issues SovereigntyAttestation if passing)
arbiter certify --candidate <AgentDid> --auditor <AuditorBsaaDid>

# Query Living Registry for credential
autarch registry query --credential BSDC-7-2025-XXXXXX --verify-chain

# Run KilnSeal ceremony
autarch kiln seal --event <event.json> --agent <AgentDid> --arbiter-countersign

# Verify Merkle anchor
autarch verify anchor --entry <sealed_entry.json> --root <merkle_root.hex>
```

---

## Appendix C — Glossary

| Term | Definition |
|---|---|
| **AgentDid** | Decentralized Identifier derived from an agent's ML-DSA-65 public key |
| **ARBITER** | Judges Division agent responsible for sovereignty scanning and audit |
| **BSM-C** | Blockchain Sovereign Manifest-Constitution — the constitutional law of AUTARCH |
| **BSAA** | BSM-C Accredited Auditor — credential authorizing formal third-party audits |
| **BSDC** | BSM-C Sovereign Developer Certificate — the primary developer credential |
| **FM-1 / FM-2** | First-message identity establishment (FM-1) and ongoing session re-verification (FM-2) |
| **GatePassport** | The signed record produced when an operation successfully traverses all Nine Gates |
| **GateViolation** | A typed error returned when a Nine Gates gate rejects an operation |
| **KilnSeal** | The Forge Division's ceremony for committing events to the PerpetualSeal ledger |
| **Krypt.DB** | AUTARCH's AES-256-GCM encrypted, no-artifact database (replaces SQL entirely) |
| **ML-DSA-65** | Post-quantum digital signature algorithm (NIST FIPS 204) used for agent identity |
| **Nine Gates** | The nine-layer sequential security gate stack mandated by Article V |
| **PerpetualSeal** | The append-only, Merkle-anchored ownership ledger (Article IX) |
| **SDBP** | Sovereign Digital Bearer Protocol — the earn-to-own economic system (Article VI) |
| **SHA-3-256** | Keccak-based cryptographic hash function used for tamper evidence (Article X) |
| **SovereigntyAttestation** | ARBITER-signed document certifying a node passed a full sovereignty scan |
| **Vanguard** | The 30-agent, 7-Division system of sovereign agents in AUTARCH |
| **Zero-Trace** | The Article II mandate that no operational logs leave the machine boundary |

---

*BSM-C Sovereign Developer Certificate Program — AUTARCH Sovereign Institute*  
*Document: BSDC-PROGRAM-7.0.0 | Classification: Public — Candidate Reference*  
*All constitutional citations refer to BSM-C v7.0.0 — Blockchain Sovereign Manifest-Constitution*  
*Issued credentials are recorded in the BSM-C Living Registry and verifiable by any party holding a valid AgentDid*
