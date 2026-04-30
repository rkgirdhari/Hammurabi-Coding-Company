// Monitor — Software-only userspace backend
//
// AUTARCH Sovereign uses NO kernel eBPF / CAP_BPF.
// Three Absolutes: Zero Cloud, Zero Trace, Zero Cost — no kernel capabilities required.
// All process and syscall monitoring is done entirely in userspace via /proc + tokio.
//
// Article VII.3 — "The monitor shall be purely userspace and require no elevated privileges."
// This module is kept for API compatibility but simply delegates to UserspaceMonitor.

use anyhow::Result;

/// Stub retained for API compatibility — always redirects to userspace.
/// There is no eBPF code path in AUTARCH Sovereign.
pub struct EbpfMonitor;

impl EbpfMonitor {
    /// Always returns Err — eBPF is not used in AUTARCH Sovereign.
    /// Monitor::new() uses UserspaceMonitor directly; this path is never taken.
    pub fn try_init() -> Result<Self> {
        Err(anyhow::anyhow!(
            "eBPF code path disabled — AUTARCH Sovereign is 100% software. \
             UserspaceMonitor is the universal backend."
        ))
    }
}

/// Always false — eBPF is not used.
pub fn has_cap_bpf() -> bool { false }

