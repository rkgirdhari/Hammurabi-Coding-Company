# AUTARCH Sovereign IDE — E2E Roadmap
**Author:** R.K. Girdhari, Hammurabi Coding Company  
**Sovereign Architect Review Session:** 2026-04-28  
**Source Version:** 7.0.0 (Phase 1 validation track)

---

## Current State Audit

### ✅ Implemented & Functional
| Module | Role | State |
|---|---|---|
| `autarch-core/bsm_c` | BSM-C Compiler (L0→L4), lexer/parser/codegen (Rust+TS) | Complete |
| `autarch-core/ramg` | RAMemory + intent structures | Complete |
| `autarch-core/nine_gates` | Namespace registry | Complete |
| `accordion-be` | Axum backend, CRUD auto-gen, RBAC, Tower middleware | Complete |
| `krypt-db` (AES/Argon2) | AES-256-GCM, Argon2id, Honey Encryption, ZeroTraceSession | Complete |
| `crucible` | Nine Gates CLI validator (Gates 1–9) | Complete |
| `genesis` | ML-DSA-65 + Ed25519 + SHA-3-256 + rs_merkle audit log | Complete |
| `constitution` | Articles I–IX enforcement types + enforce() | Complete |
| `ramgenie` | Intent parser, RAMemory recall, Venice AI sandbox | Complete |
| `forge` | BSM markers (L2) → sovereign Rust workspace (L3) | Complete |
| `highway` | AI routing bus (toll gates, lanes, load balancer, signals) | Complete |
| `sdbp` | ZK Blind Auction Protocol, commitment/reveal scheme | Complete |
| `soul-garden` | Entity lifecycle (germination → incubation → compost) | Complete |
| `adhdai` | Burst scheduling, intent classifier (llama-3.3-70b) | Complete |
| `vanguard` | 30-agent registry, 6 divisions, AgentContext/Response | Registry Complete |
| `autarch-ide` | CLI IDE orchestrator (L0→L4 pipeline, `build`, `recall`, `pipeline status`) | CLI Complete |
| `origami-fe` (egui/eframe shell) | Native/WASM Rust GUI; legacy crate path remains `src-tauri` during migration cleanup | Shell Active |
| `origami-fe` (Scoreboard) | Nine Gates UI scoreboard component (tombstoned from React) | Tombstoned (needs Rust port) |
| CI/CD | Validation pipeline, SBOM, cosign signing, manual release gate | Complete |

### 🔴 Stubs / Not Yet Implemented (Hardware-Only — Requires Physical Device)
| Item | Module | Blocker | Software Workaround |
|---|---|---|---|
| TPM 2.0 real seal/unseal | `krypt-db/keys/tpm.rs` | `/dev/tpm0` + `tss-esapi` | ✅ `SoftwareTpmBridge` — ML-KEM-768+AES-256-GCM PCR-binding substitute (2026-04-27) |
| YubiKey PIV real sign/decrypt | `krypt-db/keys/yubikey.rs` | USB YubiKey 5 + `yubico-piv-tool` | ✅ `SoftwareYubiKeyBridge` — ML-DSA-65 sign + ML-KEM-768 decrypt substitute (2026-04-27) |
| eBPF BPF program load | `monitor/src/ebpf/mod.rs` | Linux + `CAP_BPF` | ✅ `UserspaceMonitor` + `SovereignEnclave<T>` — fully software (Article VII.3, no kernel features needed) |
| TEE attestation (SGX/SEV) | `krypt-db/src/tee.rs` | Intel SGX SDK / AMD KDS hardware | ✅ `SoftwareTeeAttestation` — ML-DSA-65+SHA3-256 attestation report substitute (2026-04-27) |
| ~~CONSTITUTION.sig~~ | ~~Repo root~~ | ✅ Ed25519 signed 2026-04-27; `sovereign.ed25519.pub` committed; `genesis boot` Gate 9 PASS | — |
| Vanguard `FORGE` agent logic | `vanguard/src/forge/forge_agent.rs:95` | BSM-C spec integration TODO | — |
| Vanguard `ORACLE` agent (Venice AI) | `vanguard/src/intelligence/oracle.rs:66` | Venice AI connection STUB | — |
| ~~`compile_bsm_c` IPC command~~ | ~~`origami-fe/src-tauri/src/ipc/commands.rs`~~ | ✅ Native path calls `autarch_ide::dev_boot()` + `IdePipeline` | — |
| ~~`validate_nine_gates` IPC command~~ | ~~`origami-fe/src-tauri/src/ipc/commands.rs`~~ | ✅ Wired; WASM path: accordion-be real crucible run (2026-04-27) | — |
| ~~`krypt_db_set` / `krypt_db_get` IPC commands~~ | ~~`origami-fe/src-tauri/src/ipc/commands.rs`~~ | ✅ Native path implemented | — |
| ~~`watch_workspace` watcher lifetime~~ | ~~`origami-fe/src-tauri/src/watcher.rs:140`~~ | N/A — origami-fe migrated to egui/eframe; Tauri IPC + watcher.rs are tombstoned; .bs file watching is a new egui feature if needed | — |
| Visual IDE panels | `origami-fe/src-tauri/src/ui/` | Not built; tombstoned React components removed | — |
| Genesis cosign verification | `genesis/src/verification.rs` | External `.cosign.sig` auditor path not yet wired (internal ML-DSA-65 seal verification ✅ 2026-04-27) | — |
| ~~ADHDAI < 340ms benchmark~~ | ~~`adhdai`~~ | ✅ Done 2026-04-27 (6 burst tests pass, all < 1ms) | — |

---

## Roadmap

### Phase I — IDE Wire-Up (origami-fe Visual IDE Core)
**Goal:** The IDE loads, you can write intent, trigger L0→L4, and see gate results — all in the native egui/eframe shell.

#### I-1. Fix IPC command stubs
- `compile_bsm_c`: Integrate `autarch-core::BsmCCompiler` directly (FFI-free, same process via Cargo dependency)
- `krypt_db_set` / `krypt_db_get`: Call `krypt-db` crate from `GlobalState`
- `validate_nine_gates`: Replace subprocess spawn with direct `crucible` crate call
- Fix `watch_workspace` watcher lifetime (store `RecommendedWatcher` in `GlobalState`)

#### I-2. Rust-native IDE UI panels (origami-fe ui/ module)
Port tombstoned React components to pure Rust egui views backed by Rust actor state:
- **IntentEditor panel**: textarea → fires `compile_bsm_c` on submit
- **PipelineStageBar**: L0→L1→L2→L3→L4 progress with live stage status
- **SovereigntyScoreboard**: port from `Scoreboard.tsx-Tombstone` → Rust HTML gen
- **FileTree panel**: `.bs` spec files + generated workspace files
- **AgentMonitor panel**: live Vanguard agent invocation log (RAM-only stream) ✅ egui telemetry stream implemented 2026-04-27
- **MemoryRecall panel**: `ramgenie::recall()` query interface
- **OutputConsole**: BSM-CODE markers, compile output, gate results
- **Layout shell**: sidebar + main + status bar (sovereignty score persistent display)

#### I-3. autarch-ide TUI (terminal UI)
- Add `ratatui` TUI mode to `autarch-ide` as an alternative to the egui/eframe shell
- For headless/server environments — same pipeline, visual progress bars

---

### Phase II — Pipeline Hardening (L0→L4 E2E Real Data)
**Goal:** Feed natural language intent → get a real sovereign Rust workspace compiled, validated, and signed.

#### II-1. Venice AI end-to-end validation
- Validate `VENICE_API_KEY` flow: `.env` (dev) → OS keyring (production)
- Test `ramgenie::intent::parse()` with real Venice AI responses
- Verify `qwen-2.5-coder-32b` code synthesis (L3) with complex intent inputs
- Benchmark ADHDAI intent classifier: must achieve < 340ms (llama-3.3-70b)
- Fix `ramgenie/src/intent/parser.rs` Venice unavailable error path

#### II-2. Forge workspace generation E2E
- Run `forge.compile()` against a real L2 crystal output and verify generated workspace compiles
- Validate generated workspace passes all Nine Gates out of the box
- Test both Rust and TypeScript codegen targets end-to-end

#### II-3. Genesis signing activation ✅ (2026-04-27)
- ✅ `CONSTITUTION.sig` — 64-byte Ed25519 binary detached signature over `CONSTITUTION.md`; `sovereign.ed25519.pub` committed; PGP fully removed
- ✅ ML-DSA-65 signs all artifacts via `SovereignIdentity::sign()` (NIST FIPS 204); Ed25519 retained for CONSTITUTION boot compat
- ✅ `genesis boot` Gate 9 (TERMINUS) PASS verified (exit code 0)
- Pending: Validate `genesis sign` produces verifiable `.cosign.sig` artifacts for external auditors
- Pending: Test Merkle log append + root verification loop (full round-trip)

#### II-4. Crucible Nine Gates — full coverage
- Run `cargo miri test --all` to complete Gate 6 (memory safety)
- Validate all 9 gates pass on the workspace itself (dogfood: AUTARCH validates AUTARCH)
- Add pre-commit hook that runs `crucible gate 9 ./` before every commit

#### II-5. Rate limiting + session isolation
- Validate accordion-be rate limiter (2 req/sec/core) under load
- Multi-user session isolation (ZeroTraceSession per request)
- Stress test: concurrent intent compilations

---

### Phase III — Hardware Sovereignty
**Goal:** Keys bound to hardware — no software-only fallback in production.

#### III-1. TPM 2.0 real integration
- Procure Linux test environment with `/dev/tpm0` (or `swtpm` for CI)
- Enable `tss-esapi` feature in `krypt-db/Cargo.toml`
- Implement real `TpmKeyManager::seal()` / `unseal()` with PCR binding
- Replace `TpmError::StubMode` with production path
- CI: add `swtpm` to Ubuntu test runner for automated TPM tests

#### III-2. eBPF syscall monitor
- Implement real BPF program load using `aya` on Linux
- Monitor: filesystem writes + network connections (Article II violation detection)
- Validate `CAP_BPF` grant in CI via `swtpm`/`sudo` runner
- Emit live Zero-Trace violation events to `origami-fe` AgentMonitor panel

#### III-3. YubiKey PIV integration
- Enable `yubikey` feature flag in `krypt-db`
- Implement `YubiKeyManager::sign()` / `decrypt()` via `yubico-piv-tool`
- Fallback chain: YubiKey → TPM → Argon2id (software KDF)
- Test on physical YubiKey 5 Series (PIV applet)

#### III-4. TEE attestation (future-gate)
- SGX/SEV attestation stub → production (requires hardware)
- Document TEE attestation flow in ARCHITECTURE.md

---

### Phase IV — Vanguard Intelligence (30 Agents Complete)
**Goal:** All 30 Vanguard agents are fully implemented, tested, and wired into the IDE pipeline.

#### IV-1. Complete Forge Division agents
- `FORGE` agent: wire BSM-C spec → `forge::compile()` → workspace generation
- `MASON`: module scaffolding from Nine-Gates-verified template
- `ANVIL`: dependency resolution (Article III sovereign deps only)
- `CRUCIBLE` agent: wrap `crucible::validate()` as a Vanguard invocation
- `KILN`: hot-reload BSM-C spec changes (via .bs watcher events)

#### IV-2. Complete Intelligence Corps agents
- `ORACLE`: wire Venice AI `qwen-2.5-coder-32b` (remove STUB comment, real API call)
- `CIPHER`: semantic encryption (encrypt intent before cross-agent routing via highway)
- `NEXUS`: agent mesh coordination (route complex intents to multi-agent chains)
- `PRISM`: multi-model intent decomposition (break 1 intent → N sub-intents)
- `LENS`: sovereignty pattern recognition (identify non-sovereign patterns in generated code)

#### IV-3. Complete remaining divisions (Judges, Protection, Capability, Field)
- Judges: `ARBITER` (sovereignty adjudication), `TERMINUS` (pipeline kill switch), `VERDICT` (final gate decision)
- Protection: `VEX` (anti-extraction shield), `AEGIS` (runtime sovereignty wrapper), `WRAITH` (stealth monitoring)
- Capability: `WEAVER`/`LOOM`/`THREAD`/`NEEDLE`/`BOBBIN` (context thread weaving)
- Field: `RECON`/`SCOUT`/`HERALD`/`ENVOY`/`PROXY`/`RELAY`/`SIGNAL`/`BEACON`/`VECTOR` (execution + routing)

#### IV-4. Highway integration with IDE
- Wire `highway` routing layer between origami-fe IPC → Vanguard dispatch
- Implement toll gate: rate limit + sovereignty check before each agent invocation
- Display live highway metrics (lane utilization, load balancer state) in AgentMonitor panel
- Implement `highway::signals` for real-time pipeline stage notifications to UI

---

### Phase V — Ecosystem & Developer Experience
**Goal:** Third parties can build on AUTARCH; BSM-C is available as an IDE extension.

#### V-1. BSM-C VSCode Extension
- Syntax highlighting for `.bs` spec files
- `crystallize` command: run `bsm-c compile` on save
- Nine Gates inline diagnostics (severity annotations in gutter)
- Snippet library for common intents (task, user, project entity schemas)
- Publish to VSCode Marketplace (verified sovereign publisher)

#### V-2. RAMG-CORE visual graph editor
- Visual drag-and-drop editor for BSM marker graphs (L2 stage)
- Nodes: BSM domains (ramgenie, forge, krypt, crucible, genesis)
- Edges: pipeline flow L0→L1→L2→L3→L4
- Export: generates `.autarch.yaml` schema + `.bs` spec file
- Integrate into origami-fe as a dedicated `Graph Editor` panel

#### V-3. AUTARCH Plugin Registry
- Sovereign plugin spec: must pass Nine Gates to be listed
- Plugin manifest format (`.autarch-plugin.yaml`)
- `crucible` plugin gate: validates plugin namespace isolation
- Registry API (accordion-be entity: `plugin`)
- `autarch-ide install <plugin>` command

#### V-4. SDBP + Soul-Garden surface in IDE
- IDE panel: `Data Broker` — create/manage SDBP blind auctions for code assets
- IDE panel: `Entity Lifecycle` — view soul-garden entity states (germination → active → compost)
- Wire `sdbp` blind auction protocol to `accordion-be` /api/v1/broker endpoint
- Soul-Garden lifecycle hooks trigger `crucible` gate checks at each lifecycle transition

#### V-5. Multi-language BSM-C targets
- Add Go codegen target (`CodegenTarget::Go`) in `autarch-core/bsm_c/codegen/`
- Add Python stub target (`CodegenTarget::Python`) — sovereignty-constrained subset
- Document multi-language target guide in ARCHITECTURE.md

#### V-6. ADHDAI v2
- Context-aware burst scheduling (awareness of current pipeline stage)
- Agent fatigue model (reduce burst rate when Vanguard agents are saturated)
- ADHDAI metrics panel in origami-fe

---

### Phase VI — Sovereign OS (Full Digital Sovereignty)
**Goal:** AUTARCH is not just an IDE — it is the operating layer for a sovereign digital ecosystem.

#### VI-1. Federated Merkle network
- Multiple AUTARCH nodes share Merkle roots via peer-to-peer sovereign protocol
- No BGP dependency — direct TLS mesh between sovereign nodes
- `genesis` Merkle log participates in federated root consensus
- Cross-node artifact verification (verify BSM-CODE markers from remote nodes)

#### VI-2. Regulatory certifications
- FDA 21 CFR Part 11: deploy validated system in GxP environment; assign `FDA_VALIDATION_ID`
- HIPAA: annotate PHI fields in entity schemas (`#[derive(PHIField)]` custom derive)
- SOX: integrate with corporate IAM for segregation of duties enforcement
- Formal audit engagement with certified third party

#### VI-3. Sovereign App Store
- AUTARCH-signed apps only (cosign + genesis Merkle proof required)
- App store powered by SDBP blind auction for app licensing/distribution
- Every app must achieve Sovereignty Score ≥ 80% (Nine Gates)
- `autarch-ide publish` command submits app to store

#### VI-4. Custom hardware reference design
- TPM 2.0 + TEE (SGX or SEV) integrated on a single sovereign compute board
- AUTARCH Compute Network: distributed sovereign compute using reference hardware
- No Intel ME / AMD PSP dependency in target design

#### VI-5. Open Sovereignty Alliance
- Published sovereign interoperability specification
- Cross-project BSM-C namespace compatibility standard
- AUTARCH Constitution as a reference model for other sovereign OS projects

---

## Technical Debt (Carry-Forward)
| Item | Priority | Owner Phase |
|---|---|---|
| TPM 2.0 real hardware (tss-esapi) | CRITICAL | Phase III (SoftwareTpmBridge is live substitute) |
| eBPF kernel load (CAP_BPF) | N/A | Resolved — Article VII.3 userspace-only mandate; UserspaceMonitor is the production path |
| ~~`compile_bsm_c` IPC stub~~ | ~~HIGH~~ | ✅ Done 2026-04-27 |
| ~~`krypt_db_set/get` IPC stubs~~ | ~~HIGH~~ | ✅ Done 2026-04-27 |
| Vanguard FORGE agent TODO | HIGH | Phase IV |
| Vanguard ORACLE stub | HIGH | Phase IV |
| ~~`watcher._watcher` lifetime~~ | ~~MEDIUM~~ | N/A — Tauri tombstoned, egui/eframe is active frontend |
| ~~CONSTITUTION.sig founder signature~~ | ~~MEDIUM~~ | ✅ Done 2026-04-27 |
| ~~ADHDAI < 340ms benchmark~~ | ~~MEDIUM~~ | ✅ Done 2026-04-27 (6 burst tests pass, all < 1ms) |
| `miri test` async compatibility | MEDIUM | Phase II |
| YubiKey PIV real hardware | LOW | Phase III (SoftwareYubiKeyBridge is live substitute) |
| TEE attestation real hardware | LOW | Phase VI (SoftwareTeeAttestation is live substitute) |

---

## Success Metrics (E2E IDE Definition of Done)
1. **L0→L4 in < 5 seconds**: Natural language intent compiles to a sovereign workspace that builds with `cargo build --all`
2. **Sovereignty Score 100%**: AUTARCH validates itself — `crucible validate ./` returns all 9 gates PASS
3. **Zero-Trace verified**: `cargo run --bin monitor -- check` reports COMPLIANT
4. **Signed artifact**: `genesis sign` produces verifiable cosign + Merkle proof
5. **Visual IDE**: All 8 origami-fe panels functional in the egui/eframe shell
6. **30 Agents live**: `AgentRegistry::initialise()` with all 30 Vanguard agents returning non-stub responses
7. **Hardware keys**: TPM seal/unseal passing CI with `swtpm`
8. **BSM-C extension published**: `.bs` files get syntax highlighting + diagnostics in VSCode
