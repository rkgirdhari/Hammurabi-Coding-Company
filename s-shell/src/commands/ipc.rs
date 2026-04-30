// AUTARCH HammurabiSCOS — `ipc` command handler
// BSM-C Marker: shell.cmd.ipc
//
// Implements: ipc send <pid> <msg>  |  ipc poll <pid>
// X.3: All IPC messages must be structurally verified.
// X.8: Messages bear the sender's ML-DSA-65 signed token.

use crate::{
    commands::{CommandResult, IpcSub},
    shell::SovereignShell,
};
use scos_kernel::{ProcessId, SovereignToken, TokenPurpose};
use serde_json::json;

pub fn handle(shell: &mut SovereignShell, sub: IpcSub) -> CommandResult {
    match sub {
        IpcSub::Send { pid, msg } => {
            let ready = match shell.ready_token().cloned() {
                Some(r) => r,
                None    => return CommandResult::err("FM-2 required: ipc send needs kernel."),
            };

            let sender_pid = ProcessId("shell".to_string());
            let dest_pid   = ProcessId(pid.clone());
            let payload    = msg.as_bytes().to_vec();

            // Issue a sovereign IPC token (X.3: purpose-bound + ML-DSA-65 signed).
            let token = match SovereignToken::issue(
                TokenPurpose::Ipc,
                &ready.session_id,
                "shell",
                &payload,
                shell.session_identity(),
            ) {
                Ok(t)  => t,
                Err(e) => return CommandResult::err(format!("Token issue failed: {e}")),
            };

            // Ensure the shell mailbox exists (auto-register on first send).
            shell.ipc_mut().register_mailbox(&sender_pid, &ready);
            shell.ipc_mut().register_mailbox(&dest_pid, &ready);

            match shell.ipc_mut().send(sender_pid, dest_pid.clone(), payload, token) {
                Ok(msg_id) => CommandResult::ok(format!(
                    "✓ IPC message sent to {pid}  (id={}…)", &msg_id[..8]
                )),
                Err(e) => CommandResult::err(format!("IPC send failed: {e}")),
            }
        }

        IpcSub::Poll { pid } => {
            let dest = ProcessId(pid.clone());
            let messages = shell.ipc_mut().poll(&dest);
            if messages.is_empty() {
                CommandResult::ok(format!("No messages for {pid}."))
            } else {
                let mut lines = vec![format!("{} message(s) for {pid}:", messages.len())];
                for (i, m) in messages.iter().enumerate() {
                    let body = String::from_utf8_lossy(&m.payload);
                    lines.push(format!(
                        "  [{i}] id={}…  purpose={:?}  from={}  body={body}",
                        &m.message_id[..8], m.token.purpose, m.sender_id
                    ));
                }
                CommandResult {
                    text:        lines.join("\n"),
                    json:        json!({
                        "ok":   true,
                        "pid":  pid,
                        "count": messages.len(),
                    }),
                    success:     true,
                    should_exit: false,
                }
            }
        }
    }
}
