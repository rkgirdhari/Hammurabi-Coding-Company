# AUTARCH Sovereignty Score — Guide

## What is the Sovereignty Score?

The Sovereignty Score (0–100%) measures how completely a project adheres to the
AUTARCH OS Constitution (Articles I-IX). It is computed by the `crucible` validator:

```
Sovereignty Score = (Gates Passed / 9) × 100%
```

A 100% score means all 9 Gates pass — the project is fully Zero-Trace and sovereign.

## Score Bands

| Score | Status | Meaning |
| --- | --- | --- |
| 100% | ✓ SOVEREIGN | All 9 Gates pass. Production-ready. |
| 80-99% | ⚠ PARTIAL | Minor violations (usually Gate 7 API docs). |
| 50-79% | ✗ COMPROMISED | Critical violations present. Not deployable. |
| 0-49% | ✗ VIOLATED | Multiple gate failures. Constitution breached. |

## How to Improve Your Score

### Gate 9 (Philosophy) — Most Common Failure

Gate 9 blocks Zero-Trace violations. The most common patterns:

| Pattern | Fix |
| --- | --- |
| `localStorage.setItem(...)` | Use `ZeroTraceSession` (RAM-only) |
| `indexedDB.open(...)` | Use `krypt-db` encrypted SQLite |
| `sendBeacon(...)` | Remove entirely — violates Article II.4 |
| `firebase.initializeApp(...)` | Use Accordion-BE server-side auth |
| `gtag(...)` | Remove entirely — no analytics |

### Gate 6 (Memory Safety) — Second Most Common

Every `unsafe` block needs a `// SAFETY:` comment explaining invariants:

```rust
// SAFETY: The pointer is valid because we obtained it from Box::into_raw,
//         and we are the sole owner — no other references exist.
unsafe { Box::from_raw(ptr) }
```

### Gate 1 (Type Safety) — Easy Fixes

Replace `.unwrap()` with proper error handling:

```rust
// Before (fails Gate 1):
let value = map.get("key").unwrap();

// After:
let value = map.get("key").ok_or(MyError::KeyNotFound)?;
```

## Checking Your Score

```bash
# Full report (text)
cargo run --bin crucible -- validate ./

# JSON output (for tooling)
cargo run --bin crucible -- validate ./ --format json

# Single gate
cargo run --bin crucible -- gate 9 ./

# Dashboard UI
# Open origami-fe and click "Run Nine Gates"
```
