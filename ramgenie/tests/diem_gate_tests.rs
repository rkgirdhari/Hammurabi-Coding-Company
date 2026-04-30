// AUTARCH Sovereign — DIEM Economic Gate Integration Tests
// BSM-C v7.0.0 · Phase II of E2E Verification Suite
//
// Verifies ramgenie::diem_gate tokenomic guarantees at the integration level:
// session file lifecycle, economic invariants, multi-participant isolation,
// and the gate-before-HTTP ordering constraint.
//
// Constitutional basis: BSM-C v7.0.0 Sovereign Tokenomics
//   Data auctions (SDBP) earn VVV.
//   VVV staked in SDBP mints DIEM compute credits (10:1 sovereign rate).
//   DIEM burned to pay for Venice AI inference — purchased, not earned.
//   The gate MUST check balance BEFORE any Venice HTTP call.

use ramgenie::{compute_diem_mint, BurnCommitment, DiemGate, DiemGateError};
use serde_json::json;
use std::io::Write;
use tempfile::NamedTempFile;
use uuid::Uuid;

// ── Test session factory ──────────────────────────────────────────────────────

fn make_session(participants: serde_json::Value) -> NamedTempFile {
    let mut f = NamedTempFile::new().expect("tempfile creation failed");
    let doc = json!({
        "vvv_rate_per_kb": 0,
        "active_sessions": [],
        "participants": participants,
        "escrows": [],
        "auctions": [],
        "proposals": [],
        "settlements": [],
        "receipts": []
    });
    f.write_all(serde_json::to_string_pretty(&doc).unwrap().as_bytes())
        .expect("session write failed");
    f
}

fn participant(id: &str, diem: u64) -> serde_json::Value {
    json!({
        "id": id,
        "diem_balance": diem,
        "diem_escrowed": 0,
        "vvv_balance": 0,
        "vvv_escrowed": 0
    })
}

// ── TEST 2.1 — Zero balance is unconditionally blocked ────────────────────────

/// The gate MUST return InsufficientComputeFunds before any HTTP is attempted.
/// Pass condition: check_and_reserve() fails for a participant with 0 DIEM.
#[test]
fn gate_blocks_zero_balance_participant() {
    let pid = Uuid::new_v4().to_string();
    let file = make_session(json!([participant(&pid, 0)]));
    let gate = DiemGate::with_session(file.path());

    let err = gate.check_and_reserve(&pid, 1).unwrap_err();
    assert!(
        matches!(
            err,
            DiemGateError::InsufficientComputeFunds {
                available: 0,
                required: 1
            }
        ),
        "Expected InsufficientComputeFunds(0,1), got: {err}"
    );
}

/// Gate must also block when balance is positive but below the requested cost.
#[test]
fn gate_blocks_when_balance_below_cost() {
    let pid = Uuid::new_v4().to_string();
    let file = make_session(json!([participant(&pid, 3)]));
    let gate = DiemGate::with_session(file.path());

    let err = gate.check_and_reserve(&pid, 10).unwrap_err();
    assert!(
        matches!(
            err,
            DiemGateError::InsufficientComputeFunds {
                available: 3,
                required: 10
            }
        ),
        "Expected InsufficientComputeFunds(3,10), got: {err}"
    );
}

/// Gate must succeed (not block) when balance exactly equals the cost.
#[test]
fn gate_allows_exact_balance_match() {
    let pid = Uuid::new_v4().to_string();
    let file = make_session(json!([participant(&pid, 5)]));
    let gate = DiemGate::with_session(file.path());

    let reservation = gate.check_and_reserve(&pid, 5).unwrap();
    assert_eq!(reservation.cost_diem, 5);
    assert_eq!(reservation.participant_id, pid);
    // Consume the #[must_use] reservation.
    drop(gate.burn(reservation, "inference result").unwrap());
}

// ── TEST 2.2 — #[must_use] DiemReservation must be consumed ──────────────────

/// DiemReservation is #[must_use] — it must be passed to burn() after
/// inference.  This test verifies burn() correctly consumes the reservation.
#[test]
fn reservation_consumed_by_burn_produces_commitment() {
    let pid = Uuid::new_v4().to_string();
    let file = make_session(json!([participant(&pid, 100)]));
    let gate = DiemGate::with_session(file.path());

    let reservation = gate.check_and_reserve(&pid, 1).unwrap();
    // burn() is the sovereign consumption path — must_use is satisfied.
    let commitment: BurnCommitment = gate.burn(reservation, "inference payload").unwrap();
    assert!(
        !commitment.commitment_hash.is_empty(),
        "Commitment hash must be non-empty"
    );
    assert_eq!(commitment.cost_diem, 1);
    assert_eq!(commitment.participant_id, pid);
}

// ── TEST 2.3 — Atomic balance deduction ──────────────────────────────────────

/// burn() must deduct exactly cost_diem and persist the new balance to disk.
/// The session file must reflect the deduction on the very next read.
#[test]
fn burn_deducts_exact_amount_and_persists_to_session() {
    let pid = Uuid::new_v4().to_string();
    let file = make_session(json!([participant(&pid, 1000)]));
    let gate = DiemGate::with_session(file.path());

    assert_eq!(gate.check_balance(&pid).unwrap(), 1000);

    let res = gate.check_and_reserve(&pid, 200).unwrap();
    let commitment = gate.burn(res, "venice_response_alpha").unwrap();

    assert_eq!(
        commitment.diem_remaining, 800,
        "Commitment must reflect post-burn balance"
    );
    // Verify the session file was actually written — not just updated in RAM.
    assert_eq!(
        gate.check_balance(&pid).unwrap(),
        800,
        "Session file must persist the deduction"
    );
}

/// Multiple sequential burns must chain correctly without drift or underflow.
#[test]
fn sequential_burns_chain_correctly() {
    let pid = Uuid::new_v4().to_string();
    let file = make_session(json!([participant(&pid, 5)]));
    let gate = DiemGate::with_session(file.path());

    for expected_remaining in [4u64, 3, 2, 1, 0] {
        let res = gate.check_and_reserve(&pid, 1).unwrap();
        let c = gate.burn(res, "response").unwrap();
        assert_eq!(
            c.diem_remaining, expected_remaining,
            "Balance after burn must be {expected_remaining}"
        );
    }

    // Sixth call must fail — balance is exhausted.
    let err = gate.check_and_reserve(&pid, 1).unwrap_err();
    assert!(
        matches!(
            err,
            DiemGateError::InsufficientComputeFunds { available: 0, .. }
        ),
        "Exhausted balance must block further inference"
    );
}

// ── TEST 2.4 — Session file integrity (other participants unaffected) ──────────

/// Burning DIEM for one participant must NOT modify other participants' balances.
/// This validates the partial-JSON-update design (Zero-Trace Article II).
#[test]
fn burn_does_not_corrupt_other_participants() {
    let p1 = Uuid::new_v4().to_string();
    let p2 = Uuid::new_v4().to_string();
    let p3 = Uuid::new_v4().to_string();

    let file = make_session(json!([
        participant(&p1, 50),
        participant(&p2, 200),
        participant(&p3, 75),
    ]));
    let gate = DiemGate::with_session(file.path());

    // Burn from p1 only.
    let res = gate.check_and_reserve(&p1, 10).unwrap();
    gate.burn(res, "p1 inference").unwrap();

    assert_eq!(
        gate.check_balance(&p1).unwrap(),
        40,
        "p1 must be reduced by 10"
    );
    assert_eq!(
        gate.check_balance(&p2).unwrap(),
        200,
        "p2 must be untouched"
    );
    assert_eq!(gate.check_balance(&p3).unwrap(), 75, "p3 must be untouched");
}

// ── TEST 2.5 — Gate fires before HTTP (pre-Venice check) ─────────────────────

/// The gate's check_and_reserve() must return Err on insufficient balance BEFORE
/// any Venice API call is attempted. This test simulates the parse_with_ai()
/// call graph: Gate → Check → [Err: return] → Venice never fires.
#[test]
fn gate_prevents_inference_on_empty_wallet() {
    let pid = Uuid::new_v4().to_string();
    let file = make_session(json!([participant(&pid, 0)]));
    let gate = DiemGate::with_session(file.path());

    // Simulate parse_with_ai() logic: gate check BEFORE Venice client construction.
    let gate_result = gate.check_and_reserve(&pid, 1);

    assert!(
        gate_result.is_err(),
        "Gate must block on zero balance — Venice call must never fire"
    );

    // The following branch must never be reached. If it is, the gate failed.
    if let Ok(reservation) = gate_result {
        drop(reservation); // satisfy #[must_use] before panicking
        panic!("Gate did not block inference on zero balance — CRITICAL FAILURE");
    }
    // If we reach here, the gate correctly blocked the outbound call. ✅
}

// ── TEST 2.6 — Unknown participant returns ParticipantNotFound ────────────────

#[test]
fn unknown_participant_returns_not_found() {
    let file = make_session(json!([]));
    let gate = DiemGate::with_session(file.path());

    let err = gate
        .check_and_reserve("ghost-participant-id", 1)
        .unwrap_err();
    assert!(
        matches!(err, DiemGateError::ParticipantNotFound(_)),
        "Unknown participant must return ParticipantNotFound, got: {err}"
    );
}

// ── TEST 2.7 — BurnCommitment is a cryptographic receipt ─────────────────────

/// The BurnCommitment must:
///   - Have a 64-char hex SHA-3-256 commitment_hash
///   - Have a 64-char hex inference_hash (the Venice response, not the raw text)
///   - Never contain the raw Venice response string (Zero-Trace)
#[test]
fn burn_commitment_is_zero_trace_cryptographic_receipt() {
    let pid = Uuid::new_v4().to_string();
    let file = make_session(json!([participant(&pid, 10)]));
    let gate = DiemGate::with_session(file.path());

    let res = gate.check_and_reserve(&pid, 1).unwrap();
    // Raw Venice response — must be hashed, never stored in commitment.
    let raw_response = "Venice AI generated: fn fibonacci(n: u64) -> u64 { ... }";
    let commitment = gate.burn(res, raw_response).unwrap();

    // SHA-3-256 hex is always 64 chars.
    assert_eq!(
        commitment.commitment_hash.len(),
        64,
        "commitment_hash must be 64-char SHA-3-256 hex"
    );
    assert_eq!(
        commitment.inference_hash.len(),
        64,
        "inference_hash must be 64-char SHA-3-256 hex"
    );
    // Zero-Trace: raw response text must not appear in the commitment.
    assert!(
        !commitment.inference_hash.contains("Venice"),
        "Raw inference text leaked into commitment — Zero-Trace violation"
    );
    assert!(
        !commitment.commitment_hash.contains("fibonacci"),
        "Raw inference text leaked into commitment_hash"
    );
    assert_eq!(commitment.cost_diem, 1);
    assert_eq!(commitment.participant_id, pid);
}

// ── TEST 2.8 — Dev mode: unlimited balance, no disk write ────────────────────

/// dev_mode() returns u64::MAX balance and completes burn() without
/// touching any session file. Designed for local Rust tests without SDBP.
#[test]
fn dev_mode_bypasses_session_file() {
    let gate = DiemGate::dev_mode();

    assert_eq!(
        gate.check_balance("any-participant").unwrap(),
        u64::MAX,
        "Dev mode must return u64::MAX balance"
    );

    let res = gate.check_and_reserve("participant-x", 1_000_000).unwrap();
    let commitment = gate.burn(res, "dev mode response").unwrap();
    assert_eq!(commitment.diem_remaining, u64::MAX);
    assert_eq!(commitment.participant_id, "participant-x");
}

// ── TEST 2.9 — VVV → DIEM sovereign exchange rate (10:1) ─────────────────────

/// BSM-C v7.0.0 sovereign tokenomic law: 10 VVV → 1 DIEM.
/// Excess VVV (< 10 remainder) is returned to the participant — not burned.
#[test]
fn vvv_to_diem_sovereign_exchange_rate() {
    let (diem, vvv_used) = compute_diem_mint(100);
    assert_eq!(diem, 10, "100 VVV → 10 DIEM at 10:1 sovereign rate");
    assert_eq!(vvv_used, 100);
}

#[test]
fn vvv_remainder_is_preserved() {
    let (diem, vvv_used) = compute_diem_mint(37);
    assert_eq!(
        diem, 3,
        "37 VVV → 3 DIEM (30 consumed, 7 remainder returned)"
    );
    assert_eq!(vvv_used, 30);
}

#[test]
fn zero_vvv_mints_zero_diem() {
    let (diem, vvv_used) = compute_diem_mint(0);
    assert_eq!(diem, 0);
    assert_eq!(vvv_used, 0);
}
