// AUTARCH Sovereign — DIEM Economic Gate
// BSM-C Marker: diem.gate.check() | diem.gate.burn()
//
// The DIEM Economic Gate enforces sovereign tokenomics on Venice AI inference.
//
//   Tokenomic Law (BSM-C v7.0.0):
//     Data auctions (SDBP) earn VVV tokens.
//     VVV staked in SDBP mints DIEM compute credits.
//     DIEM is burned to pay for Venice AI inference.
//     Venice inference is NOT earned work — it is PURCHASED work.
//
//   The Gate Flow:
//     check_and_reserve(participant, cost) ─── balance ≥ cost? → DiemReservation
//     [Venice AI call happens here]
//     burn(reservation, inference_result)  ─── deduct + BurnCommitment
//
//   Partial JSON session update (Article II — Zero-Trace):
//     The gate reads/writes the SDBP session file using serde_json::Value so
//     it only modifies the diem_balance field — all other state is preserved.
//
// Article VIII: no panics. Every function returns Result<_, DiemGateError>.
// Zero-Trace: no participant PII stored; inference_result is SHA-3-256 hashed.

use std::{
    fs,
    path::{Path, PathBuf},
};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use thiserror::Error;
use uuid::Uuid;

// ── DIEM cost constants ───────────────────────────────────────────────────────

/// DIEM burned per Venice AI inference call (BSM-C v7.0.0 compute pricing).
pub const DIEM_PER_INFERENCE: u64 = 1;

// ── Error type ────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum DiemGateError {
    #[error("Insufficient DIEM compute funds: need {required}, have {available}")]
    InsufficientComputeFunds { available: u64, required: u64 },

    #[error("Participant not found in session ledger: {0}")]
    ParticipantNotFound(String),

    #[error("DIEM balance underflow — cannot burn more than available")]
    BalanceUnderflow,

    #[error("Session file read error: {0}")]
    SessionReadError(String),

    #[error("Session file write error: {0}")]
    SessionWriteError(String),

    #[error("Session file parse error: {0}")]
    SessionParseError(String),
}

// ── DiemReservation ───────────────────────────────────────────────────────────

/// Proof that the gate pre-checked the participant's DIEM balance.
///
/// `#[must_use]` — must be passed to `DiemGate::burn()` after inference.
/// Cannot be cloned. Ownership is singular.
#[must_use = "DiemReservation must be consumed by DiemGate::burn()"]
#[derive(Debug)]
pub struct DiemReservation {
    pub reservation_id: Uuid,
    pub participant_id: String,
    pub cost_diem: u64,
    pub reserved_at: String,
}

// ── BurnCommitment ────────────────────────────────────────────────────────────

/// Cryptographic burn commitment — tamper-evident record of a DIEM deduction.
///
/// SHA-3-256 hash over: participant_id || cost_diem_le8 || timestamp || inference_hash
/// (NIST FIPS 202). The raw Venice AI response is NEVER stored — only its hash.
#[derive(Debug, Serialize, Deserialize)]
pub struct BurnCommitment {
    /// SHA-3-256(participant_id || cost_le8 || timestamp_utc || inference_hash)
    pub commitment_hash: String,
    pub reservation_id: String,
    pub participant_id: String,
    pub cost_diem: u64,
    pub diem_remaining: u64,
    pub timestamp_utc: String,
    /// SHA-3-256 of the Venice AI response (Zero-Trace: plaintext response not stored).
    pub inference_hash: String,
}

// ── DiemGate ──────────────────────────────────────────────────────────────────

/// The DIEM Economic Gate.
///
/// Reads and partially updates the SDBP session file to enforce compute
/// credit accounting.  Uses `serde_json::Value` for partial updates so
/// no other session state (auctions, proposals, receipts) is disturbed.
///
/// When `session_path` is `None`, operates in RAM-only dev mode:
///   - `check_balance()` returns `u64::MAX` (unlimited)
///   - `burn()` returns a commitment but makes no disk write
pub struct DiemGate {
    session_path: Option<PathBuf>,
}

impl DiemGate {
    /// Attach the gate to a live SDBP session file.
    pub fn with_session<P: AsRef<Path>>(path: P) -> Self {
        Self {
            session_path: Some(path.as_ref().to_path_buf()),
        }
    }

    /// RAM-only dev mode — no balance enforcement, no disk write.
    /// Use only for local testing without a live SDBP session.
    pub fn dev_mode() -> Self {
        Self { session_path: None }
    }

    /// Read the participant's current available DIEM balance.
    ///
    /// Returns `u64::MAX` in dev mode (no session file attached).
    pub fn check_balance(&self, participant_id: &str) -> Result<u64, DiemGateError> {
        match &self.session_path {
            None => Ok(u64::MAX),
            Some(_) => {
                let doc = self.read_doc()?;
                self.read_diem_balance(&doc, participant_id)
            }
        }
    }

    /// Check balance and return a reservation if sufficient.
    ///
    /// Returns `Err(InsufficientComputeFunds)` if balance < cost.
    /// The returned `DiemReservation` must be passed to `burn()`.
    pub fn check_and_reserve(
        &self,
        participant_id: &str,
        cost_diem: u64,
    ) -> Result<DiemReservation, DiemGateError> {
        let balance = self.check_balance(participant_id)?;
        if balance < cost_diem {
            return Err(DiemGateError::InsufficientComputeFunds {
                available: balance,
                required: cost_diem,
            });
        }
        Ok(DiemReservation {
            reservation_id: Uuid::new_v4(),
            participant_id: participant_id.to_string(),
            cost_diem,
            reserved_at: Utc::now().to_rfc3339(),
        })
    }

    /// Burn DIEM after a successful Venice AI inference.
    ///
    /// Deducts `reservation.cost_diem` from the participant's session balance
    /// and returns a tamper-evident `BurnCommitment`.
    ///
    /// `inference_result` — raw Venice AI response (hashed, never stored).
    pub fn burn(
        &self,
        reservation: DiemReservation,
        inference_result: &str,
    ) -> Result<BurnCommitment, DiemGateError> {
        let inference_hash = hex::encode(Sha3_256::digest(inference_result.as_bytes()));
        let timestamp = Utc::now().to_rfc3339();

        // Deduct from session file (if attached)
        let diem_remaining = match &self.session_path {
            None => u64::MAX,
            Some(_) => {
                let mut doc = self.read_doc()?;
                let remaining = self.deduct_in_doc(
                    &mut doc,
                    &reservation.participant_id,
                    reservation.cost_diem,
                )?;
                self.write_doc(&doc)?;
                remaining
            }
        };

        // Compute tamper-evident commitment hash
        // SHA-3-256(participant_id || cost_diem_le8 || timestamp || inference_hash)
        let mut hasher = Sha3_256::new();
        hasher.update(reservation.participant_id.as_bytes());
        hasher.update(reservation.cost_diem.to_le_bytes());
        hasher.update(timestamp.as_bytes());
        hasher.update(inference_hash.as_bytes());
        let commitment_hash = hex::encode(hasher.finalize());

        Ok(BurnCommitment {
            commitment_hash,
            reservation_id: reservation.reservation_id.to_string(),
            participant_id: reservation.participant_id,
            cost_diem: reservation.cost_diem,
            diem_remaining,
            timestamp_utc: timestamp,
            inference_hash,
        })
    }

    // ── Private helpers ───────────────────────────────────────────────────────

    fn read_doc(&self) -> Result<serde_json::Value, DiemGateError> {
        let path = self.session_path.as_ref()
            .ok_or_else(|| DiemGateError::SessionReadError("no session path — dev mode".to_string()))?;
        if !path.exists() {
            // Return an empty document — gate will report ParticipantNotFound.
            return Ok(serde_json::json!({ "participants": [] }));
        }
        let raw =
            fs::read_to_string(path).map_err(|e| DiemGateError::SessionReadError(e.to_string()))?;
        serde_json::from_str(&raw).map_err(|e| DiemGateError::SessionParseError(e.to_string()))
    }

    fn write_doc(&self, doc: &serde_json::Value) -> Result<(), DiemGateError> {
        let path = self.session_path.as_ref()
            .ok_or_else(|| DiemGateError::SessionWriteError("no session path — dev mode".to_string()))?;
        let json = serde_json::to_string_pretty(doc)
            .map_err(|e| DiemGateError::SessionWriteError(e.to_string()))?;
        fs::write(path, json).map_err(|e| DiemGateError::SessionWriteError(e.to_string()))
    }

    fn read_diem_balance(
        &self,
        doc: &serde_json::Value,
        participant_id: &str,
    ) -> Result<u64, DiemGateError> {
        let participants = doc["participants"].as_array().ok_or_else(|| {
            DiemGateError::SessionParseError("participants is not an array".to_string())
        })?;

        // Participant IDs are stored as UUID strings in the session file.
        participants
            .iter()
            .find(|p| p["id"].as_str() == Some(participant_id))
            .and_then(|p| p["diem_balance"].as_u64())
            .ok_or_else(|| DiemGateError::ParticipantNotFound(participant_id.to_string()))
    }

    /// Deduct `cost_diem` from the participant's diem_balance in the Value tree.
    /// Returns the remaining balance after deduction.
    fn deduct_in_doc(
        &self,
        doc: &mut serde_json::Value,
        participant_id: &str,
        cost_diem: u64,
    ) -> Result<u64, DiemGateError> {
        let participants = doc["participants"].as_array_mut().ok_or_else(|| {
            DiemGateError::SessionParseError("participants is not an array".to_string())
        })?;

        let entry = participants
            .iter_mut()
            .find(|p| p["id"].as_str() == Some(participant_id))
            .ok_or_else(|| DiemGateError::ParticipantNotFound(participant_id.to_string()))?;

        let balance = entry["diem_balance"].as_u64().unwrap_or(0);
        let remaining = balance
            .checked_sub(cost_diem)
            .ok_or(DiemGateError::BalanceUnderflow)?;

        entry["diem_balance"] = serde_json::json!(remaining);
        Ok(remaining)
    }
}

// ── VVV Stake → DIEM Mint helper ─────────────────────────────────────────────

/// Stake record returned when SDBP VVV is converted to DIEM compute credits.
/// The actual staking transaction lives in `sdbp::token::TokenMechanics`.
/// This record is the cross-module proof that DIEM was legitimately minted.
#[derive(Debug, Serialize, Deserialize)]
pub struct StakeRecord {
    pub stake_id: String,
    pub participant_id: String,
    pub vvv_staked: u64,
    pub diem_minted: u64,
    pub stake_ratio: String,
    pub timestamp_utc: String,
}

/// Compute DIEM yield from a VVV stake quantity.
///
/// Sovereign Exchange Rate: 10 VVV → 1 DIEM (anti-inflationary, v7.0.0).
/// Returns `(diem_minted, vvv_consumed)`.  Excess VVV (< 10) is returned.
pub fn compute_diem_mint(vvv_to_stake: u64) -> (u64, u64) {
    const VVV_PER_DIEM: u64 = 10;
    let diem_minted = vvv_to_stake / VVV_PER_DIEM;
    let vvv_consumed = diem_minted * VVV_PER_DIEM;
    (diem_minted, vvv_consumed)
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_session_file(participants: serde_json::Value) -> tempfile::NamedTempFile {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        let doc = serde_json::json!({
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
            .unwrap();
        f
    }

    #[test]
    fn dev_mode_returns_max_balance() {
        let gate = DiemGate::dev_mode();
        assert_eq!(gate.check_balance("any-id").unwrap(), u64::MAX);
    }

    #[test]
    fn check_and_reserve_sufficient() {
        let pid = Uuid::new_v4().to_string();
        let file = make_session_file(serde_json::json!([
            { "id": pid, "diem_balance": 50, "diem_escrowed": 0, "vvv_balance": 0, "vvv_escrowed": 0 }
        ]));
        let gate = DiemGate::with_session(file.path());
        let res = gate.check_and_reserve(&pid, 1).unwrap();
        assert_eq!(res.cost_diem, 1);
        assert_eq!(res.participant_id, pid);
    }

    #[test]
    fn check_and_reserve_insufficient() {
        let pid = Uuid::new_v4().to_string();
        let file = make_session_file(serde_json::json!([
            { "id": pid, "diem_balance": 0, "diem_escrowed": 0, "vvv_balance": 0, "vvv_escrowed": 0 }
        ]));
        let gate = DiemGate::with_session(file.path());
        let err = gate.check_and_reserve(&pid, 1).unwrap_err();
        assert!(matches!(
            err,
            DiemGateError::InsufficientComputeFunds {
                available: 0,
                required: 1
            }
        ));
    }

    #[test]
    fn burn_deducts_balance_and_returns_commitment() {
        let pid = Uuid::new_v4().to_string();
        let file = make_session_file(serde_json::json!([
            { "id": pid, "diem_balance": 5, "diem_escrowed": 0, "vvv_balance": 0, "vvv_escrowed": 0 }
        ]));
        let gate = DiemGate::with_session(file.path());
        let res = gate.check_and_reserve(&pid, 1).unwrap();
        let commitment = gate.burn(res, "venice response text").unwrap();

        assert_eq!(commitment.cost_diem, 1);
        assert_eq!(commitment.diem_remaining, 4);
        assert!(!commitment.commitment_hash.is_empty());
        assert!(!commitment.inference_hash.is_empty());

        // Verify the balance was actually written back
        let remaining = gate.check_balance(&pid).unwrap();
        assert_eq!(remaining, 4);
    }

    #[test]
    fn burn_dev_mode_returns_commitment_no_disk_write() {
        let gate = DiemGate::dev_mode();
        let res = gate.check_and_reserve("participant-x", 1).unwrap();
        let commitment = gate.burn(res, "response").unwrap();
        assert_eq!(commitment.participant_id, "participant-x");
        assert_eq!(commitment.diem_remaining, u64::MAX);
    }

    #[test]
    fn compute_diem_mint_standard_rate() {
        let (diem, vvv_used) = compute_diem_mint(100);
        assert_eq!(diem, 10);
        assert_eq!(vvv_used, 100);
    }

    #[test]
    fn compute_diem_mint_with_remainder() {
        let (diem, vvv_used) = compute_diem_mint(25);
        assert_eq!(diem, 2);
        assert_eq!(vvv_used, 20);
    }

    #[test]
    fn participant_not_found_error() {
        let file = make_session_file(serde_json::json!([]));
        let gate = DiemGate::with_session(file.path());
        let err = gate.check_and_reserve("ghost-id", 1).unwrap_err();
        assert!(matches!(err, DiemGateError::ParticipantNotFound(_)));
    }
}
