// AUTARCH HammurabiSCOS — `session` command handler
// BSM-C Marker: shell.cmd.session

use crate::{
    banner::print_session_status,
    commands::{CommandResult, SessionSub},
    shell::SovereignShell,
};
use serde_json::json;

pub fn handle(shell: &mut SovereignShell, sub: SessionSub) -> CommandResult {
    match sub {
        SessionSub::Info => {
            print_session_status(shell.session(), shell.kernel());
            CommandResult {
                text:        String::new(),
                json:        json!({
                    "ok": true,
                    "session_active":  shell.session_active(),
                    "kernel_state":    shell.kernel().state_name(),
                    "kernel_ready":    shell.kernel_ready(),
                }),
                success:     true,
                should_exit: false,
            }
        }

        SessionSub::Wipe => {
            shell.wipe_session();
            CommandResult {
                text:        "Session wiped (Article II — Zero Trace). RAM secrets zeroed.".into(),
                json:        json!({ "ok": true, "wiped": true }),
                success:     true,
                should_exit: true,
            }
        }
    }
}
