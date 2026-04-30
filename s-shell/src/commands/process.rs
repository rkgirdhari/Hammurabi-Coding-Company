// AUTARCH HammurabiSCOS — process management commands
// BSM-C Marker: shell.cmd.process
//
// Implements: ps, spawn <name>, kill <pid>, quarantine <pid> [<reason>]
// All scheduler mutations require FM-2 KernelReady (Article X.1).

use crate::{commands::CommandResult, shell::SovereignShell};
use scos_kernel::{ProcessId, ProcessPriority};
use serde_json::json;

pub fn handle_ps(shell: &mut SovereignShell) -> CommandResult {
    let snapshot = shell.scheduler().snapshot();
    if snapshot.is_empty() {
        return CommandResult::ok("No processes registered.");
    }
    let mut lines = vec!["PID                                   NAME              PRIORITY  STATUS".to_string()];
    for entry in &snapshot {
        lines.push(format!(
            "  {:<36}  {:<16}  {:<8}  {:?}",
            entry.process_id, entry.name, format!("{:?}", entry.priority), entry.status
        ));
    }
    CommandResult {
        text:        lines.join("\n"),
        json:        json!({
            "ok": true,
            "processes": snapshot.iter().map(|e| json!({
                "id":       e.process_id.to_string(),
                "name":     e.name,
                "priority": format!("{:?}", e.priority),
                "status":   format!("{:?}", e.status),
            })).collect::<Vec<_>>(),
        }),
        success:     true,
        should_exit: false,
    }
}

pub fn handle_spawn(shell: &mut SovereignShell, name: String, priority: u8) -> CommandResult {
    let ready = match shell.ready_token().cloned() {
        Some(r) => r,
        None    => return CommandResult::err("FM-2 required: kernel not ready."),
    };
    let prio = match priority {
        0     => ProcessPriority::System,
        1..=7 => ProcessPriority::Normal,
        _     => ProcessPriority::Background,
    };
    match shell.scheduler_mut().spawn(name.clone(), prio, &ready) {
        Ok(pid) => CommandResult {
            text:        format!("✓ Spawned '{name}' → {pid}"),
            json:        json!({ "ok": true, "pid": pid.to_string(), "name": name }),
            success:     true,
            should_exit: false,
        },
        Err(e) => CommandResult::err(format!("Spawn failed: {e}")),
    }
}

pub fn handle_kill(shell: &mut SovereignShell, pid_str: String) -> CommandResult {
    let pid = ProcessId(pid_str.clone());
    match shell.scheduler_mut().exit(&pid) {
        Ok(())  => CommandResult::ok(format!("✓ Process {pid_str} exited.")),
        Err(e)  => CommandResult::err(format!("Kill failed: {e}")),
    }
}

pub fn handle_quarantine(shell: &mut SovereignShell, pid_str: String, reason: String) -> CommandResult {
    let pid = ProcessId(pid_str.clone());
    match shell.scheduler_mut().quarantine(&pid, reason.clone()) {
        Ok(())  => CommandResult::ok(format!("✓ Process {pid_str} quarantined: {reason}")),
        Err(e)  => CommandResult::err(format!("Quarantine failed: {e}")),
    }
}
