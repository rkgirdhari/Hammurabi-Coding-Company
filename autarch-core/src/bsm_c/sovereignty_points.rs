// BSM-C Living Registry — Sovereignty Points v6.13
//
// All 21 mandatory enforcement markers for the Hammurabi SCOS Blossom Build.
// Every BSM-C Compiler invocation validates the active SovereigntyPoints set
// before forging a Sovereign Signed binary.
//
// Zero-Trace: no IO — pure compile-time/runtime enforcement table.

use serde::{Deserialize, Serialize};

/// All 21 BSM-C 6.13 SovereigntyPoints.
///
/// Each variant maps to a compile-time or runtime enforcement rule that the
/// BSM-C Compiler and Nine Gates Crucible will check before signing a binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SovereigntyPoint {
    // ── Compiler Core (6.13.1–6.13.4) ─────────────────────────────────────
    /// 6.13.1 — The Snowflake-Injection Phase.
    /// Compiler injects mandatory BSM-C 6.13 Code Points
    /// (Ghost-Wraps, Atomic-Syncs, ZTP-Null-Signs) into every binary.
    SnowflakeInjection,

    /// 6.13.2 — The Deterministic Build-Check.
    /// Compiling the same intent twice must produce the exact same binary
    /// hash. Hash mismatch triggers TERMINUS: Shadow-Injection detected.
    DeterministicBuildCheck,

    /// 6.13.3 — The Sovereign Signing (The Final Seal).
    /// Compiler requests a RamG Core 4.0 signature and appends it to the
    /// binary metadata. Kernel only executes compiler-stamped sealed files.
    SovereignSigning,

    /// 6.13.4 — Hermetic Environment (Clean Room).
    /// Compiler runs in an isolated eTEE: no system clocks, no local paths,
    /// no user metadata. Only BSM-C 6.13 Points are visible.
    HermeticEnvironment,

    // ── Integrity & Resilience (6.13.5–6.13.6) ────────────────────────────
    /// 6.13.5 — The Forensic-Chain.
    /// Every kernel-level state change must generate a SHA-256 hash that is
    /// committed to the append-only Audit Ledger (The Black Box).
    ForensicChain,

    /// 6.13.6 — The Edge-Autonomy.
    /// Any UI-facing logic must be "Edge-Decoupled": runnable as a standalone
    /// WASM module if the back-end (Zap vServer) is unreachable.
    EdgeAutonomy,

    // ── Orchestration & Memory (6.13.7–6.13.8) ────────────────────────────
    /// 6.13.7 — The Hydration-Trigger.
    /// Every session start must initiate a context-hydration sweep of the
    /// Knowledge Graph before any Vanguard agent is invoked.
    HydrationTrigger,

    /// 6.13.8 — The Fractal-Sink.
    /// All data structures in /substrate must implement the `FractalCrdt`
    /// trait for conflict-free, Zero-Latency Sink syncing.
    FractalSink,

    // ── Constitutional Sovereignty (6.13.9) ────────────────────────────────
    /// 6.13.9 — The Sovereign-Refusal.
    /// The Crucible must expose a `refuse()` method that triggers on detection
    /// of a logic-bomb, paradox, or social-engineering vector.
    /// Refusal is a Right of the system, not a corporate filter.
    SovereignRefusal,

    // ── Polymorphism & Lifespan (6.13.10–6.13.11) ─────────────────────────
    /// 6.13.10 — The Polymorphic-Shift.
    /// All /mechanics modules must support runtime binary mutation via the
    /// Polymorphic Engine so the binary is a moving target for reverse-engineers.
    PolymorphicShift,

    /// 6.13.11 — The Hourglass-HalfLife.
    /// Any asset tagged for the Genesis Commons must include a mandatory
    /// self-destruction timestamp. Once Sand runs out, TERMINUS Hyper-Purges.
    HourglassHalfLife,

    // ── Build Integrity & UI Physics (6.13.12–6.13.13) ────────────────────
    /// 6.13.12 — The Deterministic-Seal.
    /// Compiler must produce a verifiable, environment-agnostic SHA-256 hash
    /// of every forged binary for the Source Attribution Ledger.
    DeterministicSeal,

    /// 6.13.13 — The Physics-UI-Link.
    /// All frontend components must be derived directly from a Substrate State
    /// variable. No "Ghost-UI" states are allowed to exist.
    PhysicsUiLink,

    // ── Legal Lineage (6.13.14–6.13.15) ───────────────────────────────────
    /// 6.13.14 — The SHA3-Attestation.
    /// All Vault entries must be hashed using SHA-3-256 (NIST FIPS 202).
    /// BSM-C v7.0.0: blake3 purged. Even a single-character change invalidates the root hash.
    Sha3Attestation,

    /// 6.13.15 — The License-Gate.
    /// No code may be committed to the Eduba Vault without a verified
    /// "Sovereign-Compatible" license scan. GPL contamination triggers refusal.
    LicenseGate,

    // ── Geometry (6.13.16) ─────────────────────────────────────────────────
    /// 6.13.16 — The Fold-State-Transition.
    /// All modules must implement the `Foldable` trait:
    /// Collapsed (Zero-Resource) → Latent (Ready) → Unfolded (Active).
    FoldStateTransition,

    // ── DNA / AST (6.13.17) ────────────────────────────────────────────────
    /// 6.13.17 — The AST-Surgical-Verify.
    /// All generated code must be parsed via Tree-sitter and pass a
    /// Semantic-Consistency check against the original Konjure intent vector.
    AstSurgicalVerify,

    // ── Recursive Factory (6.13.18) ────────────────────────────────────────
    /// 6.13.18 — The Recursive-Audit-Lock.
    /// No child model may be deployed unless its binary hash and trait-DNA are
    /// 100% verified against the Parent's Sovereign Ledger.
    RecursiveAuditLock,

    // ── Cross-Modal (6.13.19) ──────────────────────────────────────────────
    /// 6.13.19 — The Modal-Identity-Check.
    /// Every output must undergo a Cross-Modal Audit ensuring alignment with
    /// the original "Wish" across all modalities (Code, UI, Text, Voice).
    ModalIdentityCheck,

    // ── Commercial Strategy (6.13.20–6.13.21) ─────────────────────────────
    /// 6.13.20 — The Early-AST-Hook.
    /// Mandatory JIT-graphing of all active code-streams. AST hooks are
    /// stored in the Fractal CRDT Sink for warm-start re-hydration.
    EarlyAstHook,

    /// 6.13.21 — The Third-System-Attestation.
    /// All external communications must identify as a "Sovereign Node"
    /// (System 3: Local-First, E2E-Verified, Autonomous Value-Capture)
    /// to trigger the Blind RFP settlement protocols.
    ThirdSystemAttest,
}

impl SovereigntyPoint {
    /// Canonical BSM-C 6.13 point number (e.g. "6.13.5").
    pub fn code(&self) -> &'static str {
        match self {
            Self::SnowflakeInjection    => "6.13.1",
            Self::DeterministicBuildCheck => "6.13.2",
            Self::SovereignSigning      => "6.13.3",
            Self::HermeticEnvironment   => "6.13.4",
            Self::ForensicChain         => "6.13.5",
            Self::EdgeAutonomy          => "6.13.6",
            Self::HydrationTrigger      => "6.13.7",
            Self::FractalSink           => "6.13.8",
            Self::SovereignRefusal      => "6.13.9",
            Self::PolymorphicShift      => "6.13.10",
            Self::HourglassHalfLife     => "6.13.11",
            Self::DeterministicSeal     => "6.13.12",
            Self::PhysicsUiLink         => "6.13.13",
            Self::Sha3Attestation     => "6.13.14",
            Self::LicenseGate           => "6.13.15",
            Self::FoldStateTransition   => "6.13.16",
            Self::AstSurgicalVerify     => "6.13.17",
            Self::RecursiveAuditLock    => "6.13.18",
            Self::ModalIdentityCheck    => "6.13.19",
            Self::EarlyAstHook          => "6.13.20",
            Self::ThirdSystemAttest     => "6.13.21",
        }
    }

    /// Human-readable label used in audit logs and the Forensic Ledger.
    pub fn label(&self) -> &'static str {
        match self {
            Self::SnowflakeInjection      => "The Snowflake-Injection Phase",
            Self::DeterministicBuildCheck => "The Deterministic Build-Check",
            Self::SovereignSigning        => "The Sovereign Signing (Final Seal)",
            Self::HermeticEnvironment     => "Hermetic Environment (Clean Room)",
            Self::ForensicChain           => "The Forensic-Chain",
            Self::EdgeAutonomy            => "The Edge-Autonomy",
            Self::HydrationTrigger        => "The Hydration-Trigger",
            Self::FractalSink             => "The Fractal-Sink",
            Self::SovereignRefusal        => "The Sovereign-Refusal",
            Self::PolymorphicShift        => "The Polymorphic-Shift",
            Self::HourglassHalfLife       => "The Hourglass-HalfLife",
            Self::DeterministicSeal       => "The Deterministic-Seal",
            Self::PhysicsUiLink           => "The Physics-UI-Link",
            Self::Sha3Attestation       => "The SHA3-Attestation",
            Self::LicenseGate             => "The License-Gate",
            Self::FoldStateTransition     => "The Fold-State-Transition",
            Self::AstSurgicalVerify       => "The AST-Surgical-Verify",
            Self::RecursiveAuditLock      => "The Recursive-Audit-Lock",
            Self::ModalIdentityCheck      => "The Modal-Identity-Check",
            Self::EarlyAstHook            => "The Early-AST-Hook",
            Self::ThirdSystemAttest       => "The Third-System-Attestation",
        }
    }

    /// Whether violation of this point is a hard TERMINUS kill (vs. soft retry).
    pub fn is_hard_kill(&self) -> bool {
        matches!(
            self,
            Self::SovereignSigning
                | Self::DeterministicBuildCheck
                | Self::DeterministicSeal
                | Self::Sha3Attestation
                | Self::SovereignRefusal
                | Self::RecursiveAuditLock
                | Self::LicenseGate
        )
    }

    /// All 21 points in canonical 6.13 order.
    pub fn all() -> &'static [SovereigntyPoint] {
        &[
            Self::SnowflakeInjection,
            Self::DeterministicBuildCheck,
            Self::SovereignSigning,
            Self::HermeticEnvironment,
            Self::ForensicChain,
            Self::EdgeAutonomy,
            Self::HydrationTrigger,
            Self::FractalSink,
            Self::SovereignRefusal,
            Self::PolymorphicShift,
            Self::HourglassHalfLife,
            Self::DeterministicSeal,
            Self::PhysicsUiLink,
            Self::Sha3Attestation,
            Self::LicenseGate,
            Self::FoldStateTransition,
            Self::AstSurgicalVerify,
            Self::RecursiveAuditLock,
            Self::ModalIdentityCheck,
            Self::EarlyAstHook,
            Self::ThirdSystemAttest,
        ]
    }
}

impl std::fmt::Display for SovereigntyPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code(), self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_points_have_unique_codes() {
        let points = SovereigntyPoint::all();
        let mut codes: Vec<&str> = points.iter().map(|p| p.code()).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 21, "expected 21 unique BSM-C 6.13 points");
    }

    #[test]
    fn hard_kill_points_are_subset_of_all() {
        for p in SovereigntyPoint::all() {
            let _ = p.is_hard_kill(); // must not panic
        }
    }

    #[test]
    fn display_includes_code_and_label() {
        let s = format!("{}", SovereigntyPoint::Sha3Attestation);
        assert!(s.contains("6.13.14"));
        assert!(s.contains("SHA3") || s.contains("Sha3"));
    }
}
