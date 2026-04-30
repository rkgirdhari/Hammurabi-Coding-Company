// AUTARCH Sovereign — Monitor Error Types
// BSM-C v7.0.0 · Zero-Trace: error messages must not embed sensitive process data.

use thiserror::Error;

/// All errors that can occur within the sovereign monitor.
#[derive(Debug, Error)]
pub enum MonitorError {
    #[error("kernel not ready: FM-2 gate has not been cleared")]
    KernelNotReady,

    #[error("snapshot collection failed: {0}")]
    SnapshotFailed(String),

    #[error("audit seal mismatch: SHA-3 snapshot integrity check failed")]
    AuditSealMismatch,

    #[error("event buffer full: cannot accept more events until buffer is drained")]
    EventBufferFull,

    #[error("highway not available: highway subsystem was not provided to the dashboard")]
    HighwayNotAvailable,

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
