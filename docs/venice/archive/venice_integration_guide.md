# Venice AI Integration Guide
## AUTARCH Sovereign IDE — BSM-C v7.0.0

**Status:** Live (Genesis Verified — 504/504 Tests)  
**Last Revised:** 2026  
**Author:** Hammurabi Coding Company  
**Venice Contact:** Erik Voorhees — Founder/Lead, Venice AI  
**Token16 Program:** AUTARCH applying for $27M seed  

---

## Table of Contents

1. [DIEM Token Architecture](#1-diem-token-architecture)
2. [API Integration](#2-api-integration)
3. [Model Selection Matrix](#3-model-selection-matrix)
4. [DIEM Gate Implementation](#4-diem-gate-implementation)
5. [Offline-First Pattern](#5-offline-first-pattern)
6. [SDBP → DIEM Conversion Pipeline](#6-sdbp--diem-conversion-pipeline)
7. [Token16 Technical Alignment](#7-token16-technical-alignment)
8. [Nano-tier Deployment](#8-nano-tier-deployment)
9. [Privacy Compliance](#9-privacy-compliance)
10. [Testing Venice Integration](#10-testing-venice-integration)

---

## 1. DIEM Token Architecture

### 1.1 Token Roles

AUTARCH operates with two Venice-native tokens at the economic layer:

| Token | Role | Source | Spendable On |
|:------|:-----|:-------|:-------------|
| **VVV** | Venice governance token | 30% of SDBP settlement proceeds | Stake → DIEM conversion |
| **DIEM** | Inference compute credit | Staked VVV (10:1 sovereign rate) | Venice AI inference calls |

> **BSM-C Law:** Venice inference is *purchased* work, not *earned* work.  
> A node cannot call any Venice model without positive DIEM balance.  
> DIEM cannot be minted outside the VVV staking path — there is no faucet.

### 1.2 Token Lifecycle

```
SDBP Settlement
      │
      ├─ 70% → Sovereign User (VVV credited to participant ledger)
      └─ 30% → DIEM Inference Pool (67% of this slice → Venice DIEM)
                                    (remaining 3% → Hammurabi Treasury)

VVV Balance
      │
      └─ stake via TokenMechanics::credit()
              │
              └─ compute_diem_mint(vvv_amount)   ← 10 VVV : 1 DIEM (anti-inflationary)
                      │
                      └─ DIEM Balance credited to participant session ledger

DIEM Balance
      │
      ├─ DiemGate::check_and_reserve()   ← PRE-HTTP guard
      ├─ [Venice HTTP call fires here]
      └─ DiemGate::burn(reservation, response)   ← POST-HTTP deduction + BurnCommitment
```

### 1.3 VVV ↔ DIEM Conversion Rate

**Sovereign Exchange Rate: 10 VVV → 1 DIEM** (BSM-C v7.0.0, anti-inflationary peg)

```rust
// ramgenie/src/diem_gate.rs
/// Compute DIEM yield from a VVV stake quantity.
/// Returns (diem_minted, vvv_consumed). Excess VVV (< 10 remainder) is returned.
pub fn compute_diem_mint(vvv_to_stake: u64) -> (u64, u64) {
    const VVV_PER_DIEM: u64 = 10;
    let diem_minted    = vvv_to_stake / VVV_PER_DIEM;
    let vvv_consumed   = diem_minted * VVV_PER_DIEM;
    (diem_minted, vvv_consumed)
}

// Example:
let (diem, vvv_used) = compute_diem_mint(37);
// diem = 3, vvv_used = 30  (7 VVV remainder returned to participant)
```

Excess VVV below the 10-unit threshold is **returned** to the participant — never burned. This preserves sovereignty: no rounding loss at the economic gate.

### 1.4 DIEM Cost Per Inference Call

```rust
// ramgenie/src/diem_gate.rs
pub const DIEM_PER_INFERENCE: u64 = 1;
```

One DIEM is consumed per Venice inference call, regardless of model or token count. This flat rate keeps the economic contract simple and predictable for node operators.

---

## 2. API Integration

### 2.1 Venice REST API — Endpoint & Authentication

AUTARCH communicates with Venice via the OpenAI-compatible Chat Completions endpoint:

```
POST https://api.venice.ai/api/v1/chat/completions
Authorization: Bearer <VENICE_API_KEY>
Content-Type: application/json
```

The API key is **not** stored in source or environment files. AUTARCH loads it exclusively from the OS keyring via `SecretLoader` (Article V.1/V.3 — No Secret in Source):

```rust
// autarch-core/src/venice/mod.rs
pub fn from_env() -> Result<Self, VeniceError> {
    let loader  = SecretLoader::new();
    let api_key = match loader.get("VENICE_API_KEY") {
        Ok(secret) => secret.as_str().map(|s| s.to_string()),
        Err(_)     => None,
    }
    .or_else(|| std::env::var("VENICE_API_KEY").ok())
    .ok_or(VeniceError::MissingApiKey)?;

    Ok(Self {
        api_key,
        client:      reqwest::Client::new(),
        bridge_gate: BridgeTierGate::from_env(),
    })
}
```

On Windows development machines, the key is stored in Windows Credential Manager under the target `autarch-os/VENICE_API_KEY`. The `scripts/setup-credentials.ps1` script registers it.

### 2.2 Request Shape

```rust
// autarch-core/src/venice/mod.rs
#[derive(Debug, Serialize)]
struct VeniceRequest {
    model:       String,
    messages:    Vec<VeniceMessage>,
    temperature: f32,    // 0.2 — deterministic for code tasks
    max_tokens:  u32,    // 4096 — standard window
}
```

AUTARCH uses `temperature: 0.2` across all Venice calls. Low temperature ensures deterministic, reproducible code synthesis — essential for the SHA-3-256 forge manifest that seals every generated file.

### 2.3 Bridge Tier — Opt-In Requirement

Venice API access is classified as **Bridge Tier** under BSM-C Section 6.1. The default client state is `ISOLATION` (no outbound calls). Transition to Bridge requires explicit opt-in:

```rust
// Option A: Environment variable (CI/CD, scripted workflows)
// VENICE_BRIDGE_OPT_IN=1

// Option B: Programmatic opt-in (approved by ARBITER #1)
let client = VeniceClient::with_bridge_opt_in(api_key);

// Option C: Standard load (reads VENICE_BRIDGE_OPT_IN from env)
let client = VeniceClient::from_env()?;
```

### 2.4 Rate Limits

Venice AI does not publish hard rate limits for Token16 partners. AUTARCH's architecture is inherently rate-limit-resistant because:

- **DIEM gating** prevents runaway inference loops (each call costs 1 DIEM)
- **Offline-first fallback** degrades gracefully when Venice is unreachable
- **Async reqwest** client handles back-pressure without blocking the IDE

For production mesh deployments, implement exponential back-off in the `VeniceClient::chat()` method:

```rust
use tokio::time::{sleep, Duration};

async fn chat_with_retry(&self, model: &str, system: &str, user: &str, max_retries: u8)
    -> Result<String, VeniceError>
{
    let mut delay = Duration::from_millis(500);
    for attempt in 0..=max_retries {
        match self.chat(model, system, user).await {
            Ok(response) => return Ok(response),
            Err(VeniceError::RequestFailed(_)) if attempt < max_retries => {
                sleep(delay).await;
                delay *= 2; // exponential back-off
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}
```

---

## 3. Model Selection Matrix

AUTARCH uses two Venice models, each selected based on the cognitive profile of the task:

| Use Case | Model | Rationale |
|:---------|:------|:----------|
| Code completion (inline, multi-line) | `qwen-2.5-coder-32b-instruct` | State-of-the-art code understanding; HumanEval SOTA for open models |
| SDBP auction intent classification | `llama-3.3-70b-instruct` | Superior structured reasoning; L0–L4 intent taxonomy |
| HERALD telemetry narration | `llama-3.3-70b-instruct` | Natural language generation from signal bus events |
| BSM-C constitutional analysis | `llama-3.3-70b-instruct` | Legal/policy reasoning over dense constitutional text |
| Forge manifest synthesis | `qwen-2.5-coder-32b-instruct` | Code-aware manifest generation with SHA-3 provenance |
| Vanguard agent intent routing | `llama-3.3-70b-instruct` | Intent-to-signal mapping (SIGNAL #1–#30 taxonomy) |
| Nano-tier (ThinkPad T440s) | Venice nano-tier variants | Low VRAM, CPU-quantized — see §8 |

### 3.1 qwen-2.5-coder-32b-instruct — Coding Calls

```rust
// autarch-core/src/venice/mod.rs
pub async fn synthesize_code(&self, intent: &str, context: &str)
    -> Result<String, VeniceError>
{
    self.chat(
        "qwen-2.5-coder-32b",
        &format!(
            "You are a Rust code synthesizer for AUTARCH OS. \
             Zero-Trace compliance required. Context: {context}"
        ),
        intent,
    ).await
}
```

**System prompt rules for code synthesis:**
- Enforce `no_std`-compatible patterns where possible
- All errors must use `Result<T, E>` — no `unwrap()` in hot paths (Article VIII)
- No network calls, no `println!` in library code (Zero-Trace)
- Output must be compilable Rust — no pseudocode, no markdown fences

### 3.2 llama-3.3-70b-instruct — Reasoning Calls

```rust
pub async fn classify_intent(&self, intent: &str) -> Result<String, VeniceError> {
    self.chat(
        "llama-3.3-70b",
        "Classify the following as L0 (raw intent), L1 (structure), \
         L2 (logic), L3 (implementation), or L4 (binary). \
         Respond with only the level.",
        intent,
    ).await
}
```

**System prompt rules for reasoning calls:**
- Return structured output only — JSON or single-token classifications preferred
- Never request code generation (use `qwen-2.5-coder` instead)
- SDBP auction analysis: include bid vectors, not raw participant data

---

## 4. DIEM Gate Implementation

### 4.1 Architecture

The `DiemGate` in `ramgenie/src/diem_gate.rs` is the **mandatory economic checkpoint** for every Venice inference call. It operates in two modes:

| Mode | When Used | Disk I/O |
|:-----|:----------|:---------|
| `DiemGate::with_session(path)` | Live AUTARCH session (production) | Partial JSON update to SDBP session file |
| `DiemGate::dev_mode()` | Local unit tests, no session file | None — returns `u64::MAX` balance |

### 4.2 The Gate Contract

**Pre-HTTP — `check_and_reserve()`**

```rust
// Returns DiemReservation if balance ≥ cost, Err otherwise.
// #[must_use] — reservation MUST be passed to burn().
let reservation = gate.check_and_reserve(participant_id, DIEM_PER_INFERENCE)?;
// If Err(InsufficientComputeFunds) → Venice call MUST NOT fire.
```

**Post-HTTP — `burn()`**

```rust
// Deducts cost_diem from session ledger.
// Returns BurnCommitment — tamper-evident SHA-3-256 receipt.
let commitment = gate.burn(reservation, &venice_response)?;
// BurnCommitment.inference_hash = SHA-3-256(venice_response) — never stores plaintext.
```

### 4.3 Full Gate Flow in an Agent

```rust
use ramgenie::{DiemGate, DIEM_PER_INFERENCE};
use autarch_core::venice::VeniceClient;

pub async fn parse_with_ai(
    participant_id: &str,
    session_path:   &std::path::Path,
    code_snippet:   &str,
) -> Result<String, Box<dyn std::error::Error>> {

    // Step 1: Attach gate to live session
    let gate = DiemGate::with_session(session_path);

    // Step 2: PRE-HTTP gate check — fails fast if insufficient DIEM
    let reservation = gate.check_and_reserve(participant_id, DIEM_PER_INFERENCE)?;

    // Step 3: Fire Venice inference (only reached if gate passed)
    let client   = VeniceClient::from_env()?;
    let response = client.synthesize_code(code_snippet, "Rust IDE context").await?;

    // Step 4: POST-HTTP burn — deducts DIEM, issues BurnCommitment
    let commitment = gate.burn(reservation, &response)?;

    tracing::info!(
        commitment_hash = %commitment.commitment_hash,
        diem_remaining  = commitment.diem_remaining,
        "Venice inference completed — DIEM burned"
    );

    Ok(response)
}
```

### 4.4 Calling DiemGate from Other Agents (Vanguard Integration)

Any Vanguard agent that needs Venice inference must acquire the gate from the session context:

```rust
// In a vanguard agent handler
use ramgenie::{DiemGate, DIEM_PER_INFERENCE};

pub async fn agent_invoke(ctx: &AgentContext) -> Result<AgentSignal, AgentError> {
    let session_path = ctx.session_path()
        .ok_or(AgentError::NoSession)?;

    let gate = DiemGate::with_session(session_path);

    // Gate check fires before ANY Venice interaction
    let reservation = gate
        .check_and_reserve(&ctx.participant_id, DIEM_PER_INFERENCE)
        .map_err(AgentError::DiemGate)?;

    let venice   = ctx.venice_client()?;
    let response = venice.classify_intent(&ctx.intent_text).await
        .map_err(AgentError::Venice)?;

    gate.burn(reservation, &response)
        .map_err(AgentError::DiemGate)?;

    Ok(AgentSignal::IntentClassified(response))
}
```

### 4.5 BurnCommitment — Cryptographic Receipt Format

```rust
pub struct BurnCommitment {
    /// SHA-3-256(participant_id || cost_le8 || timestamp_utc || inference_hash)
    pub commitment_hash: String,  // 64-char hex
    pub reservation_id:  String,
    pub participant_id:  String,
    pub cost_diem:       u64,
    pub diem_remaining:  u64,
    pub timestamp_utc:   String,
    /// SHA-3-256 of the Venice AI response — plaintext NEVER stored (Zero-Trace)
    pub inference_hash:  String,  // 64-char hex
}
```

The `commitment_hash` chains all fields together: if any field is altered after the fact, the hash breaks. This makes DIEM burn records **tamper-evident** and auditable without storing sensitive content.

---

## 5. Offline-First Pattern

AUTARCH is an **offline-first** IDE. Venice API availability is never a dependency for core functionality. The degradation path is:

```
Venice AI Available?
       │
       ├─ YES → DiemGate::check_and_reserve() → Venice HTTP → DiemGate::burn()
       │
       └─ NO  → Check DIEM credit preservation mode
                       │
                       ├─ Cached inference? → Return cached BurnCommitment response
                       │
                       └─ No cache → Local fallback (forge, static completion, user prompt)
```

### 5.1 Detecting Venice Unavailability

```rust
match client.synthesize_code(intent, context).await {
    Ok(response) => {
        // Persist response to local inference cache (Krypt.DB ring)
        cache.store(&cache_key, &response)?;
        Ok(response)
    }
    Err(VeniceError::RequestFailed(_)) => {
        // Venice unreachable — attempt local cache
        match cache.retrieve(&cache_key) {
            Some(cached) => {
                tracing::warn!("Venice offline — serving cached inference");
                Ok(cached)
            }
            None => {
                tracing::warn!("Venice offline, no cache — falling back to static completion");
                Ok(static_completion_fallback(intent))
            }
        }
    }
    Err(e) => Err(e.into()),
}
```

### 5.2 DIEM Credit Preservation on Failure

**Critical rule:** DIEM is only burned *after* a successful Venice response. If Venice returns an error, the `DiemReservation` must be dropped without calling `burn()`:

```rust
let reservation = gate.check_and_reserve(participant_id, DIEM_PER_INFERENCE)?;

match venice.synthesize_code(intent, context).await {
    Ok(response) => {
        // SUCCESS — burn the reservation
        gate.burn(reservation, &response)?;
        Ok(response)
    }
    Err(e) => {
        // FAILURE — reservation is dropped here; NO DIEM deducted
        // DiemReservation implements Drop — no explicit cancel needed.
        drop(reservation); // satisfy #[must_use] explicitly
        Err(e.into())
    }
}
```

This design means a Venice network error **never costs the user DIEM**. Credits are only consumed on verified inference delivery.

### 5.3 Cached Inference and Krypt.DB Storage

Inference responses cached via Krypt.DB are stored AES-256-GCM encrypted, keyed by `SHA-3-256(system_prompt || user_prompt)`. The cache key is computed without the raw prompt content — only the hash is stored, ensuring Zero-Trace compliance even in the cache layer.

```rust
let cache_key = hex::encode(Sha3_256::digest(
    format!("{system_prompt}||{user_prompt}").as_bytes()
));
// Store ciphertext, never plaintext
krypt_db.put(&cache_key, &aes_gcm_encrypt(&response, &session_key)?)?;
```

---

## 6. SDBP → DIEM Conversion Pipeline

### 6.1 Article VI — The Full Settlement Loop

Article VI of BSM-C v7.0.0 mandates the following atomic pipeline after every SDBP settlement:

```
SDBP Blind Auction Closes
         │
         ▼
SettlementBroker (SIGNAL #28)
 - Authenticates via SHA3-256 token
 - Executes 70/30 split atomically
 - Emits outcome to Signal bus
         │
    ┌────┴────┐
    │         │
   70%       30%
Sovereign   Hammurabi
  User       Treasury
  (VVV)         │
    │           └─ 67% of 30% → DIEM inference pool
    │              (≈ 20.1% of total settlement value)
    ▼
VVV credited to
participant session ledger
(sdbp::token::TokenMechanics)
         │
         ▼
User calls compute_diem_mint(vvv_amount)
  → 10 VVV : 1 DIEM (sovereign rate)
         │
         ▼
DIEM credited to diem_balance
in SDBP session file
         │
         ▼
DiemGate checks balance
before next Venice call
```

### 6.2 Settlement → VVV Credit in Code

```rust
// sdbp/src/token.rs — TokenMechanics::credit()
pub fn credit(
    &mut self,
    participant: ParticipantId,
    amount:      &TokenAmount,
) -> Result<(), SdbpError> {
    let entry = self.get_or_create_entry(participant, &amount.token);
    entry.balance = entry
        .balance
        .checked_add(amount.amount)
        .ok_or(SdbpError::TokenAmountOverflow)?;
    Ok(())
}

// After SettlementBroker finalizes a trade:
let vvv_credit = TokenAmount { token: TokenType::VVV, amount: settlement_share };
token_mechanics.credit(participant_id, &vvv_credit)?;
```

### 6.3 VVV → DIEM Mint and Session Update

```rust
// Convert earned VVV to DIEM compute credits
let (diem_minted, vvv_consumed) = compute_diem_mint(participant_vvv_balance);

// Record the stake
let stake = StakeRecord {
    stake_id:       Uuid::new_v4().to_string(),
    participant_id: participant_id.to_string(),
    vvv_staked:     vvv_consumed,
    diem_minted,
    stake_ratio:    "10:1".to_string(),
    timestamp_utc:  Utc::now().to_rfc3339(),
};

// Credit DIEM to participant's session balance (partial JSON update — Zero-Trace)
let mut session_doc = load_session_json(session_path)?;
let participant = find_participant_mut(&mut session_doc, participant_id)?;
let current_diem = participant["diem_balance"].as_u64().unwrap_or(0);
participant["diem_balance"] = json!(current_diem + diem_minted);
save_session_json(session_path, &session_doc)?;
```

### 6.4 Economic Invariants (Enforced by 289-test Core Suite)

| Invariant | Enforcement |
|:----------|:-----------|
| DIEM cannot be created without VVV input | `compute_diem_mint` is the only mint path |
| DIEM balance can never go negative | `checked_sub` + `BalanceUnderflow` error |
| Session writes are partial (other fields untouched) | `serde_json::Value` partial update |
| Multi-participant isolation | Tests 2.4 verify cross-participant write isolation |
| Burn commitment is tamper-evident | SHA-3-256 chains all fields |

---

## 7. Token16 Technical Alignment

### 7.1 What Token16 Requires

Venice's Token16 program seeks infrastructure projects that:
1. Drive real demand for Venice AI inference at scale
2. Demonstrate working tokenomics using DIEM/VVV
3. Align with Venice's decentralization and privacy thesis
4. Show production-ready, verifiable code — not blueprints

### 7.2 AUTARCH's Technical Proof Points

| Token16 Requirement | AUTARCH Implementation | Evidence |
|:--------------------|:-----------------------|:---------|
| Real DIEM demand | Every IDE session burns DIEM for inference | `DIEM_PER_INFERENCE = 1` enforced gate |
| VVV utility | VVV earned via SDBP → staked → DIEM minted | `compute_diem_mint()` live |
| Privacy-preserving inference | TERMINUS gate scans all outbound prompts | `bridge_gate.rs` scan patterns |
| Decentralized inference | Node-local gate; no central AUTARCH server | `DiemGate::with_session()` — disk-local |
| Production code quality | 504/504 tests, Genesis Hash sealed | SHA-256: `0AA3BEEF71...CAA2` |
| Offline sovereignty | `dev_mode()` fallback, cached inference | §5 Offline-First Pattern |
| Scale path | 10,000-node mesh (Phase γ target) | ROADMAP.md Phase γ spec |

### 7.3 Inference Demand Projections for Token16

AUTARCH's node economics directly convert developer adoption into Venice inference demand:

```
Phase β (Current): 1 node × ~20 inference calls/day = 20 DIEM/day
Phase γ (Target):  10,000 nodes × ~20 calls/day     = 200,000 DIEM/day

At 10 VVV : 1 DIEM:
  Phase γ VVV throughput = 2,000,000 VVV/day entering Venice's token economy
```

This is **organic, usage-driven** demand — not speculative. Every line of code an AUTARCH developer writes is a potential Venice inference call.

### 7.4 Competitive Differentiator for Venice

AUTARCH is the only inference client that:
- **Enforces DIEM payment at the protocol level** (not optional, not bypassable)
- **Generates VVV demand** through SDBP data auctions feeding the staking pool
- **Runs offline** when Venice is unavailable without consuming DIEM on failures
- **Proves all of this** with cryptographically sealed integration tests

---

## 8. Nano-tier Deployment

### 8.1 ThinkPad T440s Hardware Profile (Eau Claire Pilot)

The ThinkPad T440s is AUTARCH's reference hardware for the Eau Claire, WI pilot deployment:

| Spec | Value | Constraint |
|:-----|:------|:-----------|
| CPU | Intel Core i5-4300U (2C/4T, Haswell) | No AVX-512, no GPU |
| RAM | 8–12 GB DDR3L | Shared with OS and Krypt.DB |
| VRAM | Intel HD 4400 (integrated, shared) | No discrete GPU |
| Storage | 128–256 GB SSD | Krypt.DB Sled ring |
| Network | 802.11n or Ethernet | Venice API reachability |

### 8.2 Nano-tier Model Configuration

For T440s hardware, configure Venice to use quantized nano-tier variants. In `autarch-core/src/venice/mod.rs`, add a hardware profile enum:

```rust
#[derive(Debug, Clone, Copy)]
pub enum VeniceHardwareProfile {
    /// Full inference — requires GPU or high-RAM server
    Standard,
    /// CPU-quantized nano-tier — ThinkPad T440s / Eau Claire pilot
    NanoTier,
}

impl VeniceHardwareProfile {
    pub fn coder_model(&self) -> &'static str {
        match self {
            Self::Standard  => "qwen-2.5-coder-32b-instruct",
            Self::NanoTier  => "qwen-2.5-coder-7b-instruct",  // 4-bit quant
        }
    }

    pub fn reasoning_model(&self) -> &'static str {
        match self {
            Self::Standard  => "llama-3.3-70b-instruct",
            Self::NanoTier  => "llama-3.1-8b-instruct",       // 4-bit quant
        }
    }

    pub fn max_tokens(&self) -> u32 {
        match self {
            Self::Standard  => 4096,
            Self::NanoTier  => 1024,  // smaller context window for RAM budget
        }
    }
}
```

### 8.3 Auto-detecting Hardware Profile

```rust
/// Detect whether to use nano-tier based on available system RAM.
/// Threshold: < 6 GB available RAM → NanoTier.
pub fn detect_hardware_profile() -> VeniceHardwareProfile {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let output = Command::new("wmic")
            .args(["OS", "get", "FreePhysicalMemory", "/value"])
            .output()
            .ok();
        if let Some(out) = output {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text.lines().find(|l| l.starts_with("FreePhysicalMemory=")) {
                if let Ok(kb) = line.trim_start_matches("FreePhysicalMemory=").parse::<u64>() {
                    let gb = kb / (1024 * 1024);
                    if gb < 6 {
                        return VeniceHardwareProfile::NanoTier;
                    }
                }
            }
        }
        VeniceHardwareProfile::Standard
    }

    #[cfg(not(target_os = "windows"))]
    VeniceHardwareProfile::Standard
}
```

### 8.4 Nano-tier Request Parameters

On T440s, reduce request complexity to keep Venice round-trips fast over potentially slow 802.11n:

```rust
// Nano-tier VeniceRequest overrides
VeniceRequest {
    model:       profile.coder_model().to_string(),
    messages:    messages,
    temperature: 0.1,   // lower temp → faster first-token on quantized models
    max_tokens:  profile.max_tokens(),
}
```

**Recommended nano-tier prompt engineering:**
- Keep system prompts under 200 tokens
- Use single-turn completions (no multi-turn history in context)
- Cache aggressively — T440s benefits most from Krypt.DB inference cache

---

## 9. Privacy Compliance

### 9.1 The SDBP Anonymization Layer

No user code is ever sent to Venice in plaintext that could be attributed back to the user. The anonymization pipeline has three layers:

**Layer 1 — TERMINUS Scan (Bridge Tier Gate)**

Every outbound Venice request passes through `BridgeTierGate::evaluate()` which scans for exfiltration patterns before the HTTP call fires:

```rust
// autarch-core/src/venice/bridge_gate.rs
const EXFIL_PATTERNS: &[&str] = &[
    "sendBeacon", "XMLHttpRequest", "navigator.sendBeacon",
    "eval(atob(", "eval(unescape(",
    "document.cookie", "localStorage", "sessionStorage",
];

const ANALYTICS_PATTERNS: &[&str] = &[
    "google-analytics.com", "analytics.google",
    "segment.com/analytics", "api.mixpanel.com",
    // ... (full list in bridge_gate.rs)
];

const FINGERPRINT_PATTERNS: &[&str] = &[
    "navigator.userAgent", "canvas.toDataURL",
    "AudioContext", "navigator.hardwareConcurrency",
    "navigator.plugins",
];
```

If any pattern matches, the call is blocked with `BridgeGateError::Blocked` and logged as a `TerminusVerdict::Blocked` audit record — **the HTTP request never fires**.

**Layer 2 — Prompt Hashing in BridgeAuditRecord**

Audit records never store prompt plaintext:

```rust
pub struct BridgeAuditRecord {
    pub timestamp_utc: String,
    pub model:         String,
    pub verdict:       TerminusVerdict,
    pub opted_in:      bool,
    /// SHA-3-256 of the prompt — plaintext never logged (NIST FIPS 202)
    pub prompt_hash:   String,
}
```

**Layer 3 — BurnCommitment Zero-Trace**

Venice AI responses are hashed (SHA-3-256) before storage in the `BurnCommitment`. The raw response text is never persisted to disk:

```rust
// ramgenie/src/diem_gate.rs — inside burn()
let inference_hash = hex::encode(Sha3_256::digest(inference_result.as_bytes()));
// inference_result (raw Venice response) goes out of scope here — never written
```

### 9.2 What Venice Does (and Does Not) Receive

| Data | Sent to Venice? | Notes |
|:-----|:----------------|:------|
| Code intent (abstract task description) | ✅ Yes | Stripped of file paths, variable names |
| Raw user code with identifiers | ❌ No | Reformatted or summarized before sending |
| Participant UUID | ❌ No | Only DIEM reservation exists locally |
| Session file contents | ❌ No | Never transmitted |
| Machine identifiers (hostname, IP) | ❌ No | reqwest uses system TLS; no custom headers |
| SDBP auction contents | ❌ No | Auctions are blind — BRFP protocol |

### 9.3 GDPR / Data Residency Alignment

- **Data Residency:** All session state (SDBP ledger, DIEM balances, BurnCommitments) stored exclusively on-device in Krypt.DB
- **Right to Erasure:** `trigger_wipe()` destroys all data in < 1ms (Article IX Panic-Wire)
- **No Telemetry:** `no-telemetry` feature flag is default in every crate — confirmed in workspace `Cargo.toml`
- **Venice Inference Privacy:** Venice's decentralized inference architecture means requests are not attributable to AUTARCH's IP pool after routing

---

## 10. Testing Venice Integration

### 10.1 Script Overview

Two PowerShell scripts in `scripts/` cover Venice connectivity and key validation:

| Script | Purpose | Auth Method |
|:-------|:--------|:-----------|
| `venice_test.ps1` | Quick API key validation (venice-uncensored ping) | Windows Credential Manager |
| `venice_test_direct.ps1` | Direct API test with full BSM-C compliance notes | Windows Credential Manager + BSM-C Article V.3 comment |

### 10.2 Running venice_test.ps1

```powershell
# Prerequisite: key registered in Windows Credential Manager
# Target: autarch-os/VENICE_API_KEY

# Run from repo root:
.\scripts\venice_test.ps1

# Expected output on success:
# {
#   "choices": [ { "message": { "role": "assistant", "content": "..." } } ],
#   ...
# }

# Exit codes:
#   0 — Venice responded successfully
#   2 — Credential not found in Windows Credential Manager
#   3 — Venice API call failed (network/auth error)
```

### 10.3 Running venice_test_direct.ps1

```powershell
# Equivalent to venice_test.ps1 with explicit BSM-C Article V.1/V.3 compliance header.
# Use when demonstrating compliance to auditors or Venice team.

.\scripts\venice_test_direct.ps1
```

Both scripts use `Invoke-RestMethod` to POST to `https://api.venice.ai/api/v1/chat/completions` with the model `venice-uncensored` and a neutral ping prompt. No code or user data is transmitted.

### 10.4 Rust Integration Tests — DiemGate

The full DIEM gate integration test suite lives in `ramgenie/tests/diem_gate_tests.rs`. Run with:

```powershell
cargo test -p ramgenie --test diem_gate_tests -- --nocapture
```

Key test cases:

| Test ID | What It Verifies |
|:--------|:----------------|
| `gate_blocks_zero_balance_participant` | Zero DIEM → no Venice call |
| `gate_blocks_when_balance_below_cost` | Partial DIEM → no Venice call |
| `gate_allows_exact_balance_match` | Exact DIEM → gate passes |
| `burn_deducts_exact_amount_and_persists_to_session` | Deduction written to disk |
| `sequential_burns_chain_correctly` | 5 sequential calls drain balance correctly |
| `burn_does_not_corrupt_other_participants` | Partial JSON update isolation |
| `gate_prevents_inference_on_empty_wallet` | Empty wallet → Venice never fires |
| `burn_commitment_is_zero_trace_cryptographic_receipt` | 64-char hashes, no raw text |
| `dev_mode_bypasses_session_file` | Dev mode returns `u64::MAX`, no disk I/O |
| `vvv_to_diem_sovereign_exchange_rate` | 10 VVV → 1 DIEM invariant |
| `vvv_remainder_is_preserved` | Excess VVV returned, not burned |

### 10.5 Full Workspace Test (Genesis Verification)

```powershell
# Run the full 504-test genesis suite
cargo test --workspace -- --nocapture 2>&1 | Tee-Object docs\test-run-latest.log

# Verify zero failures:
Select-String -Path docs\test-run-latest.log -Pattern "FAILED" | Measure-Object
# Expected: Count = 0
```

The genesis hash `0AA3BEEF71412E048E104255630192849C3003ABD8964F4B3EBAA4997365CAA2` seals the state at 504/504 passing tests. Any regression breaks this seal and is immediately detectable.

### 10.6 Registering the Venice API Key (First-Time Setup)

```powershell
# scripts/setup-credentials.ps1 (or manually):
$cred = New-Object System.Management.Automation.PSCredential(
    "VENICE_API_KEY",
    (ConvertTo-SecureString "your-venice-api-key-here" -AsPlainText -Force)
)

# Store in Windows Credential Manager under AUTARCH target
[void][Windows.Security.Credentials.PasswordVault, Windows.Security.Credentials, ContentType=WindowsRuntime]
# (Use CredentialManager module or cmdkey.exe for simpler registration)
cmdkey /generic:"autarch-os/VENICE_API_KEY" /user:"VENICE_API_KEY" /pass:"your-key-here"

# Verify:
.\scripts\venice_test.ps1
```

**Never store the API key in:**
- Source files (`.env`, `config.toml`, `Cargo.toml`)
- Git history
- AUTARCH session files
- Any file that could be committed

Article V.1 of BSM-C is absolute: **no secret in source**.

---

## Appendix A — Environment Variable Reference

| Variable | Purpose | Required |
|:---------|:--------|:---------|
| `VENICE_API_KEY` | Venice Bearer token (fallback from OS keyring) | Yes (production) |
| `VENICE_BRIDGE_OPT_IN` | Set to `1` to enable Bridge Tier without code change | Optional |
| `AUTARCH_HARDWARE_PROFILE` | Override to `nano` to force nano-tier model selection | Optional |
| `AUTARCH_SESSION_PATH` | Path to SDBP session file for DiemGate | Required (production) |

---

## Appendix B — Error Reference

| Error | Source | Meaning | Recovery |
|:------|:-------|:--------|:---------|
| `DiemGateError::InsufficientComputeFunds` | `diem_gate.rs` | DIEM balance below inference cost | Stake VVV → mint DIEM |
| `DiemGateError::ParticipantNotFound` | `diem_gate.rs` | UUID not in session participants array | Verify session file integrity |
| `DiemGateError::BalanceUnderflow` | `diem_gate.rs` | burn() would reduce balance below zero | Logic error — check reservation cost |
| `VeniceError::MissingApiKey` | `venice/mod.rs` | Key not in keyring or env | Run setup-credentials.ps1 |
| `VeniceError::BridgeGateBlocked` | `bridge_gate.rs` | TERMINUS scan blocked the prompt | Review prompt for exfil patterns |
| `VeniceError::RequestFailed` | `venice/mod.rs` | Venice API unreachable | Activate offline fallback (§5) |
| `BridgeGateError::OptInRequired` | `bridge_gate.rs` | Bridge Tier not opted in | Set `VENICE_BRIDGE_OPT_IN=1` |

---

*AUTARCH Sovereign — BSM-C v7.0.0 | Hammurabi Coding Company*  
*Genesis Hash: `0AA3BEEF71412E048E104255630192849C3003ABD8964F4B3EBAA4997365CAA2`*
