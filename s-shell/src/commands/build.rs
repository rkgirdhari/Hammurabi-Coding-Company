// AUTARCH HammurabiSCOS — `build` command handler
// BSM-C Marker: shell.cmd.build
//
// Invokes the L0→L4 IdePipeline to translate a sovereign intent into a
// signed, validated workspace artifact.

use crate::{commands::CommandResult, shell::SovereignShell};
use serde_json::json;

pub fn handle(
    shell:    &mut SovereignShell,
    intent:   String,
    name:     Option<String>,
    _output:  Option<String>,
    write:    bool,
    _validate: bool,
    _sign:    bool,
) -> CommandResult {
    if !shell.session_active() {
        return CommandResult::err("FM-1 required: no active session.");
    }
    if !shell.kernel_ready() {
        return CommandResult::err("FM-2 required: kernel not ready. Run 'kernel boot' first.");
    }

    let build_name = name.unwrap_or_else(|| {
        intent
            .split_whitespace()
            .take(3)
            .collect::<Vec<_>>()
            .join("_")
    });

    tracing::info!(intent = %intent, name = %build_name, "IdePipeline invoked from S-Shell");

    match shell.pipeline_mut().run(&intent, &build_name, write) {
        Ok(output) => {
            let score = output.sovereignty_score;
            let l4    = &output.l4_status;
            let msg = format!(
                "✓ Build complete — sovereignty score: {score:.0}%\n\
                   L3: {}\n\
                   L4: validation={}, signing={}\n\
                   Zero-Trace: {}",
                output.l3_workspace_summary,
                l4.validation_note,
                l4.signing_note,
                output.zero_trace,
            );
            CommandResult {
                text:        msg.clone(),
                json:        json!({
                    "ok": true,
                    "intent":             intent,
                    "name":               build_name,
                    "sovereignty_score":  score,
                    "zero_trace":         output.zero_trace,
                    "l3_summary":         output.l3_workspace_summary,
                    "validation_note":    l4.validation_note,
                    "signing_note":       l4.signing_note,
                }),
                success:     true,
                should_exit: false,
            }
        }
        Err(e) => CommandResult::err(format!("Pipeline error: {e}")),
    }
}
