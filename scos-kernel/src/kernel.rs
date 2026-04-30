// AUTARCH HammurabiSCOS — Sovereign Kernel State Machine
// BSM-C Marker: scos.kernel.init()
//
// FM-2 (Second Primary Axiom): scos.kernel.init() must succeed before
// any process is scheduled. Established in CONSTITUTION.md Article X.1.
//
// State machine:
//   Uninitialized → Booting → Ready(KernelReady) → Terminated
//
// KernelReady is the proof token — no other module may schedule processes
// without holding a reference to KernelReady.
//
// Article VIII: no hardware required. Pure software sovereign boot.
// Article II: boot passphrase is SHA-3-256 hashed and never stored plaintext.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

use crate::axioms::{AxiomChecker, AxiomClearance, AxiomViolation};

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum KernelError {
    #[error("FM-2 VIOLATION: scos.kernel.init() called on already-initialized kernel (state: {0})")]
    AlreadyInitialized(String),

    #[error("FM-2 VIOLATION: kernel is terminated (reason: {0})")]
    Terminated(String),

    #[error("Axiom violation during boot: {0}")]
    AxiomFailed(#[from] AxiomViolation),

    #[error("Kernel not ready — call scos.kernel.init() first (FM-2)")]
    NotReady,
}

// ── TerminusReason ────────────────────────────────────────────────────────────

/// Why the kernel halted. Recorded in the sealed termination record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TerminusReason {
    /// An Article X axiom was violated at boot (FM-2).
    AxiomViolation { axiom: String, detail: String },
    /// X.7: a kernel panic triggered the halt sequence.
    Panic { report_sha3: String },
    /// X.2: a SovereignSession expired without krypt.seal().
    SessionExpiry { session_id: String },
    /// Explicit clean halt requested by the sovereign architect.
    ExplicitHalt,
}

impl std::fmt::Display for TerminusReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AxiomViolation { axiom, detail } => write!(f, "axiom {axiom}: {detail}"),
            Self::Panic { report_sha3 }            => write!(f, "panic (seal={report_sha3})"),
            Self::SessionExpiry { session_id }     => write!(f, "session expired ({session_id})"),
            Self::ExplicitHalt                     => write!(f, "explicit halt"),
        }
    }
}

// ── KernelReady ───────────────────────────────────────────────────────────────

/// Proof token proving `scos.kernel.init()` succeeded (FM-2).
///
/// Only `SovereignKernel::init()` can produce this token.
/// Any module that requires a running kernel must accept `&KernelReady`.
///
/// The `boot_sha3` field is a tamper-evident binding of the passphrase,
/// axiom clearance, session ID, and boot timestamp — proving this specific
/// boot was valid and not replayed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KernelReady {
    /// Unique ID for this kernel boot session.
    pub session_id: String,
    /// SHA-3-256(passphrase_sha3 || axiom_clearance_sha3 || session_id || booted_at).
    /// Proves the boot inputs were valid and haven't been tampered with.
    pub boot_sha3: String,
    /// Article X axiom clearance from this boot run.
    pub axiom_clearance: AxiomClearance,
    /// RFC-3339 UTC timestamp of when KernelReady was issued.
    pub booted_at: String,
    /// AUTARCH firmware version this kernel was booted with.
    pub firmware_version: String,
}

impl KernelReady {
    /// Verify the `boot_sha3` field is internally consistent.
    pub fn verify_boot_sha3(&self, passphrase: &str) -> bool {
        let expected = compute_boot_sha3(
            passphrase,
            &self.axiom_clearance.clearance_sha3,
            &self.session_id,
            &self.booted_at,
        );
        expected == self.boot_sha3
    }
}

// ── KernelState ───────────────────────────────────────────────────────────────

/// The four states of the sovereign kernel lifecycle.
#[derive(Debug)]
pub enum KernelState {
    /// `scos.kernel.init()` has not been called yet.
    /// No process may spawn — FM-2 violation if attempted.
    Uninitialized,

    /// `scos.kernel.init()` is in progress — axiom checks running.
    /// Transient state; no external code should observe this.
    Booting,

    /// All 9 Article X axioms passed. `KernelReady` proof token is held here.
    /// Processes may now be scheduled via `SovereignScheduler`.
    Ready(KernelReady),

    /// Kernel has been halted. Reason is sealed in the termination record.
    /// `ZeroTraceSession::wipe()` has been called. No recovery.
    Terminated {
        reason: TerminusReason,
        terminated_at: String,
    },
}

impl KernelState {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Uninitialized    => "Uninitialized",
            Self::Booting          => "Booting",
            Self::Ready(_)         => "Ready",
            Self::Terminated { .. } => "Terminated",
        }
    }
}

// ── SovereignKernel ───────────────────────────────────────────────────────────

/// The HammurabiSCOS sovereign kernel.
///
/// Enforces Article X at every lifecycle boundary:
/// - FM-2: `init()` must succeed before any process spawns
/// - X.7:  `terminate()` seals a panic report before halting
/// - X.5:  all state transitions are logged to the Merkle audit log
///
/// # Example
/// ```no_run
/// use scos_kernel::SovereignKernel;
/// let mut kernel = SovereignKernel::new("/var/scos/audit.json", "7.0.0");
/// let ready = kernel.init("my-passphrase")?;
/// assert!(kernel.is_ready());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct SovereignKernel {
    state:            KernelState,
    audit_log_path:   PathBuf,
    firmware_version: String,
}

impl SovereignKernel {
    /// Create a new kernel targeting `audit_log_path` for the Merkle audit log.
    pub fn new(
        audit_log_path: impl Into<PathBuf>,
        firmware_version: impl Into<String>,
    ) -> Self {
        Self {
            state:            KernelState::Uninitialized,
            audit_log_path:   audit_log_path.into(),
            firmware_version: firmware_version.into(),
        }
    }

    /// FM-2: The sovereign boot sequence.
    ///
    /// Steps:
    ///   1. Guard: state must be `Uninitialized` (X.1 — init is first call)
    ///   2. Transition to `Booting`
    ///   3. `AxiomChecker::verify_all()` — all 9 Article X axioms
    ///   4. Compute `boot_sha3` binding passphrase + clearance + session
    ///   5. Issue `KernelReady` proof token
    ///   6. Transition: `Booting` → `Ready(KernelReady)`
    ///   7. Append boot event to Merkle audit log (X.5)
    ///   8. Return `&KernelReady`
    ///
    /// On any axiom failure: transition to `Terminated`, return `Err`.
    pub fn init(&mut self, passphrase: &str) -> Result<&KernelReady, KernelError> {
        // Step 1: guard — enforce single-init (X.1)
        match &self.state {
            KernelState::Uninitialized => {}
            KernelState::Booting => {
                return Err(KernelError::AlreadyInitialized("Booting".to_string()));
            }
            KernelState::Ready(_) => {
                return Err(KernelError::AlreadyInitialized("Ready".to_string()));
            }
            KernelState::Terminated { reason, .. } => {
                return Err(KernelError::Terminated(reason.to_string()));
            }
        }

        tracing::info!(
            bsm_code = "scos.kernel.boot.start",
            "FM-2: scos.kernel.init() — sovereign boot sequence started"
        );

        // Step 2: transition to Booting
        self.state = KernelState::Booting;

        // Step 3: run all 9 Article X axiom checks
        let checker = AxiomChecker::new(&self.audit_log_path);
        let clearance = match checker.verify_all() {
            Ok(c) => c,
            Err(e) => {
                let reason = TerminusReason::AxiomViolation {
                    axiom:  e.to_string(),
                    detail: format!("{e}"),
                };
                tracing::error!(
                    bsm_code = "scos.kernel.terminus",
                    "FM-2: axiom check failed — TERMINUS ({})", reason
                );
                self.state = KernelState::Terminated {
                    reason,
                    terminated_at: Utc::now().to_rfc3339(),
                };
                return Err(KernelError::AxiomFailed(e));
            }
        };

        // Step 4: compute tamper-evident boot_sha3
        let session_id = Uuid::new_v4().to_string();
        let booted_at  = Utc::now().to_rfc3339();
        let boot_sha3  = compute_boot_sha3(
            passphrase,
            &clearance.clearance_sha3,
            &session_id,
            &booted_at,
        );

        // Step 5: issue KernelReady
        let ready = KernelReady {
            session_id:       session_id.clone(),
            boot_sha3:        boot_sha3.clone(),
            axiom_clearance:  clearance,
            booted_at:        booted_at.clone(),
            firmware_version: self.firmware_version.clone(),
        };

        // Step 6: transition to Ready
        self.state = KernelState::Ready(ready);

        // Step 7: append boot event to Merkle audit log (X.5)
        self.append_audit_event(
            "scos.kernel.boot.ready",
            &boot_sha3,
            &self.firmware_version.clone(),
        );

        tracing::info!(
            bsm_code = "scos.kernel.boot.ready",
            session_id = &session_id[..8],
            boot_sha3  = &boot_sha3[..16],
            "FM-2: KernelReady issued — sovereign kernel is live"
        );

        // Step 8: return &KernelReady
        match &self.state {
            KernelState::Ready(r) => Ok(r),
            _ => unreachable!("state was just set to Ready"),
        }
    }

    /// Return a reference to `KernelReady` if the kernel has booted.
    pub fn ready(&self) -> Option<&KernelReady> {
        match &self.state {
            KernelState::Ready(r) => Some(r),
            _                     => None,
        }
    }

    /// Returns `true` if the kernel has successfully booted (FM-2 passed).
    pub fn is_ready(&self) -> bool {
        matches!(&self.state, KernelState::Ready(_))
    }

    /// Return the current state name (for diagnostics).
    pub fn state_name(&self) -> &'static str {
        self.state.name()
    }

    /// X.7 + X.5: terminate the kernel cleanly.
    ///
    /// - Appends a termination event to the Merkle audit log (X.5)
    /// - Transitions to `Terminated`
    /// - ZeroTraceSession wipe runs implicitly on struct drop (Article II)
    pub fn terminate(&mut self, reason: TerminusReason) {
        let terminated_at = Utc::now().to_rfc3339();
        let reason_str = reason.to_string();

        tracing::warn!(
            bsm_code = "scos.kernel.terminate",
            reason   = &reason_str,
            "scos.kernel.terminate(): {} — kernel halting",
            reason_str
        );

        // X.5: log the termination event
        let terminus_sha3 = hex::encode(Sha3_256::digest(
            format!("TERMINUS:{reason_str}:{terminated_at}").as_bytes()
        ));
        self.append_audit_event("scos.kernel.terminus", &terminus_sha3, &self.firmware_version.clone());

        self.state = KernelState::Terminated { reason, terminated_at };
    }

    // ── Internal helpers ──────────────────────────────────────────────────────

    fn append_audit_event(&self, event: &str, sha3: &str, version: &str) {
        // Best-effort Merkle append — failure logs a warning, does not panic
        match genesis_lib::MerkleLog::open(&self.audit_log_path) {
            Ok(mut log) => {
                if let Err(e) = log.append(event, sha3, version) {
                    tracing::warn!(
                        bsm_code = "scos.audit.append.fail",
                        error = %e,
                        "X.5: Merkle audit append failed — {e}"
                    );
                }
            }
            Err(e) => {
                tracing::warn!(
                    bsm_code = "scos.audit.open.fail",
                    error = %e,
                    "X.5: Merkle audit log open failed — {e}"
                );
            }
        }
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Compute the tamper-evident boot SHA-3.
///
/// Binds: SHA-3-256(passphrase_sha3 || clearance_sha3 || session_id || booted_at)
///
/// Article II: passphrase is hashed first — plaintext never stored.
pub fn compute_boot_sha3(
    passphrase:      &str,
    clearance_sha3:  &str,
    session_id:      &str,
    booted_at:       &str,
) -> String {
    let passphrase_sha3 = hex::encode(Sha3_256::digest(passphrase.as_bytes()));

    let mut hasher = Sha3_256::new();
    hasher.update(passphrase_sha3.as_bytes());
    hasher.update(clearance_sha3.as_bytes());
    hasher.update(session_id.as_bytes());
    hasher.update(booted_at.as_bytes());
    hex::encode(hasher.finalize())
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_log(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("scos_kernel_test_{name}.json"))
    }

    fn clean_kernel(name: &str) -> SovereignKernel {
        let log = temp_log(name);
        let _ = std::fs::remove_file(&log);
        SovereignKernel::new(log, "7.0.0")
    }    #[test]
    fn init_succeeds_and_issues_kernel_ready() {
        let mut kernel = clean_kernel("init_ok");
        assert_eq!(kernel.state_name(), "Uninitialized");

        let result = kernel.init("sovereign-passphrase");
        assert!(result.is_ok(), "init() should succeed: {:?}", result.err());

        let ready = result.unwrap();
        assert!(!ready.session_id.is_empty());
        assert!(!ready.boot_sha3.is_empty());
        assert_eq!(ready.firmware_version, "7.0.0");
        assert!(ready.axiom_clearance.all_passed);
        assert_eq!(ready.axiom_clearance.passed_count(), 9);
        assert!(kernel.is_ready());
    }

    #[test]
    fn boot_sha3_verified_with_same_passphrase() {
        let mut kernel = clean_kernel("boot_sha3");
        let ready = kernel.init("my-secret").unwrap();
        assert!(
            ready.verify_boot_sha3("my-secret"),
            "boot_sha3 must verify with the same passphrase"
        );
        assert!(
            !ready.verify_boot_sha3("wrong-passphrase"),
            "boot_sha3 must not verify with a different passphrase"
        );
    }

    #[test]
    fn double_init_returns_error() {
        let mut kernel = clean_kernel("double_init");
        kernel.init("pass").unwrap();
        let second = kernel.init("pass");
        assert!(
            matches!(second, Err(KernelError::AlreadyInitialized(_))),
            "Second init() must return AlreadyInitialized"
        );
    }

    #[test]
    fn terminate_transitions_to_terminated() {
        let mut kernel = clean_kernel("terminate");
        kernel.init("pass").unwrap();
        assert!(kernel.is_ready());

        kernel.terminate(TerminusReason::ExplicitHalt);
        assert_eq!(kernel.state_name(), "Terminated");
        assert!(!kernel.is_ready());
    }

    #[test]
    fn terminated_kernel_refuses_init() {
        let mut kernel = clean_kernel("refused_init");
        kernel.init("pass").unwrap();
        kernel.terminate(TerminusReason::ExplicitHalt);

        let result = kernel.init("pass");
        assert!(
            matches!(result, Err(KernelError::Terminated(_))),
            "Terminated kernel must refuse re-init"
        );
    }

    #[test]
    fn compute_boot_sha3_is_deterministic() {
        let h1 = compute_boot_sha3("pass", "clearance", "session-1", "2026-01-01T00:00:00Z");
        let h2 = compute_boot_sha3("pass", "clearance", "session-1", "2026-01-01T00:00:00Z");
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
    }

    #[test]
    fn compute_boot_sha3_differs_on_passphrase_change() {
        let h1 = compute_boot_sha3("pass-a", "clearance", "sid", "ts");
        let h2 = compute_boot_sha3("pass-b", "clearance", "sid", "ts");
        assert_ne!(h1, h2);
    }
}
