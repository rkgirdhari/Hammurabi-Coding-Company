// KILN — #11 Lifetime License Sealing + Thermal Optimization
// Division 2 — Forge | Vanguard Agent #11
//
// KILN serves two mandates:
//   1. Perpetual Seal Ceremony — cryptographic finalization of a paid license (Article IX).
//      Produces a `KilnSeal` that anchors the sovereignty event to the Genesis hash chain.
//   2. Thermal Optimization — generates compile-time optimization plans for sovereign artifacts.
//
// Article IX: Perpetual Seal is irreversible. KILN seals; it cannot unseal.
// Article VII: KilnSeal is stored in Krypt.DB — no plaintext persistence.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use tracing::info;
use uuid::Uuid;

use sovereign_escrow::ledger::{CurrencyType, DebtLedger};

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

// ── KilnSeal — Perpetual License Certificate ──────────────────────────────────

/// Cryptographic certificate produced when a license debt reaches zero.
///
/// The `merkle_anchor` binds this seal to the Genesis hash chain — an auditor
/// can verify the seal by recomputing SHA3-256(genesis_hash || participant_id || sealed_at_unix).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KilnSeal {
    pub seal_id: Uuid,
    pub participant_id: String,
    pub sealed_at: DateTime<Utc>,
    pub total_paid: u64,
    pub currency: String,
    pub entry_count: usize,
    /// SHA3-256(genesis_hash || participant_id || sealed_at_unix_secs || total_paid)
    pub merkle_anchor: String,
    /// Human-readable summary emitted to the Vanguard bus.
    pub ceremony_banner: String,
}

/// Proof that a `KilnSeal` merkle_anchor is valid against the provided genesis hash.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleVerification {
    pub valid: bool,
    pub expected_anchor: String,
    pub provided_anchor: String,
    pub participant_id: String,
}

// ── OptimizationPlan (Thermal) ────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationPlan {
    pub target: String,
    pub profile: OptProfile,
    pub flags: Vec<String>,
    pub lto_enabled: bool,
    pub codegen_units: u8,
    pub strip_symbols: bool,
    pub estimated_speedup_pct: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OptProfile {
    Release,
    RelWithDebInfo,
    SizeOptimized,
    LatencyOptimized,
}

// ── Kiln ─────────────────────────────────────────────────────────────────────

pub struct Kiln;

impl Kiln {
    pub fn new() -> Self { Self }

    // ── PerpetualSeal Ceremony ────────────────────────────────────────────────

    /// Perform the Perpetual Seal ceremony for a participant whose debt has cleared.
    ///
    /// Returns `Err` if the ledger is not yet perpetual (`is_perpetual == false`).
    /// The `genesis_hash` must be the current v1.3 compile-time constant.
    pub fn perform_seal_ceremony(
        &self,
        participant_id: &str,
        ledger: &DebtLedger,
        genesis_hash: &str,
    ) -> Result<KilnSeal, VanguardError> {
        if !ledger.is_perpetual {
            return Err(VanguardError::InvocationFailed {
                agent: "KILN".to_string(),
                message: format!(
                    "Seal ceremony requires is_perpetual=true. Remaining debt: {}",
                    ledger.current_debt
                ),
            });
        }

        let sealed_at = ledger.sealed_at.unwrap_or_else(Utc::now);
        let total_paid = ledger.target_balance;
        let currency = format!("{}", ledger.currency);

        let merkle_anchor = Self::compute_anchor(
            genesis_hash, participant_id, sealed_at.timestamp() as u64, total_paid
        );

        let ceremony_banner = format!(
            "╔══════════════════════════════════════════════════════╗\n\
             ║  🔥  KILN SEAL — LIFETIME LICENSE FINALIZED          ║\n\
             ║  Participant : {:<38} ║\n\
             ║  Total Paid  : {:<38} ║\n\
             ║  Sealed At   : {:<38} ║\n\
             ║  Anchor      : {}… ║\n\
             ╚══════════════════════════════════════════════════════╝",
            participant_id,
            format!("{} {}", total_paid, currency),
            sealed_at.format("%Y-%m-%d %H:%M UTC"),
            &merkle_anchor[..16],
        );

        Ok(KilnSeal {
            seal_id: Uuid::new_v4(),
            participant_id: participant_id.to_string(),
            sealed_at,
            total_paid,
            currency,
            entry_count: ledger.entries.len(),
            merkle_anchor,
            ceremony_banner,
        })
    }

    /// Verify a `KilnSeal` merkle_anchor against the genesis hash.
    pub fn verify_merkle_anchor(
        &self,
        seal: &KilnSeal,
        genesis_hash: &str,
    ) -> MerkleVerification {
        let expected = Self::compute_anchor(
            genesis_hash,
            &seal.participant_id,
            seal.sealed_at.timestamp() as u64,
            seal.total_paid,
        );
        let valid = expected == seal.merkle_anchor;
        MerkleVerification {
            valid,
            expected_anchor: expected,
            provided_anchor: seal.merkle_anchor.clone(),
            participant_id: seal.participant_id.clone(),
        }
    }

    fn compute_anchor(genesis_hash: &str, participant_id: &str, sealed_at_secs: u64, total_paid: u64) -> String {
        let mut h = Sha3_256::new();
        h.update(genesis_hash.as_bytes());
        h.update(participant_id.as_bytes());
        h.update(sealed_at_secs.to_le_bytes());
        h.update(total_paid.to_le_bytes());
        hex::encode(h.finalize())
    }

    // ── Thermal Optimization ──────────────────────────────────────────────────

    pub fn plan_optimization(&self, target: &str, intent: &str) -> OptimizationPlan {
        let (profile, estimated_speedup_pct) = if intent.contains("size") {
            (OptProfile::SizeOptimized, 30u8)
        } else if intent.contains("latency") || intent.contains("speed") {
            (OptProfile::LatencyOptimized, 45)
        } else if intent.contains("debug") {
            (OptProfile::RelWithDebInfo, 20)
        } else {
            (OptProfile::Release, 35)
        };

        OptimizationPlan {
            target: target.to_string(),
            profile,
            flags: vec![
                "-C opt-level=3".to_string(), "-C target-cpu=native".to_string(),
                "-C lto=fat".to_string(), "-C codegen-units=1".to_string(),
                "-C strip=symbols".to_string(),
            ],
            lto_enabled: true,
            codegen_units: 1,
            strip_symbols: true,
            estimated_speedup_pct,
        }
    }
}

impl Default for Kiln {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Kiln {
    fn name(&self) -> &'static str { "KILN" }
    fn division(&self) -> Division { Division::Forge }
    fn role(&self) -> &'static str { "Lifetime License Sealing + Thermal Optimization" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::IX, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(), message: e.to_string(),
        })?;

        let target = ctx.bsm_c_spec.as_deref().unwrap_or("vanguard");
        info!(trace_id = %ctx.trace_id, agent = self.name(), "KILN generating optimization plan");

        let plan = self.plan_optimization(target, &ctx.intent);
        let score = plan.estimated_speedup_pct.min(100);

        let output = serde_json::to_value(&plan)
            .map_err(|e| VanguardError::SerializationError(e.to_string()))?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use sovereign_escrow::settlement::execute_settlement;

    const GENESIS_V1_3: &str = "A99F931C4A488EFC9E4CCF5C7BEEA65AF2CCC8671E6BA9416CBD4D19BA8FDECC";

    fn perpetual_ledger() -> DebtLedger {
        // target=670, incoming=1000 → license_paydown=670 clears debt in one settlement
        let mut l = DebtLedger::new(670, CurrencyType::Usd);
        execute_settlement(Uuid::new_v4(), 1_000, &mut l).unwrap();
        assert!(l.is_perpetual);
        l
    }

    // KI-1: seal ceremony on perpetual ledger produces a valid KilnSeal
    #[test]
    fn seal_ceremony_on_perpetual_ledger() {
        let kiln = Kiln::new();
        let l = perpetual_ledger();
        let seal = kiln.perform_seal_ceremony("ki-p-001", &l, GENESIS_V1_3).unwrap();
        assert_eq!(seal.participant_id, "ki-p-001");
        assert_eq!(seal.merkle_anchor.len(), 64);
        assert!(seal.ceremony_banner.contains("KILN SEAL"));
        assert!(seal.ceremony_banner.contains("ki-p-001"));
    }

    // KI-2: seal ceremony on non-perpetual ledger returns Err
    #[test]
    fn seal_ceremony_on_active_ledger_fails() {
        let kiln = Kiln::new();
        let l = DebtLedger::new(300_000, CurrencyType::Usd);
        assert!(!l.is_perpetual);
        let result = kiln.perform_seal_ceremony("ki-p-002", &l, GENESIS_V1_3);
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("is_perpetual=true") || msg.contains("perpetual"));
    }

    // KI-3: merkle_anchor verification passes on valid seal
    #[test]
    fn merkle_anchor_verifies_correctly() {
        let kiln = Kiln::new();
        let l = perpetual_ledger();
        let seal = kiln.perform_seal_ceremony("ki-p-003", &l, GENESIS_V1_3).unwrap();
        let v = kiln.verify_merkle_anchor(&seal, GENESIS_V1_3);
        assert!(v.valid);
        assert_eq!(v.expected_anchor, v.provided_anchor);
    }

    // KI-4: tampered anchor fails verification
    #[test]
    fn tampered_anchor_fails_verification() {
        let kiln = Kiln::new();
        let l = perpetual_ledger();
        let mut seal = kiln.perform_seal_ceremony("ki-p-004", &l, GENESIS_V1_3).unwrap();
        seal.merkle_anchor = "0".repeat(64); // tamper
        let v = kiln.verify_merkle_anchor(&seal, GENESIS_V1_3);
        assert!(!v.valid);
    }

    // KI-5: different participants produce different anchors
    #[test]
    fn different_participants_produce_different_anchors() {
        let kiln = Kiln::new();
        let l1 = perpetual_ledger();
        let l2 = perpetual_ledger();
        let s1 = kiln.perform_seal_ceremony("ki-p-005a", &l1, GENESIS_V1_3).unwrap();
        let s2 = kiln.perform_seal_ceremony("ki-p-005b", &l2, GENESIS_V1_3).unwrap();
        assert_ne!(s1.merkle_anchor, s2.merkle_anchor);
    }

    // KI-6: optimization plan — latency intent selects LatencyOptimized
    #[test]
    fn latency_intent_selects_latency_profile() {
        let kiln = Kiln::new();
        let plan = kiln.plan_optimization("vanguard", "optimize for latency critical path");
        assert!(matches!(plan.profile, OptProfile::LatencyOptimized));
        assert_eq!(plan.estimated_speedup_pct, 45);
        assert!(plan.lto_enabled);
    }

    // KI-7: ceremony banner contains participant and anchor prefix
    #[test]
    fn ceremony_banner_contains_required_fields() {
        let kiln = Kiln::new();
        let l = perpetual_ledger();
        let seal = kiln.perform_seal_ceremony("ki-p-007", &l, GENESIS_V1_3).unwrap();
        assert!(seal.ceremony_banner.contains("ki-p-007"));
        assert!(seal.ceremony_banner.contains(&seal.merkle_anchor[..16]));
    }
}


