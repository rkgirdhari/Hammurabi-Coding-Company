# AUTARCH OS — Changelog

All notable changes to AUTARCH OS are documented in this file.
Format: [Keep a Changelog](https://keepachangelog.com/en/1.0.0/)
Versioning: [Semantic Versioning](https://semver.org/spec/v2.0.0.html)

---

## [Unreleased]

### Planned
- TEE attestation (SGX/SEV) — `scripts/tee-attest.sh`
- Real TPM 2.0 integration (replacing stub in `krypt-db/src/keys/tpm.rs`)
- Full eBPF BPF program load (replacing stub in `monitor/src/ebpf/`)
- YubiKey PIV integration (`krypt-db/src/keys/yubikey.rs`)
- Visual IDE panels (origami-fe) — 8 Rust-native panels replacing tombstoned React components
- Vanguard `FORGE` / `ORACLE` agent full implementation
- Genesis Seal v1.5 regeneration (workspace hash update)

---

## [7.0.2] — 2026-04-27

### Added — Genesis Cryptographic Verification (Level 2 upgrade)
- **`genesis/src/verification.rs`** — `Verifier::verify_artifact_with_record()`: upgraded Level 2 from structural field-presence check to full ML-DSA-65 cryptographic verification; hex-decodes `record.ml_dsa_sig` + `record.ml_dsa_pubkey`, calls `krypt_db::verify_ml_dsa_standalone(&pk_bytes, sha3_hex.as_bytes(), &sig_bytes)` — message convention matches `Signer::sign_artifact()` (signs ASCII SHA-3-256 hex, NIST FIPS 204)
- **`genesis/src/verification.rs`** — `Verifier::verify_artifact_bytes()`: new standalone method accepting raw bytes + hex strings; no `ArtifactSignature` struct required — designed for external auditors receiving artifacts out-of-band
- **`genesis/src/lib.rs`** — `genesis::verify_artifact()`: free function wrapping `Verifier::verify_artifact_bytes()` exported from crate root; satisfies `[Unreleased]` roadmap item "genesis::verify_artifact() standalone ML-DSA-65 public-key verifier" ✅

### Added — Accordion-BE Real L2→L3 + Nine Gates (Phase I wiring)
- **`accordion-be/Cargo.toml`** — added `forge = { path = "../forge" }` and `crucible = { path = "../crucible" }` dependencies
- **`accordion-be/src/api/nlp_build.rs`** — replaced `synthesize_files()` stub with `forge_lib::Compiler::compile(&crystal, &project_name)` — real L2→L3 workspace generation (sovereign Cargo.toml, src/lib.rs, src/main.rs, marker-specific files, FORGE_NOTES.md); basic scaffold fallback preserved for `ForgeError::EmptyMarkers`
- **`accordion-be/src/api/nlp_build.rs`** — wired real Nine Gates: when `validate=true`, forge writes workspace to a UUID-keyed temp dir, `crucible::GateRunner::new(path, false).run_all().await` runs all 9 gates, temp dir is wiped immediately (Article II Zero-Trace); returns actual per-gate pass/fail with violations; `nine_gates_deferred()` fallback retained for forge write errors and scaffold path

### Fixed — Crucible Future Send Bound
- **`crucible/src/gates/mod.rs`** — `GateRunner::run_all()`: replaced `Vec<Box<dyn Fn(String) -> Pin<Box<dyn Future<...> + Send>>>>` (phase1_fns) with direct `run_phase1!` macro calls; `dyn Fn` without explicit `+ Send` made the entire future non-Send, blocking use from axum handlers

### Fixed — RamGenie CompilationLevel Type Mismatch
- **`ramgenie/src/intent/parser.rs`** — `parse_with_ai()` and Venice-keyed path: `classify_intent()` now returns `CompilationLevel` enum (not `String`); added `compilation_level_label(CompilationLevel) -> &'static str` helper to convert enum → short label ("L0"–"L4"); replaced `.unwrap_or_else(|_| "L1".to_string())` and `.trim().to_string()` call sites with type-correct equivalents

### Added — ADHDAI <340ms Benchmark Suite (Phase II validation)
- **`adhdai/src/burst.rs`** — 6 benchmark tests validating the 340ms latency budget (`LATENCY_BUDGET_MS = 340`):
  - `burst_start_under_340ms`: `BurstEngine::new()` + `start_burst()` completes in < 340ms
  - `burst_full_cycle_under_340ms`: `start_burst()` + `end_burst()` full cycle < 340ms; verifies history count and cleared current
  - `burst_json_serialization_under_340ms`: burst creation + `serde_json::to_string()` < 340ms
  - `burst_engine_state_transitions`: state machine correctness — none→active→completed, multi-burst accumulation
  - `burst_end_without_start_is_noop`: `end_burst()` with no active burst is a no-op (history_count stays 0)
  - `burst_start_overwrites_existing`: second `start_burst()` replaces active burst without appending to history
- All 8 adhdai tests pass (6 new + 2 existing throttler tests); Phase II roadmap item ✅

### Added — Software Hardware Workarounds (BSM-C v7.0.0 SovereigntyPoint 6.13.9-11)

Four hardware dependencies now have full software substitute implementations.
All workarounds are API-compatible with their hardware counterparts — call sites
need no changes when real hardware is wired in Phase III / Phase VI.

**TPM 2.0 → `SoftwareTpmBridge`** (`krypt-db/src/keys/tpm.rs`)
- `SoftwareTpmBridge::new()` creates an isolated ML-KEM-768 keypair — the "software PCR binding"
- `seal(plaintext)` → `TpmSealedBlob` (ML-KEM-768 + AES-256-GCM); equivalent to `TPM2_Seal`
- `unseal(blob)` recovers plaintext; blobs sealed by one instance cannot be unsealed by another (equivalent to PCR policy check); equivalent to `TPM2_Unseal`
- `TpmSealedBlob` is `Serialize/Deserialize` — callers can persist to OS keyring or krypt-db storage
- `SoftwareTpmBridge::is_software_mode() -> true`; swap for `TpmKeyManager` (tss-esapi) in Phase III
- 6 tests: roundtrip, cross-instance isolation, tampered AES ciphertext, tampered KEM ciphertext, software mode flag, JSON round-trip

**YubiKey PIV → `SoftwareYubiKeyBridge`** (`krypt-db/src/keys/yubikey.rs`)
- `SoftwareYubiKeyBridge::generate()` creates ML-DSA-65 signing + ML-KEM-768 encryption keypair
- `sign(data)` → ML-DSA-65 signature (replaces PIV RSA-2048/ECDSA-P256, `ykman piv sign --slot 9a`)
- `verify(data, sig)` → ML-DSA-65 standalone verification
- `seal_for_self(plaintext)` / `decrypt(blob)` → ML-KEM-768 key transport (replaces PIV RSA OAEP decrypt)
- `public_key_bytes()` / `encapsulation_key_bytes()` for key distribution
- `SoftwareYubiKeyBridge::is_software_mode() -> true`; swap for `YubiKeyManager` (yubico-piv-tool) in Phase III
- 8 tests: sign/verify roundtrip, tampered message, tampered signature, seal/decrypt roundtrip, cross-instance verify, cross-instance decrypt, software mode flag, non-empty public keys

**eBPF → `UserspaceMonitor` + `SovereignEnclave<T>`** (already complete, documented)
- `monitor/src/ebpf/mod.rs` — `EbpfMonitor::try_init()` returns `Err` (eBPF not used); `UserspaceMonitor` is the universal backend
- `monitor::SovereignEnclave<T>` (ML: `Zeroizing<T>`) — pure-software RAM isolation via Rust ownership + zeroize; replaces kernel eBPF isolation hooks
- Article VII.3: "The monitor shall be purely userspace and require no elevated privileges" — fully satisfied

**TEE (SGX/SEV) → `SoftwareTeeAttestation`** (`krypt-db/src/tee.rs`)
- `SoftwareTeeAttestation::new()` generates ML-DSA-65 attestation signing authority in RAM
- `attest()` → `AttestationCertificate`: nonce (32-byte OsRng), UNIX timestamp, BSM-C version, report SHA-3-256 self-hash, ML-DSA-65 signature over canonical JSON; equivalent to `sgx_get_quote()`
- `verify_certificate(cert)` — two levels: (1) SHA-3-256 self-hash integrity; (2) ML-DSA-65 sig over full report JSON; equivalent to `sgx_verify_report()`
- `AttestationCertificate` is `Serialize/Deserialize` — portable JSON format for external auditors
- `SoftwareTeeAttestation::is_software_mode() -> true`; swap for `HardwareTeeAttestation` (Intel DCAP / AMD KDS) in Phase VI
- 8 tests: cert structure, verify accepts valid, tampered signature, tampered sha3, tampered version, unique nonces, JSON round-trip, software mode flag

### Added — Genesis Seal File Cryptographic Verification
- **`genesis/src/verification.rs`** — `Verifier::verify_seal_file()`: upgraded from structural field-presence check to two-level ML-DSA-65 verification; Level 1 checks `aggregate_sha3`/`ml_dsa_sig`/`ml_dsa_pubkey` fields non-empty; Level 2 calls `krypt_db::verify_ml_dsa_standalone(&pk_bytes, agg_sha3.as_bytes(), &sig_bytes)` — message convention matches `GenesisSealer::seal_workspace()` which calls `identity.sign(aggregate_sha3.as_bytes())`

---

## [7.0.1] — 2026-04-27

### Fixed — Cryptographic Compliance
- **`krypt-db/src/keys/signing.rs`** — ml-dsa 0.1.0-rc.8 API alignment: removed non-existent `VERIFYING_KEY_SIZE`/`SIGNATURE_SIZE` constants from tracing logs; corrected `MlDsaVerifyingKey::decode()` return type (direct value, not `Option`); restored `MlDsaSignature::decode()` as `Option` guard; fixed non-ASCII em-dash byte literal (`—` → `--`)
- **`eduba-library/src/memory.rs`** — `SemanticVault::zeroize()`: removed `unsafe { entry.content.as_bytes_mut().zeroize() }` block; `String` implements `Zeroize` directly — no unsafe pointer needed (`#![forbid(unsafe_code)]` compliant)
- **`genesis/src/chain.rs`** — `RootHash` and `GenesisBlock` `Drop` impls: replaced two `unsafe { self.hash.as_mut_vec().zeroize() }` blocks with safe `String::zeroize()` calls
- **`vanguard/src/judges/arbiter.rs`** — `raise_dispute()`, `resolve_dispute()`, `open_disputes()`: replaced three production `Mutex::lock().unwrap()` calls with `.expect("disputes lock: poisoned by a prior thread panic")`
- **`s-shell/src/shell.rs`** — `boot_kernel()`: replaced post-`Some()` `.unwrap()` with `.expect("kernel_ready: assigned on the line above")`

### Fixed — Sovereignty Seal
- **`CONSTITUTION.sig`** — replaced 10-line PGP placeholder with a 64-byte Ed25519 binary detached signature over `CONSTITUTION.md`; produced by `cargo run -p genesis -- generate-keypair`
- **`sovereign.ed25519.pub`** — 32-byte raw Ed25519 ephemeral public key committed to workspace root
- Verified `genesis boot` Gate 9 (TERMINUS) PASS with the new `CONSTITUTION.sig` (exit code 0)

### Added — Production Safety Lints (Full Workspace)
- `#![cfg_attr(not(test), deny(clippy::unwrap_used))]` added to all 20 crates — full workspace coverage; `s-shell` retains stricter unconditional `deny`
- `#![forbid(unsafe_code)]` added to `genesis/src/lib.rs` — aligns genesis with workspace-wide policy
- Fixed 8 production `.unwrap()` calls discovered during lint rollout:
  - `accordion-be/src/main.rs` (3): `.parse().unwrap()` on static tracing directive strings → `.expect("static directive is always valid")`
  - `origami-fe/src-tauri/src/lib.rs` (3): same pattern → `.expect("static directive is always valid")`
  - `ramgenie/src/diem_gate.rs` (2): `self.session_path.as_ref().unwrap()` in `read_doc()` / `write_doc()` → `.ok_or_else(|| DiemGateError::Session*Error(...))?`

### Fixed — Documentation (PGP/GPG Purge Complete)
- `GOVERNANCE.md` — replaced 3 PGP/GPG references with ML-DSA-65 + Ed25519 equivalents; GPG commit signing requirement replaced with Nine Gates local validation
- `SECURITY.md` — security report process: removed "PGP-encrypt" instruction (Article IX.3 prohibition noted)
- `CONTRIBUTING.md` — removed "commits must be GPG-signed" requirement
- `docs/COMPLIANCE.md` — electronic signatures: PGP → ML-DSA-65 + Ed25519 (NIST FIPS 204/RFC 8032)
- `docs/KB/faq.md` — security FAQ: removed PGP-encrypt instruction
- `docs/deployment_config.md` — 3 stale references updated; CONSTITUTION.sig stub row marked ✅ signed
- `docs/ROADMAP.md` — Genesis GPG verification stub updated to reflect Ed25519 completion

### Added — S-Shell Test Suite (32 tests)
- **`s-shell/src/shell.rs`** — 9 tests: FM-1 `dev_boot()` success/failure, FM-2 kernel init/double-init-refusal, full-boot state reflection, degraded mode, `boot_kernel()` state transition, `halt_kernel()` teardown
- **`s-shell/src/commands/mod.rs`** — 19 tests: `parse_command()` all 13 variants including unknown/empty/error paths; `CommandResult` success/failure constructors
- **`s-shell/src/repl.rs`** — 6 tests: `expand_aliases()` all 4 canonical aliases, case-sensitive pass-through, unknown alias unchanged

---

## [7.0.0] — 2026-04-02

### Breaking — BSM-C v7.0.0 Constitutional Purge
- **Removed:** Tauri workspace dependency (`Cargo.toml`) — no web-standard GUI layer (§37.1 enforced at workspace level; `origami-fe/src-tauri` remains as Tauri 2.0 shell but no longer a shared workspace dep)
- **Removed:** PGP / GPG CLI signing — permanently prohibited (Article IX.3); replaced by ML-DSA-65 in all sign paths
- **Removed:** `blake3` crate — purged from all sovereign crates; SHA-3-256 is the sole hash standard (NIST FIPS 202)
- **Removed:** `sha2` crate — replaced by `sha3`
- **Removed:** React 18 / Vite from sovereign build identity (Tauri shell retains frontend scaffolding; all new UI targets pure Rust HTML generators)

### Added — Post-Quantum Cryptography (NIST compliance)
- `ml-kem = "0.3.0-rc.2"` (ML-KEM-768, NIST FIPS 203 / Kyber) — key encapsulation
- `ml-dsa = "0.1.0-rc.8"` (ML-DSA-65, NIST FIPS 204 / Dilithium) — digital signatures
- `sha3 = "0.10"` (SHA-3-256, NIST FIPS 202) — all hashing
- `signature = "2.2"` — shared signature trait layer
- `genesis::Signer` rewritten: ML-DSA-65 over SHA-3-256 hash of artifact; GPG CLI fully removed (GAP-4)
- `CONSTITUTION.sig` now uses ML-DSA-65 (self-signed in dev mode via `SovereignIdentity`)

### Added — HammurabiSCOS Kernel (`scos-kernel`)
- `SovereignKernel` — 4-state lifecycle: Uninitialized → Booting → Ready(KernelReady) → Terminated
- FM-2 axiom: `scos.kernel.init()` must succeed before any process is scheduled (CONSTITUTION Article X.1)
- `KernelReady` proof token — SHA-3-256 tamper-evident boot binding (passphrase + axiom clearance + session ID + timestamp)
- `AxiomChecker::verify_all()` — 9 Article X axioms verified at boot
- `SovereignScheduler` — sovereignty-fair queue, no starvation, no priority override (Article X.6)
- `SovereignSession` — bounded session with mandatory `krypt.seal()` on exit (Article X.2, X.4)
- `IpcBus` — signed IPC messages via `SovereignToken`; unsigned messages silently dropped (Article X.8)
- `scos.heartbeat()` — per-tick heartbeat; missed heartbeat quarantines the process (Article X.9)
- Article X panic handler — SHA-3-256 sealed panic report → Merkle log → `ZeroTraceSession::wipe()` → halt (Article X.7)
- Merkle audit log integration via `genesis_lib::MerkleLog` for all kernel state transitions (Article X.5)

### Added — S-Shell (`s-shell`)
- `s-shell` — HammurabiSCOS sovereign interactive terminal (REPL)
- Boot sequence: FM-1 (`sovereignty::init()` → `SovereignSession`) → FM-2 (`SovereignKernel::init()` → `KernelReady`) → REPL
- `--no-kernel` flag: degraded mode for headless/CI environments; `kernel boot` command available in REPL
- `--dev` flag: ephemeral Ed25519 key + self-signed CONSTITUTION for development
- Output formats: `text` (human) and `json` (machine/CI)
- `autarch-ide` boot API integration (`dev_boot` / `prod_boot`)

### Added — Constitution Article X (SCOS Kernel Sovereignty)
- Article X: HammurabiSCOS execution layer — 9 clauses (X.1–X.9)
- FM-2 (Second Primary Axiom): `scos.kernel.init()` before any process spawn
- Signed into CONSTITUTION.md v7.0.0 (ML-DSA-65)
- `constitution::enforce()` extended to cover Article X

### Changed — Workspace
- `Cargo.toml` workspace members: added `scos-kernel`, `s-shell`
- `Cargo.toml` workspace members: added `ramgenie`, `forge`, `autarch-ide`, `soul-garden`, `sdbp`, `highway`, `vanguard` (formalised from Phase α builds)
- `genesis.sign()` BSM-C pipeline stage uses ML-DSA-65 everywhere (Cargo.toml, `.autarch.yaml`, CI)
- `deny.toml` updated: `sha2` and `blake3` added to banned crates list

### Fixed
- `genesis::Signer::sign_artifact()` no longer shells out to `gpg` — pure Rust ML-DSA-65 (GAP-4)
- `krypt_db::SovereignIdentity` wires `SovereignIdentity::sign()` for ML-DSA-65 signing
- `audit_report.md` TPM/eBPF stubs documented as requiring human validation before production

---

## [6.0.0] — 2026-03-31

### Added — Extended Sovereign Ecosystem (Phase α)
- `ramgenie` — Intent parser + RAMemory recall + Venice AI sandbox (qwen-2.5-coder-32b / llama-3.3-70b)
- `forge` — L2→L3 workspace compiler: BSM markers → sovereign Rust workspace
- `autarch-ide` — L0→L4 CLI orchestrator (`build`, `recall`, `pipeline status` commands)
- `soul-garden` — Entity lifecycle (germination → incubation → active → compost)
- `sdbp` — Sovereign Data Bridge Protocol: ZK Blind Auction, commitment/reveal scheme
- `highway` — AI Inference Bus: A2A relay, load balancer, toll gates, lane signals
- `vanguard` — 30-agent registry, 6 divisions (Judges, Protection, Forge, Capability, Intelligence, Field); `AgentContext` / `AgentResponse` types; `AgentRegistry::initialise()`

### Changed
- `origami-fe` expanded to 14 IPC commands; GlobalState actors wired to `ramgenie` + `krypt-db`
- `.bs` workspace watcher integrated into `origami-fe/src-tauri/src/watcher.rs`
- Vanguard `FORGE` and `ORACLE` agents scaffolded (logic stubs — tracked in ROADMAP)

---

## [4.0.0] — 2026-03-29

### Added — Workspace Foundation (Steps 1-14)
- Rust workspace with 9 crates: `autarch-core`, `accordion-be`, `origami-fe`, `krypt-db`, `adhdai`, `crucible`, `genesis`, `monitor`, `constitution`
- `CONSTITUTION.md` — Articles I-IX Sovereignty Constitution
- `deny.toml` — cargo-deny: GPL blocks, advisory blocks, crate bans

### Added — Constitution & Governance
- `constitution` crate: `Article` enum, `SovereignError`, `SecretLoader` (OS keyring)
- `constitution::enforce(Article, bool)` — returns `Result<SovereignError>` (no panic)
- `ConstitutionGuard::verify_no_hardcoded_secrets()` — detects AWS/OpenAI/Slack key prefixes

### Added — Nine Gates (crucible)
- `crucible validate ./` CLI — runs all 9 gates, colored report, JSON output mode
- Gate 1: type safety scan (`.unwrap()`, `Box<dyn Any>`)
- Gate 2: security scan (hardcoded passwords, `unimplemented!()`)
- Gate 3: dependency integrity (Cargo.lock present, forbidden crates)
- Gate 4: compliance check (license fields, GPL detection)
- Gate 5: performance bounds (blocking sleep in async)
- Gate 6: memory safety (`unsafe` without `// SAFETY:` comment)
- Gate 7: API contract (public functions without doc comments)
- Gate 8: schema conformance (API structs without `Serialize`/`Deserialize`)
- Gate 9: philosophy — 16 Zero-Trace patterns blocked across JS/TS/Rust

### Added — Krypt.DB
- AES-256-GCM cipher with Argon2id key derivation (`zeroize` on drop)
- Honey Encryption (`ChaCha20Rng`-based decoy generation)
- RAM-only session store (`ZeroTraceSession`)
- Encrypted SQLite backend
- TPM 2.0 stub (`krypt-db/src/keys/tpm.rs`) — `TpmError::StubMode` without hardware

### Added — Axum Backend (Accordion.BE)
- `POST /api/v1/compile` — BSM-C compiler endpoint
- `POST /api/v1/validate` — Nine Gates validation
- `GET /api/v1/storage` — Krypt.DB status
- `POST /api/v1/auth` — Accordion-BE server-side auth
- `GET /health` — sovereignty health check
- Zero-Trace middleware (strips tracking headers)
- CORS: `localhost:5173` + `tauri://localhost` only
- `constitution::enforce(Article::I)` in auth middleware

### Added — Tauri Frontend (Origami.FE)
- Tauri 2.0 + React 18 + Vite 5
- Zero-Trace: no `localStorage` in any component
- `Scoreboard.tsx` — Sovereignty Score dashboard (RAM-only state)
- `capabilities/default.json` — no network, no clipboard, encrypted FS only

### Added — BSM-C Compiler
- L0 Intent → L4 Binary pipeline: Lexer → Parser → Semantic → Codegen
- Rust + TypeScript codegen targets
- 45-namespace registry
- Venice AI integration (qwen-2.5-coder-32b / llama-3.3-70b)
- LLM sandbox — whitelist-only prompts, AST validation before use

### Added — Genesis (Signing & Provenance)
- `genesis sign` — PGP artifact signing via GPG CLI
- Append-only Merkle audit log (`rs_merkle`)
- `genesis verify` — detached signature verification
- `genesis log` / `genesis root` — audit trail inspection

### Added — Monitor (eBPF + Userspace)
- eBPF stub (aya) — logs "CAP_BPF required" without capability
- Userspace fallback — `/proc` polling on Linux, platform-native elsewhere
- `monitor check` CLI — reports active backend

### Added — CI/CD
- `validate.yml` — fmt, build, clippy, test, cargo-deny, Nine Gates, SBOM, cosign
- `build.yml` — cross-platform matrix (Linux/macOS/Windows)
- `manual.yml` — human-gated production release (dual confirmation required)
- `docs.yml` — GitHub Pages deployment
- `dependabot.yml` — weekly Cargo/npm/Actions updates
- `validate.sh` — local pipeline runner

### Added — Scripts
- `scripts/secure_get.sh` — OS keyring wrapper (macOS/Linux/Windows)
- `scripts/release.sh` — validate → build → sign → SBOM → tag
- `scripts/rollback.sh` — verify tag signature → checkout → rebuild
- `scripts/sign-artifacts.sh` — sign all binaries + update Merkle log
- `scripts/update-merkle.sh` — append artifact hash to genesis log

### Added — Documentation
- `README.md`, `CONSTITUTION.md`, `SECURITY.md`, `CONTRIBUTING.md`
- `LICENSE` (AUTARCH-Sovereign-1.0)
- `GOVERNANCE.md` — release manager, key rotation, voting
- `docs/ARCHITECTURE.md`, `docs/COMPLIANCE.md`, `docs/ROADMAP.md`
- `docs/KB/` — troubleshooting, FAQ, sovereignty score guide

---

*AUTARCH Sovereign OS — Hammurabi Coding Company (R.K. Girdhari)*
