# AUTARCH Sovereign OS & IDE — Enterprise Technical Reference

```
╔══════════════════════════════════════════════════════════════════════════════╗
║          AUTARCH SOVEREIGN OS  ·  BSM-C v7.0.0  ·  HAMMURABI PALETTE        ║
║        Zero-Trace  ·  Zero Cloud  ·  Zero Cost  ·  Post-Quantum Sealed       ║
╚══════════════════════════════════════════════════════════════════════════════╝
```

| Field              | Value                                      |
|--------------------|--------------------------------------------|
| **Document Rev**   | 7.0.0                                      |
| **Standard**       | BSM-C v7.0.0 (Binary Sovereign Manifest Compiler) |
| **Date**           | 2026-04-15                                 |
| **Classification** | Internal — Sovereign Architecture Reference |
| **Signing Algo**   | ML-DSA-65 (NIST FIPS 204 / Dilithium3)    |
| **Hash Standard**  | SHA-3-256 (NIST FIPS 202)                  |
| **Encryption**     | AES-256-GCM + Argon2id KDF                 |
| **Workspace LOC**  | ≈ 39,000 lines across 272 `.rs` files     |
| **Crate Count**    | 20 sovereign crates                        |

---

## Table of Contents

1. [Executive Summary](#1-executive-summary)
2. [System Architecture](#2-system-architecture)
3. [Crate Registry](#3-crate-registry)
4. [BSM-C v7.0.0 Protocol](#4-bsm-c-v700-protocol)
5. [L0→L4 Pipeline](#5-l0l4-pipeline)
6. [Cryptographic Standard](#6-cryptographic-standard)
7. [Constitutional Framework](#7-constitutional-framework)
8. [Subsystem Reference](#8-subsystem-reference)
9. [IPC & Data Flow](#9-ipc--data-flow)
10. [S-Shell Command Reference](#10-s-shell-command-reference)
11. [Economic Model](#11-economic-model)
12. [Origami-FE IDE](#12-origami-fe-ide)
13. [Completion Audit](#13-completion-audit)
14. [Issue Register & Resolutions](#14-issue-register--resolutions)
15. [Development Guide](#15-development-guide)

---

## 1. Executive Summary

AUTARCH Sovereign is a **post-quantum, zero-trace, fully offline sovereign operating system and IDE** written entirely in Rust. It generates, validates, and cryptographically seals sovereign Rust applications from natural-language intent — with zero JavaScript, zero cloud dependency, zero telemetry, and zero third-party runtime trust.

### 1.1 Three Absolutes

```
┌─────────────────┬───────────────────────────────────────────────────────────┐
│  ZERO CLOUD     │  No SaaS, no managed infrastructure, no cloud APIs        │
│                 │  except Venice AI (BridgeTierGate-gated, explicitly        │
│                 │  opt-in per BSM-C §6.1)                                   │
├─────────────────┼───────────────────────────────────────────────────────────┤
│  ZERO TRACE     │  All session state is RAM-only. No telemetry.             │
│                 │  Secrets wipe on Drop (Article II). No disk persistence   │
│                 │  of sensitive state without explicit developer consent.    │
├─────────────────┼───────────────────────────────────────────────────────────┤
│  ZERO COST      │  No SaaS subscription. No per-seat licensing.             │
│                 │  The system earns its own sovereignty via SDBP.           │
└─────────────────┴───────────────────────────────────────────────────────────┘
```

### 1.2 Core Value Proposition

| Capability               | Implementation                                      |
|--------------------------|-----------------------------------------------------|
| Intent → Sovereign App   | Natural language → full Rust workspace in one pass  |
| Post-Quantum Signed      | ML-DSA-65 + SHA-3-256 + rs_merkle Merkle log        |
| Nine Gates Validated     | Crucible's 9 sovereignty checks before any artifact |
| RAM-Only secrets         | AES-256-GCM, Argon2id, zeroize on Drop              |
| Offline-First            | Full pipeline runs without internet access           |
| AI-Augmented             | Venice AI (opt-in) for L0→L1 parse + classification |

---

## 2. System Architecture

### 2.1 High-Level Topology

```
┌──────────────────────────────────────────────────────────────────────────┐
│                     AUTARCH SOVEREIGN OS — v7.0.0                        │
│                                                                          │
│   ┌────────────────┐          ┌───────────────────────────────────────┐  │
│   │   Origami-FE   │◄────────►│          Accordion-BE                 │  │
│   │  (egui/WASM)   │  HTTP    │  (Axum · SQLite · Schema-Driven)      │  │
│   │  Native+WASM   │          │  /api/generator/build                 │  │
│   └───────┬────────┘          │  /api/v1/validate                     │  │
│           │                   └──────────────┬────────────────────────┘  │
│           │ mpsc channel                     │                           │
│           ▼                                  │                           │
│   ┌───────────────────────────────────────────────────────────────────┐  │
│   │                    L0 → L4  PIPELINE                              │  │
│   │                                                                   │  │
│   │  L0: ramgenie.intent.parse()    ─►  L1Schema                     │  │
│   │  L1: bsm_c.crystallize()        ─►  CrystalOutput                │  │
│   │  L2: forge.compile()            ─►  WorkspaceSpec                │  │
│   │  L3: crucible.validate()        ─►  GateResults  (9 gates)       │  │
│   │  L4: genesis.sign()             ─►  ML-DSA-65 Sealed Artifact    │  │
│   └───────────────────────────────────────────────────────────────────┘  │
│                                                                          │
│   ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌────────────┐  │
│   │ krypt-db│  │ vanguard│  │ highway │  │  sdbp   │  │  monitor   │  │
│   │AES+Argon│  │AI Agents│  │5-Level  │  │DataBrok │  │Userspace   │  │
│   │ML-DSA-65│  │FORGE etc│  │TollGate │  │67/30/3  │  │ZeroTrace   │  │
│   └─────────┘  └─────────┘  └─────────┘  └─────────┘  └────────────┘  │
│                                                                          │
│   ┌──────────────────────────────────────────────────────────────────┐  │
│   │              S-SHELL  (Sovereign Terminal)                        │  │
│   │  build · recall · kernel · session · ps · spawn · kill ·         │  │
│   │  ipc · hb · history · alias · export · grep · pipe ( | )         │  │
│   └──────────────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────────────────┘
```

### 2.2 Technology Choices

| Layer        | Technology     | Rationale                                           |
|--------------|----------------|-----------------------------------------------------|
| Language     | Rust (only)    | Memory safety, `#![forbid(unsafe_code)]`, no GC     |
| GUI          | egui/eframe    | Native + WASM from same codebase; zero JS           |
| Backend      | Axum           | Async, composable, zero-copy request handling       |
| Database     | SQLite (rusqlite/sqlx) | Embedded, sovereign, no network required  |
| Async        | Tokio          | Industry-standard; multi-thread capable             |
| Signing      | ml-dsa (FIPS 204) | Post-quantum; NIST-standardised Dilithium3       |
| KEM          | ml-kem (FIPS 203) | Post-quantum key encapsulation; ML-KEM-768       |
| Hash         | sha3 (FIPS 202) | SHA-3-256; replaced blake3 and sha2 completely     |
| Encryption   | aes-gcm + argon2 | AES-256-GCM with Argon2id KDF                   |
| Merkle       | rs_merkle      | Append-only provenance log; custom SHA-3 hasher     |
| CLI          | rustyline      | In-memory readline; zero disk history (Article II)  |
| Telemetry    | tracing        | Local subscriber only; never sent externally        |

---

## 3. Crate Registry

### 3.1 Workspace Members

```
D:\AUTARCH Sovereign\
├── autarch-core/          Core types: SovereignSession, Venice AI, BSM-C AST
├── accordion-be/          Schema-driven Axum backend
├── krypt-db/              AES-256-GCM encrypted SQLite + ML-DSA-65 identity
├── adhdai/                AI throttling (BurstThrottler) + Oracle agent
├── crucible/              Nine Gates sovereignty validator
├── genesis/               ML-DSA-65 + SHA-3 + Merkle workspace sealer
├── monitor/               Userspace telemetry (no eBPF, Article VII.3)
├── constitution/          Articles I-IX enforcement + secret loader
├── ramgenie/              NLP intent parser + RAMemory pattern library
├── forge/                 L2 crystal markers → Rust workspace (+ optimizer)
├── autarch-ide/           L0→L4 pipeline orchestrator
├── soul-garden/           Entity lifecycle (Seed→Harvest, 7 stages)
├── sdbp/                  Sovereign Data Brokerage Protocol
├── highway/               5-level AI packet router + TollGate
├── vanguard/              AI agent divisions (FORGE, Oracle, etc.)
├── scos-kernel/           Sovereign kernel: scheduler, IPC, heartbeat
├── s-shell/               Sovereign REPL terminal
├── sovereign-escrow/      67/30/3 DIEM settlement engine
├── eduba-library/         SemanticVault + AttributionChain (Merkle provenance)
└── origami-fe/src-tauri/  egui IDE — native binary + WASM
```

### 3.2 Dependency Graph (simplified)

```
constitution ◄── autarch-core ◄── autarch-ide ◄── origami-fe
                     │                │
              krypt-db ◄─────────────┘
              ramgenie ◄─────────────┘
              forge ◄───────────────┘
              genesis ◄─────────────┘
              crucible ◄────────────┘
                     │
              scos-kernel ◄── s-shell
              highway
              vanguard ◄── adhdai
              sdbp ◄── sovereign-escrow
              eduba-library ◄── origami-fe
              monitor
              soul-garden
              accordion-be (standalone binary)
```

### 3.3 Crate Summary Table

| Crate              | Binary? | LOC (approx) | Primary Export                          |
|--------------------|---------|-------------|-----------------------------------------|
| autarch-core       | No      | 2,800       | `SovereignSession`, `VeniceClient`, `CompilationLevel` |
| accordion-be       | Yes     | 3,200       | HTTP API (Axum), schema-driven CRUD     |
| krypt-db           | No      | 2,400       | `SovereignIdentity`, `KryptDb`, `is_panic_active()` |
| adhdai             | No      | 1,600       | `BurstThrottler`, `OracleAgent`         |
| crucible           | Yes     | 2,900       | Nine Gates validator, `CrucibleReport`  |
| genesis            | No      | 1,200       | `GenesisSealer`, `SealedWorkspace`      |
| monitor            | No      | 1,800       | `Monitor`, `Dashboard`, `UserspaceMonitor` |
| constitution       | No      | 600         | `enforce()`, `Article`, `SecretLoader`  |
| ramgenie           | No      | 3,100       | `IntentParser`, `RAMemory`, `L1Schema`  |
| forge              | No      | 2,200       | `Compiler`, `Optimizer`, `WorkspaceSpec` |
| autarch-ide        | No      | 1,900       | `IdePipeline`, `PipelineOutput`         |
| soul-garden        | No      | 2,100       | `SoulGarden`, `IncubationChamber`       |
| sdbp               | Yes     | 4,800       | `SdbpProtocol`, settlement, blind auction |
| highway            | Yes     | 2,600       | `TollGate`, `LoadBalancer`, `LanePool`  |
| vanguard           | No      | 3,400       | `ForgeAgent`, `OracleAgent`, `VanguardAgent` |
| scos-kernel        | No      | 2,800       | `SovereignKernel`, `IpcBus`, `SovereignScheduler` |
| s-shell            | Yes     | 2,100       | REPL, 17 built-in commands              |
| sovereign-escrow   | No      | 1,400       | `execute_settlement()`, `DebtLedger`    |
| eduba-library      | No      | 1,800       | `SemanticVault`, `AttributionChain`     |
| origami-fe         | Yes     | 3,600       | egui IDE (6 views, full pipeline UI)    |

---

## 4. BSM-C v7.0.0 Protocol

### 4.1 Overview

BSM-C (Binary Sovereign Manifest Compiler) is the governing protocol for all code generation in AUTARCH. It defines:
- A **marker notation** for every sovereign operation
- A **compilation level taxonomy** (L0–L4)
- **Constitutional law** mapped to technical invariants
- **Zero-Trace** memory discipline for all crates

### 4.2 Compilation Level Taxonomy

```
L0 ── Raw Intent ────────── Natural language developer description
│                            ramgenie.intent.parse()
L1 ── Schema ───────────── Structured .autarch.yaml / L1Schema
│                            bsm_c.crystallize()
L2 ── Crystal Markers ───── BSM-C notation sequence (e.g. krypt.init())
│                            forge.compile()
L3 ── Forge Workspace ───── Sovereign Rust workspace on disk
│                            crucible.validate()  (Nine Gates)
L4 ── Signed Artifact ────── ML-DSA-65 + SHA-3-256 + Merkle sealed binary
                             genesis.sign()
```

#### Enum (Rust)
```rust
pub enum CompilationLevel {
    L0Intent,
    L1Structure,
    L2Logic,
    L3Implementation,
    L4Binary,
}
```

### 4.3 BSM-C Marker Registry

| Marker                       | Stage    | Description                                     |
|------------------------------|----------|-------------------------------------------------|
| `ramgenie.intent.parse()`    | L0 → L1  | NLP intent → structured L1Schema               |
| `bsm_c.crystallize()`        | L1 → L2  | Schema → crystal marker sequence                |
| `forge.compile()`            | L2 → L3  | Markers → sovereign Rust workspace              |
| `crucible.validate()`        | L3 → L4  | Nine Gates sovereignty check                    |
| `genesis.sign()`             | L4       | ML-DSA-65 + SHA-3-256 + Merkle seal             |
| `memory.recall()`            | Always   | RAMemory code pattern recall                    |
| `monitor.zero_trace()`       | Always   | Zero-Trace enforcement (Article II)             |
| `tailor.fit()`               | L3       | Developer workflow bespoke adjustment           |
| `snowflake.generate()`       | L3       | Unique provenance marker injection              |
| `krypt.init()`               | Boot     | AES-256-GCM + Argon2id vault initialisation     |
| `forge.fabricate()`          | Vanguard | Vanguard FORGE agent module synthesis           |
| `forge.optimizer`            | L2→L3    | DCE + constant folding IR passes                |

### 4.4 Venice AI Integration (Bridge Tier)

```
Developer sets VENICE_API_KEY
          │
          ▼
BridgeTierGate::evaluate(model, system, user)
     │              │
     │     TERMINUS scan:
     │     - No sovereign secrets in payload
     │     - No banned namespaces
     │     - Explicit opt-in confirmed
     │
   PASS ──► Venice API (api.venice.ai/v1/chat/completions)
   FAIL ──► VeniceError::BridgeGateBlocked  (build continues offline)

Models Used:
  llama-3.3-70b     ← intent classification (classify_intent)
  qwen-2.5-coder-32b ← code synthesis (synthesize_code, ForgeAgent)
```

---

## 5. L0→L4 Pipeline

### 5.1 Pipeline Flow

```
Developer Input (Natural Language Intent)
          │
          ▼ ramgenie.intent.parse()
    ┌─────────────────────────────────────────┐
    │  L0 → L1  Intent Parsing                │
    │                                         │
    │  • RAMemory.recall(intent)              │
    │    → recalled patterns for context      │
    │  • IntentParser.parse_with_context()    │
    │    OR parse_with_venice_key() [opt-in]  │
    │  • Output: L1Schema                     │
    │    - project_name, domain               │
    │    - sovereignty_markers                │
    │    - features[], entities[]             │
    │    - infrastructure descriptor          │
    │    - zero_trace: bool                   │
    └─────────────┬───────────────────────────┘
                  │ bsm_c.crystallize()
                  ▼
    ┌─────────────────────────────────────────┐
    │  L1 → L2  Crystallization               │
    │                                         │
    │  • CrystalEngine.crystallize_from_      │
    │    schema(L1Descriptor)                 │
    │  • Output: CrystalOutput                │
    │    - markers[]: BSM-C notation          │
    │    - sovereignty_score: f64             │
    │    - bsm_source: String                 │
    │    - zero_trace: bool                   │
    └─────────────┬───────────────────────────┘
                  │ forge.compile()
                  ▼
    ┌─────────────────────────────────────────┐
    │  L2 → L3  Forge Compilation             │
    │                                         │
    │  • Compiler::compile(crystal, name)     │
    │  • Generates WorkspaceSpec (RAM-only)   │
    │    - Cargo.toml                         │
    │    - src/lib.rs, src/main.rs            │
    │    - middleware, entities, features     │
    │  • Optimizer::run(ir_graph)             │
    │    - Dead Code Elimination (DCE)        │
    │    - Constant Folding                   │
    │  • Optionally write to disk             │
    └─────────────┬───────────────────────────┘
                  │ crucible.validate()
                  ▼
    ┌─────────────────────────────────────────┐
    │  L3 → L4  Nine Gates Validation         │
    │                                         │
    │  G1: Sovereignty Markers                │
    │  G2: Security Scan                      │
    │  G3: Dependency Audit                   │
    │  G4: Zero-Trace Compliance              │
    │  G5: Cryptography Standard              │
    │  G6: Article Compliance                 │
    │  G7: Test Coverage                      │
    │  G8: Documentation                      │
    │  G9: Build Integrity                    │
    │                                         │
    │  Output: GateResult[] + score %         │
    └─────────────┬───────────────────────────┘
                  │ genesis.sign()
                  ▼
    ┌─────────────────────────────────────────┐
    │  L4  Genesis Sealing                    │
    │                                         │
    │  • GenesisSealer::seal_workspace()      │
    │  • ML-DSA-65 signature (NIST FIPS 204)  │
    │  • SHA-3-256 content hashing            │
    │  • rs_merkle Merkle tree root           │
    │  • Outputs SealedWorkspace              │
    │    - merkle_root: String (hex)          │
    │    - sig_verified: Option<bool>         │
    └─────────────────────────────────────────┘
```

### 5.2 Pipeline Output Structure

```rust
pub struct PipelineOutput {
    pub l1_schema:            L1SchemaRepr,
    pub l2_crystal:           CrystalRepr,
    pub l3_workspace_summary: String,
    pub l4_status:            L4Status,
    pub bsm_source:           String,
    pub zero_trace:           bool,
    pub sovereignty_score:    f64,
    pub detected_level:       Option<String>,   // Venice classification
    pub gate_results:         Vec<GateResultRepr>, // Nine Gates breakdown
    pub sig_verified:         Option<bool>,     // ML-DSA-65 result
}
```

### 5.3 Intent Classification Flow

```
Intent text
     │
     ▼ (if Venice key present)
VeniceClient::with_bridge_opt_in(key)
     .classify_intent(intent)               ← llama-3.3-70b
     │
     ├── Ok(CompilationLevel) ─► format!("{:?}", level)
     │                              e.g. "L3Implementation"
     │
     └── Err(_) ────────────────► parse_level(intent) [heuristic]
                                    L4/binary → L4Binary
                                    L3/implementation → L3Implementation
                                    L2/logic → L2Logic
                                    L1/structure → L1Structure
                                    default → L0Intent
```

### 5.4 UI Level Chip Color Mapping

| Level              | Background              | Foreground    |
|--------------------|-------------------------|---------------|
| L0Intent           | `Theme::BG_RAISED`      | `TEXT_DIM`    |
| L1Structure        | Indigo `rgb(16,20,50)`  | `Theme::INFO` |
| L2Logic            | `Theme::PRIMARY_DIM`    | `Theme::PRIMARY` |
| L3Implementation   | Amber `rgb(40,28,0)`    | `Theme::WARNING` |
| L4Binary           | Green `rgb(8,40,16)`    | `Theme::SUCCESS` |

---

## 6. Cryptographic Standard

### 6.1 Algorithm Matrix

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    AUTARCH CRYPTOGRAPHIC STACK — BSM-C v7.0.0               │
├────────────────────┬────────────────────────────┬───────────────────────────┤
│  PURPOSE           │  ALGORITHM                 │  STANDARD / CRATE         │
├────────────────────┼────────────────────────────┼───────────────────────────┤
│  Digital Signing   │  ML-DSA-65 (Dilithium3)    │  NIST FIPS 204 / ml-dsa   │
│  Key Encapsulation │  ML-KEM-768 (Kyber)        │  NIST FIPS 203 / ml-kem   │
│  Hash (all use)    │  SHA-3-256                 │  NIST FIPS 202 / sha3     │
│  Symmetric Enc     │  AES-256-GCM               │  NIST FIPS 197 / aes-gcm  │
│  Key Derivation    │  Argon2id                  │  RFC 9106 / argon2        │
│  Merkle Tree       │  SHA-3-256 leaves           │  rs_merkle (custom hasher)|
│  Classical Signing │  Ed25519 (dual-sign)       │  ed25519-dalek            │
├────────────────────┼────────────────────────────┼───────────────────────────┤
│  BANNED ALGORITHMS │  blake3, sha2, md5, PGP    │  Permanently removed      │
│                    │  RSA, ECDSA standalone     │  BSM-C v7.0.0 prohibition │
└────────────────────┴────────────────────────────┴───────────────────────────┘
```

### 6.2 SovereignIdentity

```
SovereignIdentity {
    ml_dsa_keypair:  MlDsa65SigningKey,    // Post-quantum signing (primary)
    ed25519_keypair: Ed25519SigningKey,    // Classical signing (dual-sign)
    ml_kem_keypair:  MlKem768DecapKey,    // Post-quantum key encapsulation
    identity_hash:   [u8; 32],            // SHA-3-256(pub_keys || session_id)
}
```

**Key operations:**
- `sign_sovereign(data)` → `SovereignSignature` (ML-DSA-65 + Ed25519 dual-sign)
- `verify_ml_dsa_standalone(data, sig, pub_key)` → `bool`
- Identity destroyed via `zeroize` on Drop (Article II)

### 6.3 Custom SHA-3 Merkle Hasher

```rust
// rs_merkle ships SHA-256 only.
// BSM-C mandates SHA-3. Custom hasher bridges the gap.
pub struct Sha3MerkleHasher;

impl rs_merkle::Hasher for Sha3MerkleHasher {
    type Hash = [u8; 32];
    fn hash(data: &[u8]) -> [u8; 32] {
        let mut h = Sha3_256::new();
        h.update(data);
        h.finalize().into()
    }
}

// Used in:
//   genesis::GenesisSealer          — workspace Merkle log
//   eduba_library::AttributionChain — code provenance Merkle tree
```

### 6.4 AES-256-GCM Vault Operations

```
KryptDb::open(passphrase) {
    salt   ← OS CSPRNG (16 bytes)
    key    ← Argon2id(passphrase, salt, m=65536, t=3, p=4) → 32 bytes
    nonce  ← OS CSPRNG (12 bytes)
    cipher ← AES-256-GCM(key)
    
    seal(data)   → ciphertext || tag  (stored)
    unseal(blob) → plaintext          (RAM-only result)
    
    key.zeroize() on Drop             (Article II)
}
```

### 6.5 PANIC_LOCK

```
PANIC_LOCK (krypt-db global atomic bool)
│
├── Set: security_wipe::activate_panic_lock()
│         Wipes all RAM secrets immediately
│         Sets is_panic_active() → true
│
└── Effect:
      execute_settlement() → Err(EscrowError::PanicActive)
      No economic operations may proceed
      UI: displays SECURITY LOCK banner
```

---

## 7. Constitutional Framework

### 7.1 Articles I–IX

```
┌──────┬───────────────────────────────────────────────────────────────────┐
│ Art. │ Title & Core Requirement                                          │
├──────┼───────────────────────────────────────────────────────────────────┤
│  I   │ SOVEREIGNTY FIRST                                                 │
│      │ sovereignty::init() (FM-1) must succeed before any pipeline       │
│      │ stage runs. FM-2 kernel must boot before subsystems activate.     │
├──────┼───────────────────────────────────────────────────────────────────┤
│  II  │ ZERO-TRACE                                                        │
│      │ All session state, cryptographic keys, and secrets are RAM-only.  │
│      │ zeroize::Zeroize on Drop. No telemetry to external sinks.         │
├──────┼───────────────────────────────────────────────────────────────────┤
│  III │ NINE GATES MANDATORY                                              │
│      │ All code must pass Nine Gates before deployment.                  │
│      │ crucible::validate() is the enforcement point.                    │
├──────┼───────────────────────────────────────────────────────────────────┤
│  IV  │ PROVENANCE REQUIRED                                               │
│      │ Every BSM-C output must include a provenance marker.              │
│      │ SHA-3-256 spec hash + snowflake ID injected at L3.               │
├──────┼───────────────────────────────────────────────────────────────────┤
│  V   │ AGENT GOVERNANCE                                                  │
│      │ Every agent lifecycle transition passes through                   │
│      │ lifecycle::validate_advancement() before state mutates.           │
├──────┼───────────────────────────────────────────────────────────────────┤
│  VI  │ DATA SOVEREIGNTY                                                  │
│      │ User data is sovereign. SDBP enforces user consent and            │
│      │ 90%/10% user/infrastructure splits on data transactions.          │
├──────┼───────────────────────────────────────────────────────────────────┤
│  VII │ HARDWARE FREEDOM                                                  │
│      │ VII.3: The monitor requires no elevated privileges.               │
│      │ No eBPF, no CAP_BPF. Userspace-only monitoring.                  │
├──────┼───────────────────────────────────────────────────────────────────┤
│ VIII │ NO PANICS                                                         │
│      │ #![forbid(unsafe_code)] workspace-wide.                           │
│      │ All errors return typed Result. No panic!, no unwrap!() in lib.   │
├──────┼───────────────────────────────────────────────────────────────────┤
│  IX  │ SOVEREIGN SEAL                                                    │
│      │ IX.1: Every artifact carries an ML-DSA-65 sovereign seal.         │
│      │ Deployment locked until a valid seal is confirmed.                │
│      │ Forgery → ACCESS DENIED banner in UI.                             │
└──────┴───────────────────────────────────────────────────────────────────┘
```

### 7.2 Formal Methods

| FM   | Name              | Condition                                        |
|------|-------------------|--------------------------------------------------|
| FM-1 | Primary Axiom     | `SovereignSession.is_active() == true`           |
| FM-2 | Kernel Axiom      | `KernelReady` proof token exists after boot      |

FM-1 and FM-2 are enforced at every entry point. Violation returns `SessionNotActive` or blocks the operation entirely.

---

## 8. Subsystem Reference

### 8.1 autarch-core

**Location:** `autarch-core/src/`  
**Role:** Foundational types shared across the workspace.

#### Key Modules

| Module                   | Contents                                          |
|--------------------------|---------------------------------------------------|
| `bsm_c/ast.rs`           | `CompilationLevel` enum (L0–L4)                  |
| `bsm_c/crystal.rs`       | `CrystalEngine`, `CrystalOutput`, `L1Descriptor` |
| `venice/mod.rs`          | `VeniceClient`, `classify_intent()`, `parse_level()` |
| `venice/bridge_gate.rs`  | `BridgeTierGate`, TERMINUS extraction scan        |
| `session.rs`             | `SovereignSession` (FM-1 proof)                   |

#### `classify_intent()` + `parse_level()`

```rust
// Venice-backed classification (async):
pub async fn classify_intent(&self, intent: &str)
    -> Result<CompilationLevel, VeniceError>

// Offline heuristic (pure function, synchronous):
pub fn parse_level(response: &str) -> CompilationLevel {
    let r = response.to_ascii_lowercase();
    if r.contains("l4") || r.contains("binary")         { L4Binary }
    else if r.contains("l3") || r.contains("implementation") { L3Implementation }
    else if r.contains("l2") || r.contains("logic")      { L2Logic }
    else if r.contains("l1") || r.contains("structure")  { L1Structure }
    else                                                  { L0Intent }
}
```

---

### 8.2 krypt-db

**Location:** `krypt-db/src/`  
**Role:** All cryptographic storage and identity operations.

#### Key Operations

```
┌──────────────────────────────────────────────────────────────┐
│  KryptDb (AES-256-GCM encrypted SQLite)                      │
│                                                              │
│  open(path, passphrase) → KryptDb                            │
│  seal(key, data)        → encrypted blob                     │
│  unseal(key)            → plaintext (RAM-only)               │
│  wipe()                 → zeroize all keys (Article II)      │
│                                                              │
│  SovereignIdentity                                           │
│  ├── generate()         → ML-DSA-65 + Ed25519 + ML-KEM-768  │
│  ├── sign_sovereign()   → SovereignSignature (dual-sign)     │
│  └── verify_ml_dsa_standalone(data, sig, pubkey) → bool      │
│                                                              │
│  is_panic_active()      → bool (PANIC_LOCK state)            │
└──────────────────────────────────────────────────────────────┘
```

---

### 8.3 forge

**Location:** `forge/src/`  
**Role:** Compiles L2 crystal markers into a sovereign Rust workspace.

#### Modules

| Module           | Purpose                                              |
|------------------|------------------------------------------------------|
| `compiler.rs`    | `Compiler::compile()` — markers → `WorkspaceSpec`   |
| `manifest.rs`    | `ForgeManifest` — tamper-evident provenance record  |
| `workspace.rs`   | `WorkspaceSpec`, `CrateSpec`, `FileSpec`            |
| `optimizer.rs`   | IR optimization: DCE + constant folding             |

#### Optimizer

```rust
pub struct Optimizer;

impl Optimizer {
    pub fn run(graph: &mut IrGraph) -> OptimizationReport {
        let constants_folded  = Self::fold_constants(graph);
        let nodes_eliminated  = Self::eliminate_dead_code(graph);
        OptimizationReport { nodes_eliminated, constants_folded, passes_run: 2 }
    }
}

// Dead Code Elimination: removes IrNode entries with no downstream consumers
// Constant Folding: evaluates compile-time binary ops, replaces with IrNode::Const
```

---

### 8.4 crucible — Nine Gates

**Location:** `crucible/src/gates/`  
**Role:** Sovereign validation — nine mandatory checks before any L4 artifact.

```
┌─────┬──────────────────────────┬──────────────────────────────────────────┐
│ G # │ Gate Name                │ What It Checks                           │
├─────┼──────────────────────────┼──────────────────────────────────────────┤
│  1  │ Sovereignty Markers      │ BSM-C markers present in generated code  │
│  2  │ Security Scan            │ No hardcoded secrets, injections, todos   │
│  3  │ Dependency Audit         │ No banned crates (node, npm, etc.)       │
│  4  │ Zero-Trace Compliance    │ No disk writes of secrets, no telemetry  │
│  5  │ Cryptography Standard    │ SHA-3 used, blake3/sha2 absent           │
│  6  │ Article Compliance       │ Constitutional articles enforced in code │
│  7  │ Test Coverage            │ Critical paths have tests                │
│  8  │ Documentation            │ Public API documented                    │
│  9  │ Build Integrity          │ #![forbid(unsafe_code)], no panics       │
└─────┴──────────────────────────┴──────────────────────────────────────────┘

Output: CrucibleReport {
    sovereignty_score:    f64,    // 0–100%
    zero_trace_compliant: bool,
    total_violations:     usize,
    results:              Vec<GateResult>,  // per-gate
}
```

---

### 8.5 genesis

**Location:** `genesis/src/`  
**Role:** ML-DSA-65 + SHA-3-256 + rs_merkle workspace sealer.

```rust
GenesisSealer::new(version, log_path)
    .seal_workspace(workspace_path, crystal_hash, identity: Option<&SovereignIdentity>)
    -> Result<SealedWorkspace, GenesisError>

SealedWorkspace {
    merkle_root:  String,   // hex SHA-3 root over all workspace files
    signature:    Vec<u8>,  // ML-DSA-65 signature over merkle_root
    sealed_at:    DateTime,
    version:      String,
}
```

---

### 8.6 ramgenie

**Location:** `ramgenie/src/`  
**Role:** NLP intent parsing + RAM-resident pattern library.

```
RAMemory (Pattern Library)
├── Built-in patterns: krypt-db, genesis, axum, nine-gates, scos-kernel, …
├── recall(query) → Vec<Pattern>   (ranked by relevance score)
├── record_usage(id)               (feedback loop — boosts future recall)
└── pattern_count() → usize

IntentParser
├── parse_with_context(intent, recalled) → L1Schema    (heuristic)
└── parse_with_venice_key(intent, key, recalled)       (AI-assisted, async)
    → L1Schema with AI-enriched entities, features, domain
```

---

### 8.7 eduba-library

**Location:** `eduba-library/src/`  
**Role:** RAM-resident semantic vault + Merkle code provenance chain.

#### SemanticVault

```rust
SemanticVault {
    // Content-addressed HashMap<Sha3Hash, SemanticEntry>
    // Zero-Trace: zeroize on Drop (Article II)

    fn store(content, description, namespace, tags) -> Sha3Hash
    fn recall(query) -> Vec<&SemanticEntry>   // relevance-scored
    fn len() -> usize
}
```

#### AttributionChain (Merkle Provenance)

```rust
AttributionChain {
    // Append-only log. Each leaf = SHA-3-256(content_bytes).
    // MerkleTree<Sha3MerkleHasher> rebuilt on every append.

    fn append(content, description, namespace) -> Sha3Hash
    fn root() -> Option<[u8; 32]>
    fn root_hex() -> Option<String>
    fn prove(index) -> Option<AttributionProof>
    fn verify(content) -> bool          // content-addressed inclusion proof
}
```

---

### 8.8 vanguard

**Location:** `vanguard/src/`  
**Role:** AI agent division — sovereign code synthesis and intelligence.

#### Agent Divisions

| Agent        | Division  | Purpose                                          |
|--------------|-----------|--------------------------------------------------|
| ForgeAgent   | Forge     | Module fabrication (Venice AI + structural template fallback) |
| OracleAgent  | Intelligence | Predictive reasoning, Venice two-tier heuristic |

#### ForgeAgent Decision Tree

```
ForgeAgent::invoke(ctx) {
    spec = ctx.bsm_c_spec                    // BSM-C module spec
    
    venice_source = synthesize(spec)         // qwen-2.5-coder-32b
    module = fabricate(spec)                 // structural template
    
    if !venice_source.is_empty():
        module.source_code = venice_source   // AI-generated source wins
    
    if spec contains "WRITE: true":
        write(module.source_code, OUTPUT_DIR)
        return ForgeManifest (tamper-evident)
    else:
        return FabricatedModule (RAM-only)
}
```

---

### 8.9 adhdai

**Location:** `adhdai/src/`  
**Role:** Rate limiting (BurstThrottler) + Oracle predictive intelligence.

#### BurstThrottler (Sliding Window)

```rust
BurstThrottler::new(max_burst: u32, window: Duration)

async fn acquire() -> Result<(), ThrottleError>
    // Sliding window: if requests in last `window` < max_burst → OK
    // Else → ThrottleError::RateLimitExceeded
    // Fully async; zero blocking
```

#### OracleAgent

```
OracleAgent::predict(query) {
    // Tier 1: 30-entry heuristic map (offline, instant)
    if heuristic_map.contains_key(query) → return heuristic

    // Tier 2: Venice AI (llama-3.3-70b, async)
    VeniceClient::from_env()?.chat("llama-3.3-70b", ORACLE_SYSTEM_PROMPT, query)
}
```

---

### 8.10 scos-kernel

**Location:** `scos-kernel/src/`  
**Role:** Sovereign OS kernel — process lifecycle, IPC, heartbeat monitoring.

```
SovereignKernel (FM-2 state machine)
├── States: Uninitialized → Booting → Ready → Terminated
├── init(passphrase) → Result<KernelReady, KernelError>
│     Runs 9 Article X axiom checks
│     Produces KernelReady proof token (FM-2)
└── terminate(TerminusReason) → void

SovereignScheduler (FIFO, sovereignty-fair)
├── spawn(name, priority) → ProcessId
├── ps() → Vec<ProcessEntry>
└── kill(pid) → Result

IpcBus (signed mailbox)
├── send(pid, msg) → ML-DSA-65 signed IPC token
└── poll(pid) → Vec<IpcMessage>

HeartbeatMonitor (Article X.9)
├── pulse(pid) → records last-seen timestamp
└── check() → auto-quarantines stale processes
```

---

### 8.11 highway

**Location:** `highway/src/`  
**Role:** Five-level AI packet router with sovereignty enforcement.

```
Packet
│
▼ TollGate::evaluate()
├── Sovereignty score < 80       → REJECTED
├── Empty payload                → REJECTED
├── Banned namespace (localStorage, firebase, amazonaws, …) → REJECTED
├── Rate limit > 100 pkt/s       → THROTTLED
└── PASS ──► LanePool

LanePool (6 lanes)
├── RawIntent       L0 → L1  NLP parsing
├── StructuredIntent L1 → L2  schema enrichment
├── BsmTokens       L2 → L3  crystal compilation
├── SemanticAst     L3 → L4  workspace forge
├── BinaryArtifact  L4       signed output
└── Sovereign       Cross-level sovereignty enforcer

LoadBalancer
├── Round-robin across ProcessingNode pool
├── Nodes must have sovereignty_score ≥ 80
└── active_load ≤ 64 (saturation limit)
```

---

### 8.12 sdbp — Sovereign Data Brokerage Protocol

**Location:** `sdbp/src/`  
**Role:** Zero-knowledge privacy-preserving data marketplace.

#### Protocol Flow

```
DataAsset offer
│
▼ SdbpProtocol::submit_offer()
  ├── Payload escrow: AES-256-GCM lock (PayloadEscrow)
  ├── Blind auction: commit-reveal (hash commitment)
  ├── ZK attestation: AnonymousQualityProof
  └── Settlement: 90% user / 10% infrastructure
```

#### BRFP (Bid Reveal Fair Protocol)

```
Phase 1 — Commit:  buyer submits SHA-3-256(bid || nonce)
Phase 2 — Reveal:  buyer reveals (bid, nonce); commitment verified
Phase 3 — Settle:  highest revealed bid wins; payload unlocked
```

---

### 8.13 sovereign-escrow

**Location:** `sovereign-escrow/src/`  
**Role:** License debt settlement and DIEM burn accounting.

See [Section 11 — Economic Model](#11-economic-model) for full detail.

---

### 8.14 soul-garden

**Location:** `soul-garden/src/`  
**Role:** Entity lifecycle management — 7-stage incubation to harvest.

```
ConsciousnessLevel (7 stages):
Seed → Sprout → Sapling → Growth → Bloom → Fruit → Harvest

Advancement Rules:
  Seed → Sprout:    score ≥ 10, spec non-null
  Sprout → Sapling: spec is non-empty object
  Sapling → Growth: spec contains "version"
  Growth → Bloom:   spec has "version" + "entrypoint" (+ "permissions" for VanguardAgent)
  Bloom → Fruit:    score ≥ 85 AND (lineage OR genesis:true)
  → Harvest:        garden.harvest(id) removes from registry

CompostProtocol: secure entity destruction with zeroize
GardenMetrics: mean sovereignty score, live entity count, tier distribution
```

---

### 8.15 monitor

**Location:** `monitor/src/`  
**Role:** Userspace-sovereign telemetry — no eBPF, no kernel privileges.

```
Monitor
├── UserspaceMonitor (universal backend)
│   ├── check_process_files(pid) → Vec<MonitorEvent>
│   │   Linux: reads /proc/<pid>/fd for suspicious writes
│   │   Windows/macOS: returns empty (platform limitation)
│   └── record(event), drain_events()
│
├── Dashboard — telemetry snapshot collection
│   └── HighwaySnapshot, KernelSnapshot, SdbpSnapshot, DashboardSnapshot
│
├── SovereignEnclave<T> — pure-software RAM isolation
│   ├── seal(value: T) → SovereignEnclave<T>
│   ├── expose() → &T
│   └── Drop: Zeroizing<T> wipes on release
│
└── EbpfMonitor — STUB (always Err — eBPF not used in AUTARCH)
```

---

### 8.16 accordion-be

**Location:** `accordion-be/src/`  
**Role:** Schema-driven Axum backend — auto-generates API from `.autarch.yaml`.

#### API Surface

| Method | Route                        | Handler                        |
|--------|------------------------------|--------------------------------|
| GET    | `/health`                    | Health check                   |
| POST   | `/api/auth/login`            | JWT authentication             |
| POST   | `/api/auth/refresh`          | Token refresh                  |
| POST   | `/api/generator/build`       | Full L0→L4 pipeline            |
| POST   | `/api/v1/validate`           | Nine Gates validation          |
| GET    | `/api/origami/workspace`     | Workspace metadata             |
| GET    | `/api/schema`                | Current `.autarch.yaml`        |
| POST   | `/api/nlp/build`             | NLP build endpoint             |
| *      | `/api/v1/<entity>` (CRUD)    | Auto-generated from schema     |

#### Boot Sequence

```
main() {
    schema = parser::find_and_parse(".")        // parse .autarch.yaml
    db = connection::open_pool(db_path)          // SQLite pool
    migrations::run(&db, &schema.entities)       // auto-migrate schema
    jwt_secret = env::var("AUTARCH_JWT_SECRET")
    rbac = RBACMatrix::from_schema(&schema)
    router = api::build_router(schema, db, rbac)
    serve(router, "0.0.0.0:8000")
}
```

---

## 9. IPC & Data Flow

### 9.1 Native Pipeline IPC

```
origami-fe (egui main thread)
│
│  IdeApp::run_pipeline()
│  ├── Creates fresh mpsc::channel<PipelineResponse>()
│  ├── Stores rx in self.pipeline_rx
│  └── calls dispatch_pipeline(req, tx)
│
│          │ std::thread::spawn
│          ▼
│  Background Thread:
│  ├── tokio::runtime (single-thread) → dev_boot(passphrase)
│  ├── IdePipeline::run(intent, name, write)
│  │   ├── classify_intent() [Venice opt-in]
│  │   ├── parse_with_context() / parse_with_venice_key()
│  │   ├── CrystalEngine::crystallize_from_schema()
│  │   ├── Compiler::compile()
│  │   ├── run_nine_gates()    → Vec<GateResultRepr>
│  │   └── run_genesis_sign()  → Option<bool>
│  └── tx.send(PipelineResponse { ... all fields ... })
│
│  IdeApp::update() → poll_pipeline() → try_recv()
│  └── apply_response(resp, ctx)
│       ├── gate_results    ← resp.gate_results
│       ├── sig_verified    ← resp.sig_verified
│       ├── detected_level  ← resp.detected_level
│       └── highway counters updated
```

### 9.2 PipelineResponse Schema

```rust
pub struct PipelineResponse {
    // Core build results
    pub project_name:      String,
    pub domain:            String,
    pub sovereignty_score: f64,
    pub zero_trace:        bool,
    pub bsm_markers:       Vec<String>,
    pub crystal_markers:   Vec<String>,
    pub files:             Vec<(String, String)>,  // (name, content)
    pub validation_note:   String,
    pub signing_note:      String,
    pub log:               Vec<String>,

    // UI-wired fields (previously dead — now live)
    pub gate_results:   Vec<IpcGateResult>,  // Nine Gates breakdown
    pub sig_verified:   Option<bool>,        // Genesis seal result
    pub detected_level: Option<String>,      // Venice classification
}
```

### 9.3 WASM Pipeline IPC

```
origami-fe (WASM, browser)
│
│  IdeApp::run_pipeline()
│  └── dispatch_pipeline(req, tx, be_url)
│
│      wasm_bindgen_futures::spawn_local(async {
│          POST {be_url}/api/generator/build
│          body: { intent, project_name, validate, sign }
│          │
│          ▼ accordion-be response JSON
│          Parse: gate_results, sig_verified, detected_level
│          tx.send(PipelineResponse { ... })
│      })
│
│  IdeApp::update() → poll_pipeline() → same as native
```

---

## 10. S-Shell Command Reference

### 10.1 Command Summary

```
S-Shell v7.0.0 — AUTARCH HammurabiSCOS Sovereign Terminal

PIPELINE
  build <intent> [--name <n>] [--out <dir>] [--no-write] [--no-validate] [--no-sign]
       Full L0→L4 sovereign build pipeline.

  recall <query>
       Query RAMemory for code patterns.

KERNEL & SESSION
  kernel boot [<passphrase>]    Initialize the sovereign kernel (FM-2)
  kernel status                 Display kernel state and boot metadata
  kernel halt                   Terminate the kernel

  session info                  Print FM-1 + FM-2 status
  session wipe                  Wipe RAM secrets (Article II) and exit

PROCESS MANAGEMENT
  ps                            List all sovereign processes
  spawn <name> [--priority <p>] Spawn a new sovereign process
  kill <pid>                    Mark process as exited
  quarantine <pid> [<reason>]   Quarantine a process (Article X.9)

IPC & HEARTBEAT
  ipc send <pid> <message>      Send signed IPC message (Article X.3, X.8)
  ipc poll <pid>                Drain pending IPC messages

  hb pulse <pid>                Record heartbeat pulse (Article X.9)
  hb check                      Check/auto-quarantine stale processes

BUILT-INS (NEW)
  history                       Print in-RAM command history (Zero Trace)
  alias [name=expansion]        Define or list command aliases
  unalias <name>                Remove an alias
  export [VAR=value]            Set or list sovereign env variables (RAM-only)
  unset <VAR>                   Remove an exported variable
  grep <pattern>                Filter piped output by substring match

PIPE OPERATOR
  <cmd1> | <cmd2> | ...         Chain commands — stdout of each → stdin of next
  Examples:
    ps | grep sentinel
    recall krypt | grep axum
    history | grep build

  exit | quit                   Wipe session (Article II) and halt
```

### 10.2 Shell Architecture

```
┌─────────────────────────────────────────────────────────────┐
│  SovereignShell (runtime state)                             │
│                                                             │
│  session:     SovereignSession    ← FM-1 (Article II wipe) │
│  kernel:      SovereignKernel     ← FM-2 state machine      │
│  kernel_ready: Option<KernelReady>                          │
│  scheduler:   SovereignScheduler                            │
│  ipc:         IpcBus                                        │
│  heartbeat:   HeartbeatMonitor                              │
│  pipeline:    IdePipeline                                   │
│  history:     Vec<String>         ← RAM-only (Article II)   │
│  aliases:     HashMap<String, String>                        │
│  env_vars:    HashMap<String, String>  ← sovereign-scoped   │
└─────────────────────────────────────────────────────────────┘

REPL Loop:
  readline(prompt)
  → expand_aliases(line)       [first token expansion]
  → push to shell.history      [RAM-only]
  → if '|' in line:
      split segments
      for each: expand_aliases, parse_command, dispatch(cmd, shell, stdin)
      pipe stdout → next stdin
    else:
      parse_command(line)
      dispatch(cmd, shell, None)
```

### 10.3 Pipe Operator Semantics

```
Input:  "recall krypt | grep axum"

Step 1: segments = ["recall krypt", "grep axum"]
Step 2: dispatch("recall krypt", shell, stdin=None)
        → CommandResult { text: "krypt-db patterns...\naxum integration...", ... }
Step 3: dispatch("grep axum", shell, stdin=Some("krypt-db...\naxum..."))
        → filter lines containing "axum"
        → CommandResult { text: "axum integration...", ... }
Output: "axum integration..."
```

---

## 11. Economic Model

### 11.1 SDBP Settlement — 67/30/3 Split

```
Every SDBP transaction (pre-payoff):

incoming_value = $X
│
├── Treasury (3%)      = X * 3 / 100        → Vanguard infrastructure
├── User share (30%)   = X * 30 / 100       → Developer wallet (VVV)
└── License paydown    = X - treasury - user → DIEM (capped at remaining debt)
    ≈ 67%

Post-payoff (debt = 0, is_perpetual = true):
├── Treasury (3%)      = X * 3 / 100
└── User share (97%)   = X - treasury
```

### 11.2 License Economics

```
LICENSE_COST         = $3,000.00  (300,000 cents)
Paydown per $1 in    ≈ $0.67      (67%)
Monthly SDBP avg     ≈ $80–$250

Time to sovereignty:
  At $80/mo avg:   ~55 months  (≈5 years)  ← conservative
  At $250/mo avg:  ~18 months  (≈1.5 years) ← active usage

Post-payoff: developer receives 97% of all future settlements.
Perpetual seal: irreversible, locked by `ledger.is_perpetual = true`.
```

### 11.3 Double-Diversion Prevention

```rust
// Cap: cannot pay down more than remaining debt
let actual_paydown = gross_license.min(ledger.current_debt);

// User gets the excess when debt < gross_license
let user_share = incoming_value
    .saturating_sub(treasury_share)
    .saturating_sub(actual_paydown);

// Atomic ledger mutation
ledger.record_diversion(settlement_id, ...);
```

### 11.4 SDBP Settlement Law (Article VI)

```
settle_sdbp_intent(intent_type, amount) {
    SDBP_USER_SHARE     = 90%   // user receives 90 cents of every $1
    SDBP_PLATFORM_SHARE = 10%   // infrastructure overhead
    // Note: separate from sovereign-escrow 67/30/3 which applies to license payments
}
```

### 11.5 VVV ↔ DIEM Rate Guard

```
VolatilityGuard:
  VVV_TO_DIEM_RATE         = 10:1
  FIAT_BACKSTOP_THRESHOLD  = 0.10 (10 cents minimum per VVV)

  check_stability(current_rate) → VolatilityStatus
  ├── Stable:   rate within bounds
  ├── Warning:  approaching threshold
  └── Collapse: fiat backstop activates
```

---

## 12. Origami-FE IDE

### 12.1 View Architecture

```
┌──────────────────────────────────────────────────────────────────────────┐
│  AUTARCH ORIGAMI-FE  ·  egui/eframe  ·  Native + WASM                   │
├─────────────┬────────────────────────────────────────────────────────────┤
│  SIDEBAR    │  MAIN PANEL                                                │
│  (200px)    │                                                            │
│  ─────────  │  ┌──────────────────────────────────────────────────────┐ │
│  ⚡ Build   │  │  View Router                                          │ │
│  ◈ Pipeline │  │                                                        │ │
│  ◈ Score    │  │  ProjectBuilder  ─── NLP intent form                  │ │
│  ⊞ Recall   │  │                  ─── Pipeline stage indicator          │ │
│  ⚙ Monitor  │  │                  ─── Venice classification chip        │ │
│  ☰ Docs     │  │                  ─── Generated code editor (folding)   │ │
│  ⚙ Settings │  │                                                        │ │
│             │  │  PipelineView   ─── L0–L4 stage cards                 │ │
│  ─────────  │  │                 ─── Forgery alert (Article IX.1)       │ │
│  STATUS BAR │  │                 ─── Sovereign seal verified banner      │ │
│  (22px)     │  │                 ─── Crystal markers list               │ │
│             │  │                                                        │ │
│             │  │  Scoreboard     ─── Nine Gates grid (G1–G9 badges)     │ │
│             │  │                 ─── Pass/Fail/Violations per gate       │ │
│             │  │                 ─── Project sovereignty table           │ │
│             │  │                                                        │ │
│             │  │  RecallView     ─── SemanticVault query                │ │
│             │  │                 ─── RAMemory recall                    │ │
│             │  │                 ─── Result cards with code preview      │ │
│             │  │                                                        │ │
│             │  │  AgentMonitor   ─── Live highway metrics               │ │
│             │  │                 ─── Lane pool status                   │ │
│             │  │                 ─── TollGate rules display              │ │
│             │  │                                                        │ │
│             │  │  Documentation  ─── BSM-C reference                   │ │
│             │  │                 ─── Pipeline guide                     │ │
│             │  │                 ─── Build guide (native/WASM/CLI)      │ │
│             │  └──────────────────────────────────────────────────────┘ │
└─────────────┴────────────────────────────────────────────────────────────┘
```

### 12.2 IdeApp State Fields

```rust
pub struct IdeApp {
    // Build / NLP
    pub intent_buf:        String,
    pub project_name_buf:  String,
    pub write_to_disk:     bool,
    pub run_validate:      bool,
    pub run_sign:          bool,
    pub generated_files:   Vec<(String, String)>,
    pub file_fold:         Vec<bool>,
    pub pipeline_log:      Vec<String>,
    pub pipeline_running:  bool,
    pub pipeline_stage:    usize,
    pub sovereignty_score: f64,
    pub zero_trace:        bool,
    pub crystal_markers:   Vec<String>,

    // RAMemory Recall
    pub recall_query:    String,
    pub recall_results:  Vec<RecallEntry>,
    pub semantic_vault:  eduba_library::memory::SemanticVault,

    // Nine Gates (TARGET 2 UI — live after pipeline run)
    pub gate_results:    Vec<GateResult>,

    // Genesis seal (TARGET 1 UI — live after pipeline run)
    pub sig_verified:    Option<bool>,

    // Venice classification (TARGET 4 UI — live after pipeline run)
    pub detected_level:  Option<String>,

    // AI Highway counters (agent_monitor live tiles)
    pub highway_packets_routed: u64,
    pub highway_elevated:       u64,
    pub highway_rejected:       u64,

    // Settings
    pub be_url:         String,
    pub venice_key_buf: String,
    pub passphrase_buf: String,
    pub dev_mode:       bool,
    pub session_active: bool,
}
```

### 12.3 Hammurabi Palette

```
┌──────────────────┬─────────────────────────────────────────────────────┐
│  Role            │  Color                      Token                   │
├──────────────────┼─────────────────────────────────────────────────────┤
│  Primary         │  Teal  #00C8B4              Theme::PRIMARY          │
│  Primary Dim     │  Dark teal (bg)             Theme::PRIMARY_DIM      │
│  Gold (Alerts)   │  #FFE81F  rgb(255,232,31)   GOLD const              │
│  Background      │  Dark  #0D1117              Theme::BG_BASE          │
│  Surface         │  #141B22                    Theme::BG_SURFACE       │
│  Raised          │  #1C2730                    Theme::BG_RAISED        │
│  Text            │  #CDD9E5                    Theme::TEXT             │
│  Text Dim        │  #768390                    Theme::TEXT_DIM         │
│  Text Muted      │  #4D5566                    Theme::TEXT_MUTED       │
│  Success         │  #3FB950 (green)            Theme::SUCCESS          │
│  Warning         │  #D29922 (amber)            Theme::WARNING          │
│  Error           │  #F85149 (red)              Theme::ERROR            │
│  Info            │  #388BFD (blue)             Theme::INFO             │
│  Border          │  #30363D                    Theme::BORDER           │
│  Code keywords   │  Teal variant               Theme::CODE_KW          │
│  Code types      │  Purple variant             Theme::CODE_TYPE        │
│  Code strings    │  Gold variant               Theme::CODE_STR         │
│  Font            │  Cascadia Code (monospace)  egui built-in           │
└──────────────────┴─────────────────────────────────────────────────────┘
```

### 12.4 Build Targets

```bash
# Native binary (Windows/macOS/Linux)
cargo build -p origami-fe --release
./target/release/autarch-ide-gui

# WASM (browser)
rustup target add wasm32-unknown-unknown
cargo build -p origami-fe --target wasm32-unknown-unknown --release
# Serve with any static HTTP server

# S-Shell CLI
cargo run -p s-shell -- --format text

# Accordion-BE
AUTARCH_JWT_SECRET=<secret> cargo run -p accordion-be

# Crucible (standalone validator)
cargo build -p crucible --release
./target/release/crucible validate <workspace_path> --format json
```

---

## 13. Completion Audit

### 13.1 Status Matrix

```
┌──────────────────────────────────┬────────────┬──────────────────────────────┐
│  Subsystem                       │  Status    │  Notes                       │
├──────────────────────────────────┼────────────┼──────────────────────────────┤
│  autarch-core (bsm_c, venice)    │  COMPLETE  │  parse_level(), classify()   │
│  krypt-db                        │  COMPLETE  │  ML-DSA-65 verify live       │
│  ramgenie + RAMemory             │  COMPLETE  │  >30 built-in patterns       │
│  forge + optimizer               │  COMPLETE  │  DCE + constant folding      │
│  genesis                         │  COMPLETE  │  ML-DSA-65 + Merkle sealer  │
│  crucible (Nine Gates)           │  COMPLETE  │  All 9 gates implemented     │
│  constitution                    │  COMPLETE  │  Articles I-IX enforced      │
│  autarch-ide pipeline            │  COMPLETE  │  classify_intent() wired     │
│  eduba-library (SemanticVault)   │  COMPLETE  │  AttributionChain + tests    │
│  eduba-library (providence.rs)   │  COMPLETE  │  Merkle provenance + 12 tests│
│  soul-garden                     │  COMPLETE  │  7-stage lifecycle + tests   │
│  scos-kernel                     │  COMPLETE  │  Scheduler, IPC, heartbeat   │
│  s-shell                         │  COMPLETE  │  17 commands + pipe + aliases│
│  sovereign-escrow                │  COMPLETE  │  67/30/3 + 10 unit tests     │
│  sdbp                            │  COMPLETE  │  Blind auction + BRFP + ZK   │
│  highway                         │  COMPLETE  │  TollGate, LanePool, LB      │
│  adhdai (BurstThrottler)         │  COMPLETE  │  Sliding window async        │
│  adhdai (Oracle)                 │  COMPLETE  │  2-tier Venice + heuristic   │
│  vanguard (ForgeAgent)           │  COMPLETE  │  Venice + template fallback  │
│  monitor                         │  COMPLETE  │  Userspace; Linux /proc      │
│  accordion-be                    │  COMPLETE  │  Schema-driven + 9 endpoints │
│  origami-fe (all 6 views)        │  COMPLETE  │  All UI features live        │
│  origami-fe IPC (gate_results)   │  COMPLETE  │  Fixed this session          │
│  origami-fe IPC (sig_verified)   │  COMPLETE  │  Fixed this session          │
│  origami-fe IPC (detected_level) │  COMPLETE  │  Fixed this session          │
│  agent_monitor (live metrics)    │  COMPLETE  │  Fixed this session          │
└──────────────────────────────────┴────────────┴──────────────────────────────┘
```

### 13.2 Known Residual Gaps

| # | Location                    | Gap                                   | Severity |
|---|-----------------------------|---------------------------------------|----------|
| 1 | `monitor/userspace.rs`      | `check_process_files()` Linux-only; Windows/macOS returns empty Vec | MEDIUM |
| 2 | `vanguard/forge_agent.rs`   | Template fallback `invoke()` is `Ok(())` when Venice offline | MEDIUM |
| 3 | `documentation.rs`          | Static prose only; no live crate version or metrics | LOW |
| 4 | External: Base blockchain   | Genesis SHA3-256 hash not published    | EXTERNAL |
| 5 | External: GitHub repo       | Read-only public repo not set up       | EXTERNAL |
| 6 | External: Crypto audit      | NCC Group / Trail of Bits not engaged  | EXTERNAL |
| 7 | External: Pilot metrics     | Eau Claire pilot data not collected    | EXTERNAL |

---

## 14. Issue Register & Resolutions

### 14.1 Critical Issues (Resolved)

#### IR-001 — IPC Dead-Wire (Three UI Features Non-Functional)
- **Root cause:** `PipelineResponse` struct missing `gate_results`, `sig_verified`, `detected_level` fields. `apply_response()` never populated them.
- **Impact:** Nine Gates scoreboard, forgery alert, Venice chip permanently showed empty/None state.
- **Resolution:** Added `IpcGateResult` DTO + three new fields to `PipelineResponse`. Updated native and WASM dispatch paths. Wired `apply_response()` to map all three fields.
- **Files changed:** `ipc/commands.rs`, `app.rs`

#### IR-002 — `classify_intent()` Never Called
- **Root cause:** `classify_intent()` was implemented in `autarch-core` but `IdePipeline::run()` never called it. `detected_level` always `None`.
- **Resolution:** Added Venice classify call in `pipeline.rs` using `VeniceClient::with_bridge_opt_in(key)` in a fresh Tokio runtime. Falls back to `parse_level()` heuristic. Result flows through `PipelineOutput.detected_level`.
- **Files changed:** `autarch-ide/src/pipeline.rs`

### 14.2 High Issues (Resolved)

#### IR-003 — Agent Monitor Hardcoded "--"
- **Root cause:** `highway_metrics(ui, _app)` ignored `app` state; all tiles showed "--".
- **Resolution:** Added `highway_packets_routed`, `highway_elevated`, `highway_rejected` fields to `IdeApp`. Updated in `apply_response()` after each pipeline run. `agent_monitor.rs` now reads live data.
- **Files changed:** `app.rs`, `agent_monitor.rs`

#### IR-004 — Nine Gates Carried No Structured Data to UI
- **Root cause:** `run_nine_gates()` returned only a `String`; no typed gate breakdown reached origami-fe.
- **Resolution:** Changed return type to `(String, Vec<GateResultRepr>)`. JSON parsing of crucible output produces typed `GateResultRepr` entries. Mapped through `PipelineResponse.gate_results`.
- **Files changed:** `autarch-ide/src/pipeline.rs`

### 14.3 Earlier Session Resolutions

| Issue                              | Resolution                                          |
|------------------------------------|-----------------------------------------------------|
| blake3/sha2 in codebase            | Full purge; sha3 is the sole hash standard         |
| `classify_intent()` returned String| Changed to `Result<CompilationLevel, VeniceError>` |
| WASM stub in `recall.rs`           | Replaced with `SemanticVault.recall()` path        |
| borrow conflict in `recall.rs`     | Owned `HashSet<String>` for deduplication          |
| `eduba-library/auditor` always compiled | `#[cfg(feature = "auditor")]` feature gate added |
| `forge/optimizer.rs` non-existent  | Created from scratch with DCE + constant folding   |
| `adhdai/throttler.rs` false stub   | Confirmed already complete; no action taken        |
| `vanguard/oracle.rs` false stub    | Confirmed already complete; no action taken        |
| `GateResult` missing from IdeApp   | Added + initialized in constructor                 |
| `sig_verified` missing from IdeApp | Added + initialized in constructor                 |
| `detected_level` missing from IdeApp| Added + initialized in constructor                |

---

## 15. Development Guide

### 15.1 Environment Requirements

```bash
# Required
rustup toolchain install stable
rustup target add wasm32-unknown-unknown

# Environment variables
VENICE_API_KEY=<your_key>          # Optional; enables Venice AI paths
AUTARCH_JWT_SECRET=<secret>        # Required for accordion-be
AUTARCH_PASSPHRASE=<passphrase>    # Default: "dev-passphrase" in dev mode

# Sovereign audit (if running crucible standalone)
PATH=$PATH:./target/release
```

### 15.2 First-Run Checklist

```
□  cargo check --workspace              (verify all crates compile)
□  cargo test --workspace               (all unit + integration tests)
□  cargo build -p crucible --release    (make crucible binary available)
□  cargo build -p accordion-be          (backend for WASM mode)
□  cargo run -p origami-fe              (native IDE)
□  cargo run -p s-shell                 (sovereign terminal)
```

### 15.3 Zero-Trace Discipline (Article II)

Every crate that handles secrets **must**:

1. Use `zeroize::Zeroize` + `zeroize::Zeroizing<T>` for sensitive buffers
2. Implement `Drop` that calls `.zeroize()` on all secret fields
3. Never serialize secrets to disk without explicit developer consent
4. Use `#![forbid(unsafe_code)]` at crate root
5. Return `Result<_, E>` for all fallible operations (no `panic!`, no `unwrap()`)

```rust
// Pattern for secret fields:
use zeroize::Zeroizing;

struct SecretBuffer {
    data: Zeroizing<Vec<u8>>,
}
// data is zeroed automatically on drop — no manual impl needed
```

### 15.4 Adding a New Crate

```
1. Create crate directory + Cargo.toml
2. Add to workspace members in root Cargo.toml
3. Add #![forbid(unsafe_code)] to src/lib.rs
4. Add thiserror Error type (Article VIII — no panics)
5. Add to workspace dependency tree where needed
6. Verify with: cargo check --workspace
7. Run Nine Gates: crucible validate ./<crate_path>
```

### 15.5 Adding a New S-Shell Command

```
1. Add variant to ShellCommand enum (commands/mod.rs)
2. Add parse arm in parse_command() (commands/mod.rs)
3. Add dispatch arm in dispatch() (commands/mod.rs)
4. Add handler function (inline in mod.rs or new module)
5. Update help text in commands/help.rs
6. Update USAGE constant string
```

### 15.6 Adding a Pipeline Stage

```
1. Add stage to PipelineOutput (autarch-ide/src/pipeline.rs)
2. Add BSM-C marker to the marker registry (Section 4.3 of this doc)
3. Call stage in IdePipeline::run() in correct L0–L4 order
4. Map through PipelineResponse (ipc/commands.rs)
5. Wire in apply_response() (app.rs)
6. Update pipeline_view.rs stage cards if UI-visible
```

### 15.7 Sovereign Seal Workflow

```
Build → Nine Gates → Genesis Sign → Deploy

cargo run -p autarch-ide -- build "intent" --write --validate --sign

Or via S-Shell:
  > kernel boot
  > build "Create sovereign encrypted API" --name my-api
  → Pipeline runs L0→L4
  → Crucible validates Nine Gates
  → Genesis seals with ML-DSA-65
  → sig_verified: Some(true) → SOVEREIGN SEAL VERIFIED banner

To verify an existing artifact:
  genesis verify <workspace_path>
```

---

```
╔══════════════════════════════════════════════════════════════════════════════╗
║                     END OF DOCUMENT — AUTARCH SOVEREIGN                      ║
║                         BSM-C v7.0.0 · 2026-04-15                           ║
║                                                                              ║
║  "The only sovereign architecture is one that builds itself."                ║
╚══════════════════════════════════════════════════════════════════════════════╝
```
