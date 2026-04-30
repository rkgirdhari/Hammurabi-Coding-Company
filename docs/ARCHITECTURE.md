# AUTARCH OS — Architecture

**Version:** 7.0.1 (Sovereign Build — BSM-C v7.0.0)
**Author:** R.K. Girdhari, Hammurabi Coding Company

---

## System Overview

```text
┌─────────────────────────────────────────────────────────────────────┐
│                    AUTARCH OS v7.0.1 — Sovereign Build               │
│              Sovereign Digital Eco-System OS (BSM-C v7.0.0)         │
├─────────────────────────────────────────────────────────────────────┤
│  origami-fe — Sovereign UI Composition System                       │
│  ──────────────────────────────────────────────────────────         │
│  §37.1 No JS Execution Runtime — Philosophy Gate PASS               │
│  §37.2 WASM / SMC (Sovereign Machine Code) Render Engine            │
│  §37.3 Origami-Native Routing — Hash Anchors (#/page) 65+ sections  │
│  §37.4 Origami-Meta — Per-Route Title / Description / Open Graph    │
│  §37.5 PWA Install Manifest — Origami-Native (no CDN dependency)    │
│  §38.1 sitemap.xml generation via BSM-C Plugin                      │
│  §38.2 robots.txt — all crawlers allowed                            │
│  §38.5 Public routes vs Admin routes (/admin/*)                     │
│  Configuration as Physics (6.13.13) · Fold Stack (6.13.16)         │
│  Edge-Autonomy WASM (6.13.6) · Fractal CRDT Sink (6.13.8)          │
├─────────────────────────────────────────────────────────────────────┤
│  accordion-be — Sovereign Backend Engine                            │
│  ──────────────────────────────────────────────────────────         │
│  §39.1 Sovereign API & Logic Handler — No REST/SQL/HTTP conventions │
│  §39.2 Direct Memory Protocol — Sovereign Bus internal comms        │
│  §39.3 Server-Side Auth — No localStorage, no client-side tokens    │
│  §39.4 Admin Route Guard — /admin/* protected by Accordion-BE       │
│  §39.5 Philosophy Gate PASS — Local-first auth, no external providers │
│  §40.1 Konjure LLM Orchestration Engine in Sovereign Pipeline       │
│  §40.3 RAMG-CORE (R1) integrated with Accordion-BE runtime          │
│  §40.4 Zero-Trace Forensic Output Protocol on every response        │
│  Accordion Fold: lazy-unfold on demand · Krypt.DB encrypted I/O     │
├─────────────────────────────────────────────────────────────────────┤
│  autarch-core (BSM-C 6.13 Sovereign Compiler)                       │
│  ─────────────────────────────────────────────────────────          │
│  BSM-C Compiler: L0 Intent → L4 Binary                             │
│  Crystal Engine (L1→L2) · Snowflake Injection (6.13.1)             │
│  SovereigntyPoints[21] · Deterministic Seal (6.13.12)              │
│  Nine Gates gauntlet · Hermetic eTEE build (6.13.4)                │
│  Polymorphic Engine (6.13.10) · AST Surgical Verify (6.13.17)      │
│  Early AST Graph Hooks (6.13.20) · RAMG-CORE identity              │
├─────────────────────────────────────────────────────────────────────┤
│  adhdai                        │  vanguard                          │
│  ───────────────────────       │  ───────────────────────────       │
│  Burst Engine                  │  Thirty Vanguard agents            │
│  30-word → JSON spec           │  Div 1: Judges (Arbiter/Terminus)  │
│  Hydration-Trigger (6.13.7)    │  Div 2: Protection (Vex/Aegis)     │
│  Context Hydration sweep       │  Div 3: Forge (Mason/Anvil/Kiln)   │
│                                │  Div 4: Capability (Weaver/Loom)   │
│                                │  Div 5: Intelligence (Oracle/Prism)│
│                                │  Div 6: Field Operators            │
├─────────────────────────────────────────────────────────────────────┤
│  krypt-db  ◀── SECURITY WRAPPER FOR ALL CRATES                      │
│  ─────────────────────────────────────────────────────────          │
│  AES-256-GCM + Argon2id        │  Honey Encryption (decoys)         │
│  ZeroTraceSession (RAM-only)   │  ML-KEM-768 key encapsulation      │
│  Hyper-Purge on terminate      │  SovereignIdentity (dual-sign)     │
│  Ed25519 + ML-DSA-65 signing   │  Providence Engine — lineage chain │
├─────────────────────────────────────────────────────────────────────┤
│  scos-kernel (HammurabiSCOS Kernel — FM-2)                          │
│  ─────────────────────────────────────────────────────────          │
│  Uninitialized→Booting→Ready→Terminated state machine               │
│  KernelReady proof token (SHA-3-256, passphrase+axiom+session+ts)   │
│  9-axiom Article X boot check  │  Sovereignty-fair scheduler        │
│  IpcBus: signed messages only  │  Heartbeat quarantine monitor      │
├─────────────────────────────────────────────────────────────────────┤
│  s-shell (Sovereign REPL)      │  eduba-library (Semantic Vault)    │
│  ───────────────────────       │  ───────────────────────────       │
│  FM-1+FM-2 two-axiom boot      │  RAM-only semantic code memory     │
│  --no-kernel degraded mode     │  SHA-3-256 content-addressed store │
│  Text + JSON output formats    │  zeroize() on session end (Art. II)│
├─────────────────────────────────────────────────────────────────────┤
│  forensics / audit-ledger      │  genesis (Provenance)              │
│  ───────────────────────       │  ───────────────────────────       │
│  Tamper-Evident Black Box      │  ML-DSA-65 + Ed25519 signing       │
│  Forensic-Chain                │  Providence Engine                 │
│  SHA-3-256 Merkle audit log    │  Source Attribution Ledger         │
│  SHA-3-256 per state change    │  Pattern Storage → Vault entry     │
├─────────────────────────────────────────────────────────────────────┤
│  constitution                                                       │
│  ─────────────────────────────────────────────────────────          │
│  Articles I-IX enforcement     │  SovereignError types              │
│  Nine Canonicles (R9 Filter)   │  enforce(Article, bool)            │
│  Sovereign-Refusal (6.13.9)    │  OS Secret Loader                  │
├─────────────────────────────────────────────────────────────────────┤
│  crucible (Nine Gates)         │  highway (Inference Bus)           │
│  ───────────────────────       │  ───────────────────────────       │
│  Gate 1–9 validation           │  A2A relay · load balancer         │
│  Gate 9: TERMINUS Hard-Kill    │  Toll gates · signals              │
│  Sovereign-Refusal refuse()    │  Muscelii P2P mesh                 │
├─────────────────────────────────────────────────────────────────────┤
│  soul-garden (Digital Factory) │  sdbp ($VVV Economy)               │
│  ───────────────────────       │  ───────────────────────────       │
│  Recursive Genetic Protocol    │  Sovereign Data Bridge Protocol    │
│  Child model synthesis         │  Blind RFP · 90/10 settlement      │
│  Recursive Audit Lock (6.13.18)│  Third-System Attest (6.13.21)     │
│  CMTL — Modal Identity (6.13.19)│ Hourglass HalfLife (6.13.11)     │
├─────────────────────────────────────────────────────────────────────┤
│  monitor                                                            │
│  ─────────────────────────────────────────────────────────          │
│  eBPF (aya) — Linux + CAP_BPF  │  Userspace fallback               │
│  Filesystem watch              │  Network watch                     │
│  RAM-only event log            │  ZTP Scan (Zero-Trace compliant)   │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Nine Gates Pipeline (BSM-C v7.0.0)

```text
Intent Source (L0 Wish — RamG Core 4.0 signed)
     │
     ▼
┌──────────────┐   ┌──────────────┐   ┌──────────────┐
│    Gate 1    │──▶│    Gate 2    │──▶│    Gate 3    │
│   Identity   │   │Constitutional│   │  Taxonomic   │
│ RamG Handshake│  │  R9 Filter   │   │ BSM-CODE Chk │
│gate.1.ident()│   │gate.2.const()│   │gate.3.taxon()│
└──────────────┘   └──────────────┘   └──────────────┘
       │                  │                  │
       ▼                  ▼                  ▼
┌──────────────┐   ┌──────────────┐   ┌──────────────┐
│    Gate 4    │   │    Gate 5    │   │    Gate 6    │
│    Fact      │   │  Zero-Trace  │   │  Resource    │
│ Verification │   │  ZTP Scan    │   │ Equilibrium  │
│gate.4.fact() │   │gate.5.ztp()  │   │gate.6.res()  │
└──────────────┘   └──────────────┘   └──────────────┘
       │                  │                  │
       ▼                  ▼                  ▼
┌──────────────┐   ┌──────────────┐   ┌──────────────┐
│    Gate 7    │   │    Gate 8    │   │    Gate 9    │
│  Crypto      │   │ Evolutionary │   │   TERMINUS   │◀── HARD-KILL
│  Multi-Sig   │   │  Stability   │   │ The Executor │
│gate.7.msig() │   │gate.8.chare()│   │gate.9.term() │
└──────────────┘   └──────────────┘   └──────────────┘
                                             │
                                         ALL PASS
                                             │
                                             ▼
                                  Sovereign Signature Applied
                                  genesis.seal() executes
```

---

## BSM-C v7.0.0 Compilation Pipeline

```text
L0: Raw Intent (natural language / voice / sketch)
        │ CMTL: Cross-Modal Translation → Intent Vector lock
        │ Context Hydration: Knowledge Graph warm-start (6.13.7)
        │ Early AST Hook: JIT graph written to CRDT Sink (6.13.20)
        ▼
L1: Structured Intent (.autarch.yaml schema)
        │ Crystal Engine: schema → ordered BSM marker sequence
        │ Konjure Orchestrator: routes to relevant Vanguard agents
        ▼
L2: BSM-CODE Marker Stream (600+ namespace taxonomy)
        │ BSM-C Lexer · Snowflake Injection (6.13.1)
        ▼
L3: AST + Semantic Analysis
        │ BSM-C Parser → Tree-sitter AST Surgery (6.13.17)
        │ Venice AI: qwen-2.5-coder-32b synthesis (sandboxed)
        │ Polymorphic Engine: silicon-optimised mutation (6.13.10)
        ▼
L4: Generated Code (Rust or TypeScript)
        │ Hermetic eTEE build (6.13.4)
        │ Deterministic hash check (6.13.2 / 6.13.12)
        │ SHA-3-256 Attestation → Vault Entry
        │ License Gate scan
        │ Providence Engine: lineage stamp
        │ Nine Gates gauntlet (Gate 1–9)
        │ ML-DSA-65 genesis.seal() (BSM-C v7.0.0)
        ▼
    Sovereign Binary (BSM-CODE:namespace:sha3-256-hash)
        │ Forensic-Chain: SHA-3-256 committed to Audit Ledger
        │ Pattern Storage: abstract logic extracted for child models
        ▼
    Deployment (Fold-State: Unfolded) — Edge-Autonomous WASM fallback ready
```

---

## Key Design Decisions

### Origami-FE — Sovereign UI Composition System (§37–38)

Origami-FE is a WASM/GUI Folding Frontend with a pure Rust render path. Philosophy
Gate PASS means no web runtime exists in the process at all.

- **§37.1** No JS Execution Runtime — zero npm, zero bundler, zero node_modules
- **§37.2** WASM / SMC Render Engine — pure Rust compiled to Sovereign Machine Code
- **§37.3** Origami-Native Routing — hash-based anchors (`#/page-name`) for 65+ sections
- **§37.4** Origami-Meta — per-route title, description, and Open Graph tags in Rust
- **§37.5** PWA Install Manifest — Origami-Native, no CDN dependency
- **§38.1** sitemap.xml generated at build time via BSM-C Plugin
- **§38.2** robots.txt — all crawlers allowed, zero tracking pixels
- **§38.3** SEO routing — hash anchors `#/page-name` for all 65+ content sections
- **§38.4** Onboarding page (`/get-started`) — PWA install flow, no CLI commands required
- **§38.5** Navigation: public routes vs admin routes; all admin paths under `/admin/*`

All UI state is derived from Substrate State variables (Physics-UI-Link 6.13.13).
No Ghost-UI states. No localStorage. No IndexedDB. No client-side token storage.

### Accordion-BE — Sovereign Backend Engine (§39–40)

Accordion-BE uses a Direct Memory Protocol and Sovereign Bus for all internal
communication. External auth providers are explicitly prohibited.

- **§39.1** Sovereign API & Logic Handler — no REST/SQL/HTTP conventions
- **§39.2** Direct Memory Protocol — Sovereign Bus replaces HTTP for internal comms
- **§39.3** Server-Side Auth — all tokens server-side only; no localStorage, no client tokens
- **§39.4** Admin Route Guard — `/admin/*` protected exclusively by Accordion-BE
- **§39.5** Philosophy Gate PASS — local-first auth only, no external auth provider
- **§40.1** Konjure LLM Orchestration Engine embedded in the Sovereign Pipeline
- **§40.2** Accordion/Origami Bus replaces REST/HTTP for all internal routing
- **§40.3** RAMG-CORE (R1) integrated directly with Accordion-BE runtime
- **§40.4** Zero-Trace Forensic Output Protocol on every response — audit-ledger committed

Schema-driven: `.autarch.yaml` → auto-generates entity routes (the Accordion fold).
Krypt.DB wraps every persist call — AES-256-GCM at the storage boundary.
All secrets via OS keyring — no plaintext env vars in production.

### Why ring + aes-gcm over OpenSSL?

- `ring`: Rust-native, BoringSSL-based, FIPS-auditable
- `aes-gcm`: Pure Rust, no C FFI
- `argon2`: OWASP recommended KDF (2024)
- Article V — sovereign crypto stack, no proprietary blobs

### Why in-memory Merkle (rs_merkle)?

- Append-only by construction
- Root hash detects any tampering
- No external Blockchain/DLT dependency — sovereign by design

### Cryptographic Stack (BSM-C v7.0.0)

| Primitive | Crate | Standard | Purpose |
|-----------|-------|----------|---------|
| ML-DSA-65 | `ml-dsa 0.1.0-rc.8` | NIST FIPS 204 | Post-quantum signatures (PRIMARY) |
| ML-KEM-768 | `ml-kem 0.3.0-rc.2` | NIST FIPS 203 | Post-quantum key encapsulation |
| Ed25519 | `ed25519-dalek` | RFC 8032 | Classical signing (CONSTITUTION boot compat) |
| AES-256-GCM | `aes-gcm` | NIST FIPS 197 | Symmetric encryption (krypt-db) |
| Argon2id | `argon2` | RFC 9106 | Key derivation (krypt-db) |
| SHA-3-256 | `sha3` | NIST FIPS 202 | All hashing — sha2 and blake3 purged |

**Permanently prohibited (Article IX.3 / deny.toml):** PGP/GPG, `blake3`, `sha2`, `ring`, `openssl`, YubiKey hardware (Phase III stub only), any C FFI cryptographic dependency.

`#![forbid(unsafe_code)]` is enforced workspace-wide — zero `unsafe` blocks in production paths.
