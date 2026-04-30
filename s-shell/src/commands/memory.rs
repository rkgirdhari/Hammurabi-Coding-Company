// AUTARCH HammurabiSCOS — `recall` command handler
// BSM-C Marker: shell.cmd.memory
//
// Queries the RAMemory knowledge base for code patterns.

use crate::{commands::CommandResult, shell::SovereignShell};
use ramgenie::RAMemory;
use serde_json::json;

pub fn handle(shell: &mut SovereignShell, query: String) -> CommandResult {
    if !shell.session_active() {
        return CommandResult::err("FM-1 required: no active session.");
    }

    let mem = RAMemory::new();
    let patterns = mem.recall(&query);

    if patterns.is_empty() {
        CommandResult::ok(format!("No patterns found for: \"{query}\""))
    } else {
        let mut lines = vec![format!("Recall results for \"{query}\":")];
        for (i, p) in patterns.iter().enumerate() {
            lines.push(format!(
                "  [{i}] {} — {}",
                p.namespace, p.description
            ));
        }
        CommandResult {
            text:        lines.join("\n"),
            json:        json!({
                "ok": true,
                "query": query,
                "count": patterns.len(),
                "patterns": patterns.iter().map(|p| json!({
                    "namespace":   p.namespace,
                    "description": p.description,
                    "tags":        p.tags,
                })).collect::<Vec<_>>(),
            }),
            success:     true,
            should_exit: false,
        }
    }
}
