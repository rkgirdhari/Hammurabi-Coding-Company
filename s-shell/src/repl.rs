// AUTARCH HammurabiSCOS — REPL Loop
// BSM-C Marker: shell.repl
//
// The sovereign REPL:
//   - Uses rustyline for readline + in-process history (Zero Trace — no disk history file)
//   - Expands aliases before parsing (first token of each pipe segment)
//   - Pipe `|` operator: executes segments in sequence, feeding text output to the next
//   - Prompt changes based on FM-1 + FM-2 state
//   - Ctrl-C skips the current line; Ctrl-D / EOF wipes session and halts
//   - All dispatch errors are printed; the loop never panics

use std::collections::HashMap;
use crate::{
    banner::shell_prompt,
    commands::{dispatch, parse_command, CommandResult},
    shell::SovereignShell,
};
use rustyline::{error::ReadlineError, DefaultEditor};

/// Start and run the REPL loop.
///
/// Returns only when the user types `exit`/`quit`, sends EOF (Ctrl-D),
/// or the session is wiped externally.
///
/// The shell is consumed on return — its Drop impl wipes the session.
pub fn run_repl(mut shell: SovereignShell) {
    let mut rl = match DefaultEditor::new() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("[REPL] rustyline init failed: {e}");
            return;
        }
    };

    loop {
        let prompt = shell_prompt(shell.session_active(), shell.kernel_ready());

        match rl.readline(prompt) {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }

                // Expand aliases (first token of the full input line).
                let expanded = expand_aliases(trimmed, &shell.aliases);
                let expanded = expanded.as_str();

                // Add to rustyline in-memory history AND sovereign history list
                // (never written to disk — Zero Trace, Article II).
                let _ = rl.add_history_entry(expanded);
                shell.history.push(expanded.to_string());

                // Execute — handle pipe operator.
                let result = if expanded.contains('|') {
                    let segments: Vec<&str> = expanded.split('|').collect();
                    run_piped(&segments, &mut shell)
                } else {
                    let cmd = parse_command(expanded);
                    dispatch(cmd, &mut shell, None)
                };

                if shell.output_format == crate::shell::OutputFormat::Json {
                    println!("{}", result.json);
                } else if !result.text.is_empty() {
                    println!("{}", result.text);
                }

                if result.should_exit {
                    break;
                }
            }

            Err(ReadlineError::Interrupted) => {
                // Ctrl-C — cancel current line, continue loop.
                println!("^C");
                continue;
            }

            Err(ReadlineError::Eof) => {
                // Ctrl-D / pipe closed — sovereign wipe + halt.
                println!("\n[S-Shell] EOF received — wiping session and halting.");
                shell.wipe_session();
                break;
            }

            Err(e) => {
                eprintln!("[REPL] readline error: {e}");
                break;
            }
        }
    }

    tracing::info!("S-Shell REPL terminated — session lifecycle complete.");
}

// ── Alias expansion ───────────────────────────────────────────────────────────

/// Expand the first token of `line` if it matches a known alias.
///
/// Only the outermost command's first token is expanded — aliases inside pipe
/// segments are expanded separately in `run_piped`.
fn expand_aliases(line: &str, aliases: &HashMap<String, String>) -> String {
    let mut split = line.splitn(2, ' ');
    let first = split.next().unwrap_or("");
    let rest  = split.next().unwrap_or("");
    if let Some(expansion) = aliases.get(first) {
        if rest.is_empty() {
            expansion.clone()
        } else {
            format!("{expansion} {rest}")
        }
    } else {
        line.to_string()
    }
}

// ── Pipe operator ─────────────────────────────────────────────────────────────

/// Execute a sequence of pipe-separated command segments.
///
/// Each segment's text output becomes the `stdin` of the next segment.
/// Aliases are expanded on the first token of each segment individually.
/// Execution stops early if any segment returns an error.
fn run_piped(segments: &[&str], shell: &mut SovereignShell) -> CommandResult {
    let mut accumulated = String::new();
    let mut last_result = CommandResult::ok("");

    for (i, seg) in segments.iter().enumerate() {
        let seg = seg.trim();
        if seg.is_empty() {
            continue;
        }

        // Expand aliases per pipe segment.
        let expanded = expand_aliases(seg, &shell.aliases);

        let stdin: Option<&str> = if i == 0 { None } else { Some(&accumulated) };
        let cmd = parse_command(&expanded);
        last_result = dispatch(cmd, shell, stdin);
        accumulated = last_result.text.clone();

        if !last_result.success {
            break;
        }
    }

    last_result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aliases(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    // ── expand_aliases ─────────────────────────────────────────────────────────

    #[test]
    fn no_alias_returns_line_unchanged() {
        let table = aliases(&[]);
        assert_eq!(expand_aliases("build foo", &table), "build foo");
    }

    #[test]
    fn matching_alias_replaces_first_token() {
        let table = aliases(&[("b", "build")]);
        assert_eq!(expand_aliases("b my intent", &table), "build my intent");
    }

    #[test]
    fn alias_with_no_trailing_args_expands_cleanly() {
        let table = aliases(&[("ks", "kernel status")]);
        assert_eq!(expand_aliases("ks", &table), "kernel status");
    }

    #[test]
    fn alias_does_not_expand_inner_tokens() {
        let table = aliases(&[("b", "build")]);
        // "build b" — the second token "b" must NOT be expanded
        assert_eq!(expand_aliases("build b", &table), "build b");
    }

    #[test]
    fn unknown_alias_leaves_line_intact() {
        let table = aliases(&[("x", "exit")]);
        assert_eq!(expand_aliases("help", &table), "help");
    }

    #[test]
    fn alias_with_multiple_trailing_args_expands_first_token_only() {
        let table = aliases(&[("kb", "kernel boot")]);
        assert_eq!(expand_aliases("kb my_passphrase extra", &table), "kernel boot my_passphrase extra");
    }
}
