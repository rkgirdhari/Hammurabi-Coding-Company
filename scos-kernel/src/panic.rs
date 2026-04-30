// AUTARCH HammurabiSCOS — Kernel Panic Handler
// BSM-C Marker: scos.panic
//
// X.7: A kernel panic must produce a SHA-3-256 sealed PanicReport before halting.
// X.5: The sealed report is appended to the Merkle audit log.
//
// Design:
//   1. seal_report() builds PanicReport with SHA-3-256(all fields)
//   2. handle_panic() appends to Merkle log → triggers kernel termination
//   3. ZeroTraceSession wipe runs on kernel drop (Article II)

use sha3::{Digest, Sha3_256};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum PanicError {
    #[error("PanicReport seal failed: empty message")]
    EmptyMessage,

    #[error("Merkle append failed: {0}")]
    AuditAppendFailed(String),
}

// ── PanicReport ───────────────────────────────────────────────────────────────

/// A cryptographically-sealed kernel panic record.
///
/// The `seal_sha3` field binds all other fields so the report cannot be
/// tampered with after the fact (Article X.7).
///
/// ## Seal construction (deterministic)
/// ```text
/// seal_sha3 = SHA-3-256(
///   panic_id || message || location || firmware_version || occurred_at
/// )
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanicReport {
    /// UUID v4 — unique panic identifier.
    pub panic_id: String,
    /// Human-readable panic message.
    pub message: String,
    /// Source location (file:line or module path).
    pub location: String,
    /// AUTARCH firmware version at time of panic.
    pub firmware_version: String,
    /// RFC-3339 UTC timestamp.
    pub occurred_at: String,
    /// SHA-3-256 of (panic_id || message || location || firmware_version || occurred_at).
    /// Article X.7: proves the report was not modified after sealing.
    pub seal_sha3: String,
}

impl PanicReport {
    /// Verify the `seal_sha3` is internally consistent.
    pub fn verify_seal(&self) -> bool {
        let expected = compute_panic_seal(
            &self.panic_id,
            &self.message,
            &self.location,
            &self.firmware_version,
            &self.occurred_at,
        );
        expected == self.seal_sha3
    }
}

// ── KernelPanic ───────────────────────────────────────────────────────────────

/// Sovereign kernel panic handler.
///
/// `seal_report()` creates a tamper-evident `PanicReport`.
/// `handle_panic()` appends it to the Merkle audit log and returns
/// the sealed report for the caller (typically `SovereignKernel::terminate()`).
pub struct KernelPanic {
    firmware_version: String,
    audit_log_path:   std::path::PathBuf,
}

impl KernelPanic {
    /// Create a new panic handler.
    pub fn new(
        firmware_version: impl Into<String>,
        audit_log_path:   impl Into<std::path::PathBuf>,
    ) -> Self {
        Self {
            firmware_version: firmware_version.into(),
            audit_log_path:   audit_log_path.into(),
        }
    }

    /// X.7 — Build and seal a PanicReport.
    ///
    /// Returns `Err(PanicError::EmptyMessage)` if `message` is blank.
    pub fn seal_report(
        &self,
        message:  impl Into<String>,
        location: impl Into<String>,
    ) -> Result<PanicReport, PanicError> {
        let message = message.into();
        if message.trim().is_empty() {
            return Err(PanicError::EmptyMessage);
        }

        let panic_id    = Uuid::new_v4().to_string();
        let location    = location.into();
        let occurred_at = chrono::Utc::now().to_rfc3339();
        let seal_sha3   = compute_panic_seal(
            &panic_id,
            &message,
            &location,
            &self.firmware_version,
            &occurred_at,
        );

        Ok(PanicReport {
            panic_id,
            message,
            location,
            firmware_version: self.firmware_version.clone(),
            occurred_at,
            seal_sha3,
        })
    }

    /// X.7 + X.5 — Seal the panic and append to Merkle audit log.
    ///
    /// Returns the sealed `PanicReport`. The caller must then call
    /// `SovereignKernel::terminate(TerminusReason::Panic { report_sha3 })`.
    pub fn handle_panic(
        &self,
        message:  impl Into<String>,
        location: impl Into<String>,
    ) -> PanicReport {
        let report = self
            .seal_report(message, location)
            .unwrap_or_else(|_| {
                // Fallback: if sealing fails, create a minimal report
                let occurred_at = chrono::Utc::now().to_rfc3339();
                let panic_id    = Uuid::new_v4().to_string();
                let seal_sha3   = compute_panic_seal(
                    &panic_id,
                    "panic seal failed",
                    "scos-kernel/src/panic.rs",
                    &self.firmware_version,
                    &occurred_at,
                );
                PanicReport {
                    panic_id,
                    message:          "panic seal failed".to_string(),
                    location:         "scos-kernel/src/panic.rs".to_string(),
                    firmware_version: self.firmware_version.clone(),
                    occurred_at,
                    seal_sha3,
                }
            });

        // X.5: append to Merkle audit log
        match genesis_lib::MerkleLog::open(&self.audit_log_path) {
            Ok(mut log) => {
                let _ = log.append(
                    "scos.kernel.panic",
                    &report.seal_sha3,
                    &self.firmware_version,
                );
            }
            Err(e) => {
                tracing::error!(
                    bsm_code = "scos.panic.audit.fail",
                    error    = %e,
                    "X.5: CRITICAL — panic audit append failed: {e}"
                );
            }
        }

        tracing::error!(
            bsm_code   = "scos.kernel.panic",
            panic_id   = &report.panic_id[..8],
            seal_sha3  = &report.seal_sha3[..16],
            "X.7: KernelPanic sealed — {} — kernel must terminate", report.message
        );

        report
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Compute the tamper-evident panic seal.
///
/// SHA-3-256(panic_id || message || location || firmware_version || occurred_at)
pub fn compute_panic_seal(
    panic_id:         &str,
    message:          &str,
    location:         &str,
    firmware_version: &str,
    occurred_at:      &str,
) -> String {
    let mut hasher = Sha3_256::new();
    hasher.update(panic_id.as_bytes());
    hasher.update(message.as_bytes());
    hasher.update(location.as_bytes());
    hasher.update(firmware_version.as_bytes());
    hasher.update(occurred_at.as_bytes());
    hex::encode(hasher.finalize())
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn handler() -> KernelPanic {
        let log = std::env::temp_dir().join(format!("scos_panic_{}.json", uuid::Uuid::new_v4()));
        KernelPanic::new("7.0.0", log)
    }

    #[test]
    fn seal_report_produces_valid_seal() {
        let h = handler();
        let report = h
            .seal_report("test panic message", "scos-kernel/src/panic.rs:42")
            .unwrap();

        assert!(!report.seal_sha3.is_empty());
        assert_eq!(report.seal_sha3.len(), 64);
        assert!(report.verify_seal(), "PanicReport seal must verify");
    }

    #[test]
    fn empty_message_returns_error() {
        let h = handler();
        let result = h.seal_report("   ", "location");
        assert!(
            matches!(result, Err(PanicError::EmptyMessage)),
            "empty message must return EmptyMessage error"
        );
    }

    #[test]
    fn seal_sha3_is_deterministic_for_same_inputs() {
        let h1 = compute_panic_seal("id", "msg", "loc", "7.0.0", "ts");
        let h2 = compute_panic_seal("id", "msg", "loc", "7.0.0", "ts");
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
    }

    #[test]
    fn seal_sha3_differs_on_message_change() {
        let h1 = compute_panic_seal("id", "msg-a", "loc", "7.0.0", "ts");
        let h2 = compute_panic_seal("id", "msg-b", "loc", "7.0.0", "ts");
        assert_ne!(h1, h2);
    }

    #[test]
    fn handle_panic_returns_verified_report() {
        let h = handler();
        let report = h.handle_panic(
            "test handle_panic message",
            "scos-kernel/src/panic.rs:test"
        );
        assert!(report.verify_seal(), "handle_panic report must verify");
        assert_eq!(report.firmware_version, "7.0.0");
    }

    #[test]
    fn panic_report_tamper_detection() {
        let h = handler();
        let mut report = h.seal_report("original", "loc").unwrap();
        assert!(report.verify_seal());

        // Tamper with the message
        report.message = "tampered".to_string();
        assert!(!report.verify_seal(), "tampered report must fail verify");
    }
}
