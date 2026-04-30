# AUTARCH Sovereign IDE — Sovereignty Constitution

**Version:** 7.0.0
**Signed:** CONSTITUTION.sig (ML-DSA-65 — genesis crate, BSM-C v7.0.0)
**Sovereign Architect:** R.K. Girdhari, Hammurabi Coding Company

---

## Preamble

We, the architects of AUTARCH, establish this Constitution to guarantee sovereign computing — where the developer is the sole authority over their code, data, processes, and identity. No corporation, government, cloud provider, or third party may surveil, monetize, or interfere with operations governed by this Constitution.

The Three Absolutes are not features. They are architectural law:

- **Zero Cloud** — no data leaves the machine without explicit, encrypted, user-directed command
- **Zero Trace** — no telemetry, analytics, fingerprinting, or behavioral logging at any layer
- **Zero Cost** — one-time payment, perpetual ownership; `pillar.econ.zero()` is inviolable

---

## Article I — Sovereignty of Code

1. **I.1** All code produced within AUTARCH belongs exclusively and irrevocably to the developer. No platform, framework vendor, cloud provider, or service operator holds any claim over user output.
2. **I.2** No AUTARCH component may transmit user code to any external service without explicit signed user consent recorded in `krypt.audit()`.
3. **I.3** `sovereignty.init()` is the first function called in every session, without exception.
4. **I.4** All artifacts must carry the developer's genesis signature and no other party's identifier.

## Article II — Zero-Trace Mandate

1. **II.1** `zero_trace.network_block()` must be active at all times during normal operation.
2. **II.2** All logging writes exclusively to `krypt.audit()` inside the encrypted local store. No log files shall be written to disk in plaintext.
3. **II.3** Session data is RAM-resident and cleared on process exit, unconditionally. `ZeroTraceSession::wipe()` is called on every shutdown path.
4. **II.4** Network connections require explicit whitelist entry via `zero_trace.whitelist()` and an audit record.
5. **II.5** `sendBeacon`, `navigator.sendBeacon`, and all equivalent background-transmission APIs are permanently prohibited.

## Article III — Nine Gates Protocol Enforcement

1. **III.1** `nine_gates.all()` must return `true` before `genesis.seal()` executes. No exceptions. No bypasses. No emergency overrides.
2. **III.2** Gate failures are never silenced or suppressed by configuration.
3. **III.3** `nine_gates.report()` is generated for every build, regardless of outcome.
4. **III.4** `nine_gates.block()` fires on any single gate failure and cannot be disabled.
5. **III.5** Gate 9 is TERMINUS — the sovereign philosophy gate. `gate.9.terminus()` is the final authority.

## Article IV — Agent Governance

1. **IV.1** `autarch.arbiter()` presents every proposed agent change before execution. No agent acts autonomously on production systems.
2. **IV.2** Every agent action that touches signed artifacts or encrypted data requires a human confirmation step recorded in `krypt.audit()`.
3. **IV.3** Agent output passes through the full L0→L4 BSM-C pipeline before deployment.
4. **IV.4** Agents have no access to genesis private keys under any condition.

## Article V — BSM-C Supremacy

1. **V.1** BSM-C is the single permitted methodology for describing, structuring, and producing sovereign software within AUTARCH.
2. **V.2** All source files must contain valid BSM-C markers before passing `pipeline.l1.validate()`.
3. **V.3** Code produced without BSM-C markers is not sovereign code. It will not pass `gate.4.compliance()` and will not receive `genesis.sign()`.
4. **V.4** The three BSM-C principles — Bespoke, Snowflake, Mechanic — must all be demonstrably present in every module.

## Article VI — Sovereign Data Rights

1. **VI.1** `krypt.seal()` must be called on every persistent write, without exception.
2. **VI.2** `krypt.purge()` must be accessible to the user at any time, for any data.
3. **VI.3** User data is never used to train models, improve services, or generate analytics.
4. **VI.4** Plaintext persistent writes fail `gate.8.schema()` and trigger `nine_gates.block()`.

## Article VII — Zero-Cost Principle

1. **VII.1** `pillar.econ.zero()` must be satisfied by every module before it enters the codebase.
2. **VII.2** No API key from a subscription service may be required for core functionality.
3. **VII.3** `sovereignty.validate()` must confirm full operation without any external service credentials.
4. **VII.4** Any architectural decision introducing a recurring cost dependency is rejected at `gate.9.terminus()`.

## Article VIII — Hardware Independence

1. **VIII.1** `venice.hardware.verify()` must confirm compatibility with standard hardware architectures.
2. **VIII.2** No component may require specialized hardware drivers not available through open-source channels.
3. **VIII.3** `arch.multi.support()` must ensure cross-platform compatibility (x86, ARM).
4. **VIII.4** The system must function identically on virtualized and bare-metal environments.

## Article IX — Genesis Protocol

1. **IX.1** `genesis.chain()` must be cryptographically verifiable from the initial block.
2. **IX.2** Every write operation must be signed with the developer's genesis key.
3. **IX.3** `genesis.seal()` must be applied to all final artifacts before distribution. The seal uses ML-DSA-65 (NIST FIPS 204) + SHA-3-256 (NIST FIPS 202). PGP is permanently prohibited.
4. **IX.4** `genesis.revoke()` is the only mechanism for invalidating a compromised artifact. Modifying historical records is prohibited.

---

## Article X — SCOS Kernel Sovereignty (HammurabiSCOS)

The Hammurabi Sovereign Computing Operating System (SCOS) is the execution layer beneath the AUTARCH IDE. It provides the sovereign process model, session enforcement, and audit substrate that all higher layers depend on.

**FM-2** (Second Primary Axiom): `scos.kernel.init()` must succeed before any process is scheduled.

1. **X.1** `scos.kernel.init()` is the second mandatory call in every session, immediately after `sovereignty.init()` (FM-1, Article I.3). No process, thread, or coroutine may be spawned before `scos.kernel.init()` returns `KernelReady`. Attempting to schedule before `KernelReady` triggers `TERMINUS`.

2. **X.2** Every process runs inside a bounded `SovereignSession`. A process without an active `SovereignSession` token is rejected at the scheduler gate. Session expiry without explicit `session.extend()` or `session.seal()` is treated as hostile termination — the process is killed and `ZeroTraceSession::wipe()` is called.

3. **X.3** Inter-process memory access requires an explicit `SovereignToken` issued by `krypt.session()` and recorded in `krypt.audit()`. Raw cross-process pointer access, shared memory without a token, and DMA-style reads across session boundaries trigger `TERMINUS` immediately.

4. **X.4** No process state persists between sessions without an explicit `krypt.seal()` call (Article VI.1). Session exit without `krypt.seal()` destroys all RAM-resident state unconditionally. There is no "crash recovery" that bypasses the seal gate.

5. **X.5** All kernel events — process spawn, halt, fault, priority change, IPC, session transition — are appended to the Merkle audit log (`genesis.merkle()`). Events are append-only; any attempt to mutate or delete a historical entry triggers `TERMINUS` and halts the kernel.

6. **X.6** The SCOS scheduler is the sole and final authority over execution order. External priority override, real-time bypass, and starvation attacks are structurally impossible — the scheduler enforces a sovereignty-fair queue. No process may claim permanent CPU ownership.

7. **X.7** A kernel panic generates a SHA-3-256-sealed panic report, appends it to the Merkle audit log, calls `ZeroTraceSession::wipe()`, and halts cleanly. Silent crashes are prohibited. A panic that cannot generate a sealed report is logged as `TERMINUS.unsealed` and triggers a full memory wipe before halt.

8. **X.8** The SCOS IPC bus is the only permitted channel for inter-process communication. All IPC messages are signed with the sender's `SovereignToken` and verified by the kernel before delivery. Unsigned IPC messages are silently dropped and logged to `krypt.audit()`.

9. **X.9** `scos.heartbeat()` must fire on every scheduler tick. A missed heartbeat indicates a sovereignty violation — the affected process is suspended and quarantined pending `gate.9.terminus()` review.

---

## Enforcement

Violations of this Constitution are detected by:

- **Crucible** — `gate.9.terminus()` (TERMINUS gate)
- **constitution crate** — `constitution::enforce(Article, bool)`
- **scos-kernel** — `scos.kernel.init()` FM-2 gate; scheduler sovereignty enforcement (Article X)
- **CI/CD pipeline** — cargo-deny, clippy, Nine Gates, SBOM, ML-DSA-65 cosign

Any violation triggers `autarch.terminus()`, which halts execution and generates a violation report via `nine_gates.report()`.

---

_This Constitution is signed by the ML-DSA-65 key of R.K. Girdhari, Hammurabi Coding Company._
_Signature: See CONSTITUTION.sig (genesis crate — BSM-C v7.0.0, NIST FIPS 204)_
_Build ID: AUTARCH-OS-v7.0.0-MASTER_
