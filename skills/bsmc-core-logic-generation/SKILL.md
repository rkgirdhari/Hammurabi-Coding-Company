---
name: bsmc-core-logic-generation
description: >
  The foundational sovereign engineering node for the Hammurabi Coding Company (HCC)
  stack. Use this skill whenever the user wants to design, architect, scaffold, or
  generate a new sovereign module, Rust crate, protocol, or system component following
  the BSM-C v7.0.0 (Bespoke-Snowflake-Mechanic-Coding) methodology.

  Invoke this skill on any of the following signals:
  - "generate BSM-C code / logic / scaffold for X"
  - "create a new sovereign crate / module / protocol"
  - "crystal markers for X"
  - "BSM-C pipeline for X"
  - "architect sovereign component"
  - "design a new AUTARCH crate"
  - "add a crate to the workspace"
  - "seed a new sovereign module"
  - Any request to build a new piece of AUTARCH OS

  This is Node 1 of the 99-node HCC Skill Taxonomy — the constitutional ruleset all
  downstream nodes inherit. Do not skip it when initializing sovereign engineering work.
---

# BSM-C Core Logic Generation

**Operating Motto:** *See a need, code a seed.*

This skill governs the full L0→L4 sovereign engineering pipeline used by Hammurabi
Coding Company to produce every crate, protocol, and module in the AUTARCH OS workspace.
It enforces zero-trace execution, post-quantum cryptographic integrity, and local-first
architecture at every stage.

---

## The BSM-C Philosophy

BSM-C is four interlocking principles applied in sequence to every engineering act:

| Pillar | Meaning | Engineering Expression |
|--------|---------|----------------------|
| **Bespoke** | Tailored exactly to this need — no generic boilerplate | Every struct, trait, and function is purpose-fit |
| **Snowflake** | Unique crystallization of intent — no two modules are identical | Crystal markers are generated fresh per intent |
| **Mechanic** | Systematic, reproducible engineering discipline | Nine Gates validation runs on every artifact |
| **Coding** | The actual sovereign Rust implementation | `#![forbid(unsafe_code)]`, SHA-3-256, ML-DSA-65 |

---

## The L0→L4 Pipeline

When generating any sovereign component, walk the user through all five levels. Never
skip a stage. Each level produces an artifact that feeds the next.

### L0 — Raw Intent
- Capture the natural-language problem statement
- Classify intent level (feature / protocol / kernel module / economic primitive)
- Identify the constitutional articles that govern this component (Articles I–X)
- Output: intent classification + governing articles

### L1 — Schema Crystallization
- Define the BSM-C namespace: `autarch.<crate>.<module>`
- Assign sovereignty domain: `infrastructure | economics | ui | kernel | analytics | compliance`
- Declare the Zero-Trace posture: `RAM_ONLY | DISK_ALLOWED | ENCRYPTED_DISK`
- Output: L1Schema struct definition in Rust

### L2 — Crystal Marker Sequence
- Generate the ordered BSM-CODE marker sequence for this component
- Every component carries at minimum: `sovereignty.init()`, `monitor.zero_trace()`, `snowflake.generate()`
- Add domain-specific markers from the registry below
- Output: `// BSM-CODE:` comment block at the top of each source file

### L3 — Forge Output (Rust Scaffold)
- Generate the complete Rust module skeleton
- Apply workspace-level mandates (see Constraints section)
- Produce: `Cargo.toml`, `src/lib.rs`, `src/main.rs` (if binary), `src/error.rs`
- Wire into the root `Cargo.toml` workspace members list

### L4 — Artifact Validation
- Run Nine Gates checklist (see Gates section)
- Apply Genesis signing if artifact is a release target
- Output: validation report + `genesis.sign()` marker if applicable

---

## BSM-CODE Marker Registry (Core Subset)

Use these markers in `// BSM-CODE:` comment blocks. Always place the block at the top
of each `.rs` file, immediately after the crate-level `#![...]` attributes.

```rust
// BSM-CODE: sovereignty.init()        — FM-1 boot gate, mandatory first call
// BSM-CODE: solo.maintain()           — enforce single-instance sovereignty
// BSM-CODE: monitor.zero_trace()      — Article II RAM-only enforcement
// BSM-CODE: memory.recall()           — RAMemory pattern lookup
// BSM-CODE: tailor.fit()              — bespoke developer adjustment hook
// BSM-CODE: snowflake.generate()      — unique provenance ID injection
// BSM-CODE: mechanic.calibrate()      — systematic engineering discipline gate
// BSM-CODE: bsm_c.crystallize()       — L1→L2 crystal marker emission
// BSM-CODE: forge.compile()           — L2→L3 workspace materialization
// BSM-CODE: crucible.validate()       — Nine Gates subprocess call
// BSM-CODE: genesis.sign()            — ML-DSA-65 + SHA-3-256 artifact signing
// BSM-CODE: pillar.econ.zero()        — zero SaaS dependency enforcement
// BSM-CODE: pillar.econ.roi()         — SDBP routing, offline ledger validation
// BSM-CODE: components.craft()        — egui widget scaffolder (origami-fe)
// BSM-CODE: highway.route()           — Five-Level Intelligence Stack IPC
// BSM-CODE: krypt.seal()              — AES-256-GCM + ML-KEM-768 encryption
// BSM-CODE: scos.axiom()              — SCOS Kernel Article X axiom enforcement
// BSM-CODE: vanguard.dispatch()       — Thirty Vanguard Agent dispatch
// BSM-CODE: sdbp.settle()             — 67/30/3 atomic settlement engine
```

For the active domain, select the applicable subset and arrange in dependency order
(sovereignty gates first, domain logic second, signing last).

---

## Zero-Trace Enforcement Rules (Article II)

Every generated module MUST comply with all of the following. Raise a Gate 9 violation
if any are breached:

1. **No `localStorage`, `IndexedDB`, `Firebase`, `sendBeacon`** — these are constitutional violations
2. **No external telemetry** — zero outbound data without explicit user-authorized Venice bridge
3. **RAM-only session state** — intermediate pipeline data lives in memory, wiped on `Drop`
4. **Disk writes require `--write` flag** — never write to disk implicitly
5. **No `.unwrap()` in production paths** — `#![cfg_attr(not(test), deny(clippy::unwrap_used))]`
6. **No `blake3`** — SHA-3-256 (NIST FIPS 202) is the mandated hash function
7. **No GPG/PGP** — ML-DSA-65 (NIST FIPS 204) is the mandated signature scheme

---

## Mandatory Workspace Constraints

Apply these to every generated `Cargo.toml` and `src/lib.rs`:

```toml
# Cargo.toml
[package]
edition = "2021"
rust-version = "1.83"

[profile.release]
lto = true
codegen-units = 1
opt-level = 3
strip = true
```

```rust
// src/lib.rs — mandatory crate-level attributes
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
```

---

## Nine Gates Validation Checklist (L4)

Before any artifact is considered complete, verify all nine gates. Gate 9 is a hard kill.

| Gate | Name | Check |
|------|------|-------|
| 1 | Type Safety | Compiles with `cargo check` — zero errors |
| 2 | Security Scan | No `unsafe`, no `unwrap` in non-test code |
| 3 | Dependency Integrity | All deps in `deny.toml` allowlist; no banned crates |
| 4 | Compliance | Zero-Trace posture declared and enforced |
| 5 | Performance Bounds | No unbounded allocations; no blocking in async paths |
| 6 | Memory Safety | Drop impls wipe secrets; no memory leaks in tests |
| 7 | API Contract | Public API documented; no breaking changes without version bump |
| 8 | Schema Conformance | BSM-C namespace registered; crystal markers present |
| 9 | Philosophy | No SaaS dependency; no external telemetry; sovereignty score ≥ 80% |

---

## Cryptography Stack (Apply to all new crates)

| Purpose | Algorithm | Crate |
|---------|-----------|-------|
| Post-quantum signatures | ML-DSA-65 (FIPS 204) | `ml-dsa 0.1.0-rc.8` |
| Post-quantum KEM | ML-KEM-768 (FIPS 203) | `ml-kem 0.3.0-rc.2` |
| Classical signatures (boot compat) | Ed25519 | `ed25519-dalek 2.1` |
| Symmetric encryption | AES-256-GCM | `aes-gcm` |
| Hashing | SHA-3-256 (FIPS 202) | `sha3` |
| Key derivation | Argon2id | `argon2` |

Only include what the crate needs. Do not add crypto deps speculatively.

---

## Output Format

When this skill executes, produce output in this exact sequence:

### 1. Intent Classification Block
```
INTENT:    <one-line description>
DOMAIN:    <infrastructure | economics | ui | kernel | analytics | compliance>
ARTICLES:  <Article I, Article II, ...>
ZT-POSTURE: <RAM_ONLY | DISK_ALLOWED | ENCRYPTED_DISK>
NAMESPACE: autarch.<crate>.<module>
```

### 2. BSM-CODE Marker Sequence
```rust
// BSM-CODE: sovereignty.init()
// BSM-CODE: monitor.zero_trace()
// BSM-CODE: <domain-specific markers in order>
// BSM-CODE: genesis.sign()
```

### 3. L3 Rust Scaffold
Produce all necessary files with correct structure. At minimum:
- `<crate-name>/Cargo.toml`
- `<crate-name>/src/lib.rs`
- `<crate-name>/src/error.rs`

### 4. Nine Gates Report
A pass/fail table for all nine gates with any violation details.

### 5. Workspace Integration Note
The exact line to add to the root `Cargo.toml` `[workspace] members` array.

---

## Examples

### Example 1 — New Protocol Crate

**Input:** "Seed a new sovereign protocol crate for tracking physical asset market velocity — Disney Lorcana, MTG, Rise TCG card collections."

**L0 Classification:**
```
INTENT:    Physical TCG asset market velocity tracker
DOMAIN:    analytics
ARTICLES:  Article II (Zero-Trace), Article IV (Nine Gates), Article IX (Genesis signing)
ZT-POSTURE: RAM_ONLY
NAMESPACE: autarch.asset-tracker.market-velocity
```

**L2 Markers:**
```rust
// BSM-CODE: sovereignty.init()
// BSM-CODE: monitor.zero_trace()
// BSM-CODE: memory.recall()
// BSM-CODE: snowflake.generate()
// BSM-CODE: mechanic.calibrate()
```

**L3 Output:** Generate `asset-tracker/` crate with market velocity structs, condition rating enum, price history RAM vault, and a `pub fn analyze(collection: &[CardEntry]) -> VelocityReport` function.

---

### Example 2 — New egui Component

**Input:** "Generate BSM-C scaffold for a sovereign egui widget that displays SDBP settlement metrics."

**L0 Classification:**
```
INTENT:    egui widget for SDBP 67/30/3 settlement display
DOMAIN:    ui
ARTICLES:  Article II (Zero-Trace), Article I (FM-1)
ZT-POSTURE: RAM_ONLY
NAMESPACE: autarch.origami-fe.components.settlement-tile
```

**L2 Markers:**
```rust
// BSM-CODE: sovereignty.init()
// BSM-CODE: monitor.zero_trace()
// BSM-CODE: components.craft()
// BSM-CODE: sdbp.settle()
// BSM-CODE: snowflake.generate()
```

**L3 Output:** Generate `settlement_tile.rs` with `SettlementTileState` struct, `new()`, and `pub fn show(ui: &mut egui::Ui, state: &mut SettlementTileState)` following the existing `component_crafter.rs` pattern.

---

## Triggering Notes

This skill should be consulted any time a new sovereign engineering artifact is being
created from scratch. It is also the correct entry point when a user asks "how should
I structure X" within the AUTARCH ecosystem. The downstream 98 skills specialize
this node — always establish the L0 intent and marker sequence here first, then hand
off to the domain-specific node (e.g., `sdbp-atomic-settlement-engine` for economics,
`egui-immediate-mode-rendering` for UI).
