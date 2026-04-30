// ARBITER — #1 Judge of Code Sovereignty + Escrow Governance
// Division 3 — Judges | Vanguard Agent #1
//
// ARBITER serves two mandates:
//   1. Code sovereignty evaluation — scans source for extractive patterns (Article I).
//   2. Escrow ledger governance — audits DebtLedger integrity, verifies split invariants,
//      records and resolves settlement disputes (Articles VII, IX).
//
// Article I:  Data Sovereignty is absolute.
// Article VII: Krypt.DB Sovereignty — all ledger data encrypted; SQL forbidden.
// Article IX: Perpetual Seal is irreversible — ARBITER verifies, never overrides.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use tracing::{info, warn};
use uuid::Uuid;

use sovereign_escrow::ledger::{DebtLedger, LedgerEntry};
use sovereign_escrow::settlement::{SPLIT_DENOMINATOR, TREASURY_NUMERATOR, USER_NUMERATOR};

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

// ── SovereigntyVerdict (Code Audit) ──────────────────────────────────────────

/// Verdict produced by ARBITER after evaluating a code fragment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SovereigntyVerdict {
    pub sovereign: bool,
    pub score: u8,
    pub violations: Vec<String>,
    pub recommendations: Vec<String>,
}

/// Patterns that indicate sovereignty violations in source code.
const EXTRACTIVE_IDENTIFIERS: &[&str] = &[
    "localStorage", "sessionStorage", "document.cookie", "navigator.sendBeacon",
    "fetch(\"http", "fetch('http", "XMLHttpRequest", "ga(", "gtag(",
    "analytics", "telemetry", "sentry", "datadog", "mixpanel",
    "amplitude", "heap.io", "segment.io", "intercom",
];

// ── LedgerAudit (Escrow Governance) ──────────────────────────────────────────

/// Outcome of ARBITER's ledger audit for a single participant.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerAuditResult {
    pub participant_id: String,
    pub audited_at: DateTime<Utc>,
    pub entry_count: usize,
    pub total_incoming: u64,
    pub total_user_share: u64,
    pub total_license_paydown: u64,
    pub total_treasury: u64,
    /// True if `user + license + treasury == incoming` for every entry.
    pub invariant_holds: bool,
    /// Entries where the split invariant was violated (should be empty).
    pub violations: Vec<AuditViolation>,
    /// SHA3-256 of (participant_id || entry_count || invariant_holds).
    pub audit_seal: String,
}

/// A single entry where the 67/30/3 invariant was breached.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditViolation {
    pub settlement_id: Uuid,
    pub incoming: u64,
    pub user_share: u64,
    pub diverted: u64,
    pub treasury_share: u64,
    pub delta: i64, // incoming - (user + diverted + treasury)
    pub reason: String,
}

/// A pending or resolved escrow dispute record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisputeRecord {
    pub dispute_id: Uuid,
    pub settlement_id: Uuid,
    pub participant_id: String,
    pub raised_at: DateTime<Utc>,
    pub claim: String,
    pub resolved: bool,
    pub resolution: Option<String>,
}

// ── Arbiter ───────────────────────────────────────────────────────────────────

pub struct Arbiter {
    disputes: std::sync::Mutex<Vec<DisputeRecord>>,
}

impl Arbiter {
    pub fn new() -> Self {
        Self { disputes: std::sync::Mutex::new(Vec::new()) }
    }

    // ── Code Sovereignty ─────────────────────────────────────────────────────

    /// Scan source code for extractive patterns. Returns a sovereignty verdict.
    pub fn evaluate_code(&self, code: &str) -> SovereigntyVerdict {
        let mut violations = Vec::new();
        let mut score: u8 = 100;

        for pattern in EXTRACTIVE_IDENTIFIERS {
            if code.contains(pattern) {
                violations.push(format!("Extractive pattern detected: '{}'", pattern));
                score = score.saturating_sub(15);
            }
        }

        let secret_prefixes = ["AKIA", "sk-", "ghp_", "xoxb-", "SG.", "AIza"];
        for prefix in secret_prefixes {
            if code.contains(prefix) {
                violations.push(format!(
                    "Article V violation: potential hardcoded secret (prefix: {})", prefix
                ));
                score = score.saturating_sub(25);
            }
        }

        let disk_patterns = ["std::fs::write", "File::create", "OpenOptions", ".write_all("];
        for pat in disk_patterns {
            if code.contains(pat) {
                violations.push(format!("Article II caution: disk-write pattern '{}'", pat));
                score = score.saturating_sub(5);
            }
        }

        let recommendations = if violations.is_empty() {
            vec!["Code is fully sovereign — no recommendations required.".to_string()]
        } else {
            vec![
                "Replace extractive patterns with RAM-only equivalents.".to_string(),
                "Route all external communications through PROXY agent.".to_string(),
                "Audit dependencies for hidden telemetry (Article III).".to_string(),
            ]
        };

        SovereigntyVerdict { sovereign: violations.is_empty(), score, violations, recommendations }
    }

    // ── Escrow Governance ────────────────────────────────────────────────────

    /// Audit a `DebtLedger`: verify the 67/30/3 split invariant across all entries.
    ///
    /// Invariant: for every entry, `user_share + diverted + treasury_share == incoming_value`.
    /// Any deviation is recorded as an `AuditViolation`.
    pub fn audit_ledger(&self, participant_id: &str, ledger: &DebtLedger) -> LedgerAuditResult {
        let mut violations = Vec::new();
        let mut total_incoming = 0u64;
        let mut total_user = 0u64;
        let mut total_license = 0u64;
        let mut total_treasury = 0u64;

        for entry in &ledger.entries {
            total_incoming += entry.incoming_value;
            total_user += entry.user_share;
            total_license += entry.diverted;
            total_treasury += entry.treasury_share;

            let sum = entry.user_share + entry.diverted + entry.treasury_share;
            if sum != entry.incoming_value {
                let delta = entry.incoming_value as i64 - sum as i64;
                violations.push(AuditViolation {
                    settlement_id: entry.settlement_id,
                    incoming: entry.incoming_value,
                    user_share: entry.user_share,
                    diverted: entry.diverted,
                    treasury_share: entry.treasury_share,
                    delta,
                    reason: format!(
                        "Split sum {} ≠ incoming {}. Delta: {}",
                        sum, entry.incoming_value, delta
                    ),
                });
            }

            // Also verify minimum user share floor: user >= floor(30% of incoming)
            let min_user = entry.incoming_value * USER_NUMERATOR / SPLIT_DENOMINATOR;
            let min_treasury = entry.incoming_value * TREASURY_NUMERATOR / SPLIT_DENOMINATOR;
            if entry.user_share < min_user {
                violations.push(AuditViolation {
                    settlement_id: entry.settlement_id,
                    incoming: entry.incoming_value,
                    user_share: entry.user_share,
                    diverted: entry.diverted,
                    treasury_share: entry.treasury_share,
                    delta: 0,
                    reason: format!(
                        "User share {} below floor {} (30% of {})",
                        entry.user_share, min_user, entry.incoming_value
                    ),
                });
            }
            if entry.treasury_share < min_treasury {
                violations.push(AuditViolation {
                    settlement_id: entry.settlement_id,
                    incoming: entry.incoming_value,
                    user_share: entry.user_share,
                    diverted: entry.diverted,
                    treasury_share: entry.treasury_share,
                    delta: 0,
                    reason: format!(
                        "Treasury share {} below floor {} (3% of {})",
                        entry.treasury_share, min_treasury, entry.incoming_value
                    ),
                });
            }
        }

        let invariant_holds = violations.is_empty();

        let audit_seal = {
            let mut h = Sha3_256::new();
            h.update(participant_id.as_bytes());
            h.update(ledger.entries.len().to_le_bytes());
            h.update(&[invariant_holds as u8]);
            h.update(total_incoming.to_le_bytes());
            hex::encode(h.finalize())
        };

        LedgerAuditResult {
            participant_id: participant_id.to_string(),
            audited_at: Utc::now(),
            entry_count: ledger.entries.len(),
            total_incoming,
            total_user_share: total_user,
            total_license_paydown: total_license,
            total_treasury,
            invariant_holds,
            violations,
            audit_seal,
        }
    }

    /// Register a dispute against a specific settlement.
    pub fn raise_dispute(&self, settlement_id: Uuid, participant_id: &str, claim: &str) -> DisputeRecord {
        let record = DisputeRecord {
            dispute_id: Uuid::new_v4(),
            settlement_id,
            participant_id: participant_id.to_string(),
            raised_at: Utc::now(),
            claim: claim.to_string(),
            resolved: false,
            resolution: None,
        };
        self.disputes.lock().expect("disputes lock: poisoned by a prior thread panic").push(record.clone());
        record
    }

    /// Resolve an open dispute by dispute_id. Returns `false` if not found.
    pub fn resolve_dispute(&self, dispute_id: Uuid, resolution: &str) -> bool {
        let mut disputes = self.disputes.lock().expect("disputes lock: poisoned by a prior thread panic");
        if let Some(d) = disputes.iter_mut().find(|d| d.dispute_id == dispute_id && !d.resolved) {
            d.resolved = true;
            d.resolution = Some(resolution.to_string());
            return true;
        }
        false
    }

    /// Return all unresolved disputes.
    pub fn open_disputes(&self) -> Vec<DisputeRecord> {
        self.disputes.lock().expect("disputes lock: poisoned by a prior thread panic").iter().filter(|d| !d.resolved).cloned().collect()
    }
}

impl Default for Arbiter {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Arbiter {
    fn name(&self) -> &'static str { "ARBITER" }
    fn division(&self) -> Division { Division::Judges }
    fn role(&self) -> &'static str { "Judge of Code Sovereignty + Escrow Governance" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::I, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(), message: e.to_string(),
        })?;

        let code_target = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);
        info!(trace_id = %ctx.trace_id, agent = self.name(), "ARBITER evaluating sovereignty");

        let verdict = self.evaluate_code(code_target);
        if !verdict.sovereign {
            warn!(trace_id = %ctx.trace_id, score = verdict.score, violations = ?verdict.violations,
                "ARBITER: sovereignty violations detected");
        }

        let output = serde_json::to_value(&verdict)
            .map_err(|e| VanguardError::SerializationError(e.to_string()))?;

        Ok(AgentResponse::new(self.name(), output, verdict.score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus { SovereigntyStatus::Sovereign }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use sovereign_escrow::ledger::{CurrencyType, DebtLedger};
    use sovereign_escrow::settlement::execute_settlement;

    fn clean_ledger() -> DebtLedger {
        DebtLedger::new(300_000, CurrencyType::Usd)
    }

    fn settled(target: u64, amounts: &[u64]) -> DebtLedger {
        let mut l = DebtLedger::new(target, CurrencyType::Usd);
        for &a in amounts { execute_settlement(Uuid::new_v4(), a, &mut l).unwrap(); }
        l
    }

    // AR-1: clean sovereign code produces score 100
    #[test]
    fn clean_code_is_sovereign() {
        let a = Arbiter::new();
        let v = a.evaluate_code("fn main() { println!(\"hello sovereign\"); }");
        assert!(v.sovereign);
        assert_eq!(v.score, 100);
        assert!(v.violations.is_empty());
    }

    // AR-2: extractive pattern drops score
    #[test]
    fn extractive_pattern_penalised() {
        let a = Arbiter::new();
        let v = a.evaluate_code("window.ga('send', 'event');");
        assert!(!v.sovereign);
        assert!(v.score < 100);
        assert!(!v.violations.is_empty());
    }

    // AR-3: hardcoded secret triggers Article V violation
    #[test]
    fn hardcoded_secret_triggers_article_v() {
        let a = Arbiter::new();
        let v = a.evaluate_code("let token = \"sk-abc123xyz\";");
        assert!(!v.sovereign);
        assert!(v.violations.iter().any(|x| x.contains("Article V")));
    }

    // AR-4: empty ledger audits clean
    #[test]
    fn empty_ledger_audits_clean() {
        let a = Arbiter::new();
        let l = clean_ledger();
        let r = a.audit_ledger("ar-p-001", &l);
        assert!(r.invariant_holds);
        assert!(r.violations.is_empty());
        assert_eq!(r.entry_count, 0);
    }

    // AR-5: settled ledger invariant holds across all entries
    #[test]
    fn settled_ledger_invariant_holds() {
        let a = Arbiter::new();
        let l = settled(300_000, &[1_000, 5_000, 333, 100_000]);
        let r = a.audit_ledger("ar-p-002", &l);
        assert!(r.invariant_holds, "violations: {:?}", r.violations);
        assert_eq!(r.entry_count, 4);
        // totals sum correctly
        assert_eq!(r.total_user_share + r.total_license_paydown + r.total_treasury, r.total_incoming);
    }

    // AR-6: audit_seal is a 64-char hex string
    #[test]
    fn audit_seal_is_hex64() {
        let a = Arbiter::new();
        let l = settled(300_000, &[1_000]);
        let r = a.audit_ledger("ar-p-003", &l);
        assert_eq!(r.audit_seal.len(), 64);
        assert!(r.audit_seal.chars().all(|c| c.is_ascii_hexdigit()));
    }

    // AR-7: dispute lifecycle — raise and resolve
    #[test]
    fn dispute_raise_and_resolve() {
        let a = Arbiter::new();
        let sid = Uuid::new_v4();
        let d = a.raise_dispute(sid, "ar-p-004", "Incorrect treasury share on settlement");
        assert!(!d.resolved);
        assert_eq!(a.open_disputes().len(), 1);

        let resolved = a.resolve_dispute(d.dispute_id, "Treasury recalculated — invariant confirmed.");
        assert!(resolved);
        assert!(a.open_disputes().is_empty());
    }

    // AR-8: resolving unknown dispute returns false
    #[test]
    fn resolve_unknown_dispute_returns_false() {
        let a = Arbiter::new();
        assert!(!a.resolve_dispute(Uuid::new_v4(), "no-op"));
    }
}
