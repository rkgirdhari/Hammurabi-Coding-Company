// Nine Gates of Sovereignty — BSM-C Living Registry
//
// Every Ripple (intent) must pass all nine gates before it becomes an
// executable Sovereign Command in the Hammurabi SCOS.
//
// Gate order is strict and sequential. A failure in any gate triggers
// either a soft retry (gates 1–8) or a TERMINUS Hard-Kill (gate 9).
//
// Zero-Trace: gate state lives in RAM only — never written to disk.

pub mod registry;

use serde::{Deserialize, Serialize};

/// The nine validation stages every intent must clear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Gate {
    /// Gate 1 — Identity (The RamG Handshake).
    /// Does the intent carry the unique cryptographic signature of
    /// RamG Core 4.0? Prevents unauthorized "ghost" processes from
    /// hijacking the swarm.
    Identity = 1,

    /// Gate 2 — Constitutional Alignment (The R9 Filter).
    /// Does the action violate any of the Nine Canonicles of the
    /// Constitution? Blocks pings to Google/Microsoft APIs, unencrypted
    /// "Clear" state writes, and any telemetry vectors.
    ConstitutionalAlignment = 2,

    /// Gate 3 — Taxonomic Integrity (The BSM-CODE Check).
    /// Is the data or code correctly classified within the 600+ BSM-CODEs?
    /// Every asset must have a Home in the Eduba Vault. Unclassified
    /// "slop" is rejected until the Scribe Vanguard categorizes it.
    TaxonomicIntegrity = 3,

    /// Gate 4 — Fact Verification (The Truth Sentry).
    /// Are the claims in this output anchored to a verified local source
    /// (ROM)? Hallucinated facts or unverified external claims are killed
    /// here by the Fact Verification Protocol.
    FactVerification = 4,

    /// Gate 5 — Zero-Trace Audit (The ZTP Scan).
    /// Has the code been written to include the drop implementation for
    /// Hyper-Purging? Code that leaves Digital Breadcrumbs or persistent
    /// logs on the vServer is sent back to the Tailoring-Thread.
    ZeroTraceAudit = 5,

    /// Gate 6 — Resource Equilibrium (The Load Gate).
    /// Does this action exceed the allocated VRAM/CPU budget for the
    /// current Virtual Tick? Forces Konjure to re-queue tasks when the
    /// Iron is too hot. Prevents the Thirty Vanguard from crashing hardware.
    ResourceEquilibrium = 6,

    /// Gate 7 — Cryptographic Multi-Sig (The Dual-Handshake).
    /// Does this transaction carry the necessary multi-signatures for
    /// the SDBP ($VVV)? Both sender and receiver must have signed the
    /// intent — especially mandatory for Shard Safe Harbor operations.
    CryptographicMultiSig = 7,

    /// Gate 8 — Evolutionary Stability (The Chare Audit).
    /// Does this Technique Expansion degrade the system's stability?
    /// Chare evaluates whether the new code path is an improvement or
    /// a Bad Mutation. Bad Mutations are pruned before reaching Gate 9.
    EvolutionaryStability = 8,

    /// Gate 9 — TERMINUS (The Executioner).
    /// The Final Bit-Level Audit. If all 8 previous gates are green,
    /// TERMINUS applies the Sovereign Signature. The code is Signed and
    /// Sealed for execution. Any failure here triggers a Hard-Kill.
    Terminus = 9,
}

impl Gate {
    /// Human-readable gate title from the BSM-C Living Registry.
    pub fn title(&self) -> &'static str {
        match self {
            Self::Identity               => "Identity (The RamG Handshake)",
            Self::ConstitutionalAlignment => "Constitutional Alignment (The R9 Filter)",
            Self::TaxonomicIntegrity     => "Taxonomic Integrity (The BSM-CODE Check)",
            Self::FactVerification       => "Fact Verification (The Truth Sentry)",
            Self::ZeroTraceAudit         => "Zero-Trace Audit (The ZTP Scan)",
            Self::ResourceEquilibrium    => "Resource Equilibrium (The Load Gate)",
            Self::CryptographicMultiSig  => "Cryptographic Multi-Sig (The Dual-Handshake)",
            Self::EvolutionaryStability  => "Evolutionary Stability (The Chare Audit)",
            Self::Terminus               => "TERMINUS (The Executioner)",
        }
    }

    /// Whether a failure here is a Hard-Kill (true) vs. soft retry (false).
    pub fn is_hard_kill_on_failure(&self) -> bool {
        matches!(self, Self::Terminus)
    }

    /// All nine gates in strict sequential order.
    pub fn all() -> &'static [Gate] {
        &[
            Self::Identity,
            Self::ConstitutionalAlignment,
            Self::TaxonomicIntegrity,
            Self::FactVerification,
            Self::ZeroTraceAudit,
            Self::ResourceEquilibrium,
            Self::CryptographicMultiSig,
            Self::EvolutionaryStability,
            Self::Terminus,
        ]
    }
}

impl std::fmt::Display for Gate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Gate {} — {}", *self as u8, self.title())
    }
}

/// Result of running a single gate check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateResult {
    pub gate: Gate,
    pub passed: bool,
    /// Reason for failure, if any.
    pub reason: Option<String>,
}

impl GateResult {
    pub fn pass(gate: Gate) -> Self {
        Self { gate, passed: true, reason: None }
    }

    pub fn fail(gate: Gate, reason: impl Into<String>) -> Self {
        Self { gate, passed: false, reason: Some(reason.into()) }
    }
}

/// The Nine Gates gauntlet result for a single intent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GauntletResult {
    pub results: Vec<GateResult>,
    /// True only if all 9 gates passed.
    pub sovereign: bool,
    /// Index of the first failing gate (0-based), if any.
    pub first_failure: Option<usize>,
}

impl GauntletResult {
    pub fn from_results(results: Vec<GateResult>) -> Self {
        let first_failure = results.iter().position(|r| !r.passed);
        let sovereign = first_failure.is_none();
        Self { results, sovereign, first_failure }
    }
}

/// Trait that every module subject to Nine Gates validation must implement.
pub trait NineGatesCompliant {
    /// Run all nine gates against this item and return the gauntlet result.
    fn open_gauntlet(&self) -> GauntletResult;

    /// Convenience: returns true only if all 9 gates pass.
    fn is_sovereign(&self) -> bool {
        self.open_gauntlet().sovereign
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_gates_in_order() {
        let gates = Gate::all();
        assert_eq!(gates.len(), 9);
        for (i, g) in gates.iter().enumerate() {
            assert_eq!(*g as usize, i + 1);
        }
    }

    #[test]
    fn only_terminus_is_hard_kill() {
        for gate in Gate::all() {
            if *gate == Gate::Terminus {
                assert!(gate.is_hard_kill_on_failure());
            } else {
                assert!(!gate.is_hard_kill_on_failure());
            }
        }
    }

    #[test]
    fn gauntlet_sovereign_when_all_pass() {
        let results: Vec<GateResult> = Gate::all().iter().map(|g| GateResult::pass(*g)).collect();
        let gauntlet = GauntletResult::from_results(results);
        assert!(gauntlet.sovereign);
        assert!(gauntlet.first_failure.is_none());
    }

    #[test]
    fn gauntlet_not_sovereign_on_first_failure() {
        let mut results: Vec<GateResult> =
            Gate::all().iter().map(|g| GateResult::pass(*g)).collect();
        results[4] = GateResult::fail(Gate::ZeroTraceAudit, "persistent log detected");
        let gauntlet = GauntletResult::from_results(results);
        assert!(!gauntlet.sovereign);
        assert_eq!(gauntlet.first_failure, Some(4));
    }
}
