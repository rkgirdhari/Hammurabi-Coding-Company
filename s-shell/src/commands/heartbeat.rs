// AUTARCH HammurabiSCOS — `hb` (heartbeat) command handler
// BSM-C Marker: shell.cmd.heartbeat
//
// Implements: hb pulse <pid>  |  hb check
// Article X.9: Any process that misses MISSED_PULSE_THRESHOLD consecutive
// heartbeat intervals is automatically quarantined.

use crate::{
    commands::{CommandResult, HbSub},
    shell::SovereignShell,
};
use scos_kernel::ProcessId;
use serde_json::json;

pub fn handle(shell: &mut SovereignShell, sub: HbSub) -> CommandResult {
    match sub {
        HbSub::Pulse { pid } => {
            let id = ProcessId(pid.clone());
            shell.heartbeat_mut().pulse(&id);
            CommandResult::ok(format!("✓ Heartbeat pulse recorded for {pid}"))
        }

        HbSub::Check => {
            let stale = shell.heartbeat_mut().check_all();
            if stale.is_empty() {
                CommandResult::ok("All registered processes are alive.")
            } else {
                let mut lines = vec![format!("{} stale process(es) detected (X.9):", stale.len())];
                for (pid, reason) in &stale {
                    lines.push(format!("  ✗ {pid}  — {reason}"));
                    // Auto-quarantine stale processes (X.9).
                    let _ = shell.scheduler_mut().quarantine(&pid, reason.clone());
                }
                CommandResult {
                    text:        lines.join("\n"),
                    json:        json!({
                        "ok": false,
                        "stale_count": stale.len(),
                        "stale": stale.iter().map(|(p, r)| json!({
                            "pid":    p.to_string(),
                            "reason": r,
                        })).collect::<Vec<_>>(),
                    }),
                    success:     false,
                    should_exit: false,
                }
            }
        }
    }
}
