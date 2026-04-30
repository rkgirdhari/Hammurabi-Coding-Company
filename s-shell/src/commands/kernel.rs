// AUTARCH HammurabiSCOS — `kernel` command handler
// BSM-C Marker: shell.cmd.kernel

use crate::{
    commands::{CommandResult, KernelSub},
    shell::SovereignShell,
};
use scos_kernel::TerminusReason;
use serde_json::json;

pub fn handle(shell: &mut SovereignShell, sub: KernelSub) -> CommandResult {
    match sub {
        KernelSub::Boot { passphrase } => {
            if shell.kernel_ready() {
                return CommandResult::err("Kernel already running. Halt first.");
            }
            match shell.boot_kernel(&passphrase) {
                Ok(ready) => {
                    let sid = ready.session_id[..8].to_string();
                    let sha = ready.boot_sha3[..16].to_string();
                    let fw  = ready.firmware_version.clone();
                    let ax  = ready.axiom_clearance.passed_count();
                    CommandResult {
                        text: format!(
                            "✓ Kernel ready\n  Session: {sid}…\n  Boot SHA-3: {sha}…\n  Axioms: {ax}/9\n  Firmware: {fw}"
                        ),
                        json: json!({
                            "ok": true,
                            "kernel": {
                                "session_id":    sid,
                                "boot_sha3":     sha,
                                "axioms_passed": ax,
                                "firmware":      fw,
                            }
                        }),
                        success:     true,
                        should_exit: false,
                    }
                }
                Err(e) => CommandResult::err(format!("Kernel boot failed: {e}")),
            }
        }

        KernelSub::Status => {
            let state = shell.kernel().state_name().to_string();
            let details = if let Some(r) = shell.ready_token() {
                format!(
                    "  Session: {}…\n  Boot SHA-3: {}…\n  Axioms: {}/9\n  Booted: {}\n  Firmware: {}",
                    &r.session_id[..8],
                    &r.boot_sha3[..16],
                    r.axiom_clearance.passed_count(),
                    r.booted_at,
                    r.firmware_version,
                )
            } else {
                "  (no boot token)".to_string()
            };
            CommandResult::ok(format!("Kernel state: {state}\n{details}"))
        }

        KernelSub::Halt => {
            if !shell.kernel_ready() {
                return CommandResult::err("Kernel not running.");
            }
            shell.halt_kernel(TerminusReason::ExplicitHalt);
            CommandResult::ok("Kernel halted (Article X — graceful shutdown).")
        }
    }
}
