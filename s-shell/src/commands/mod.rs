// AUTARCH HammurabiSCOS — Command Dispatcher
// BSM-C Marker: shell.commands

pub mod build;
pub mod heartbeat;
pub mod help;
pub mod ipc;
pub mod kernel;
pub mod memory;
pub mod process;
pub mod session;

use serde_json::{json, Value};

use crate::shell::SovereignShell;

// ── ShellCommand ──────────────────────────────────────────────────────────────

#[derive(Debug)]
pub enum ShellCommand {
    /// `build <intent> [--name <n>] [--out <dir>] [--no-write] [--no-validate] [--no-sign]`
    Build {
        intent:   String,
        name:     Option<String>,
        output:   Option<String>,
        write:    bool,
        validate: bool,
        sign:     bool,
    },

    /// `recall <query>`
    Recall { query: String },

    /// `kernel boot|status|halt`
    Kernel { sub: KernelSub },

    /// `session info|wipe`
    Session { sub: SessionSub },

    /// `ps`
    Ps,

    /// `spawn <name> [--priority <p>]`
    Spawn { name: String, priority: u8 },

    /// `kill <pid>`
    Kill { pid: String },

    /// `quarantine <pid> [<reason>]`
    Quarantine { pid: String, reason: String },

    /// `ipc send <pid> <msg>` | `ipc poll <pid>`
    Ipc { sub: IpcSub },

    /// `hb pulse <pid>` | `hb check`
    Hb { sub: HbSub },

    /// `help [<command>]`
    Help { cmd: Option<String> },

    /// `history`
    History,

    /// `alias [name=expansion]`
    Alias { name: Option<String>, expansion: Option<String> },

    /// `unalias <name>`
    Unalias { name: String },

    /// `export [VAR=value]`
    Export { var: Option<String>, value: Option<String> },

    /// `unset <VAR>`
    Unset { var: String },

    /// `grep <pattern>` — typically used as a pipe target
    Grep { pattern: String },

    /// `exit` / `quit`
    Exit,

    /// Unrecognised input.
    Unknown(String),
}

#[derive(Debug)]
pub enum KernelSub  { Boot { passphrase: String }, Status, Halt }
#[derive(Debug)]
pub enum SessionSub { Info, Wipe }
#[derive(Debug)]
pub enum IpcSub     { Send { pid: String, msg: String }, Poll { pid: String } }
#[derive(Debug)]
pub enum HbSub      { Pulse { pid: String }, Check }

// ── CommandResult ─────────────────────────────────────────────────────────────

/// The result of executing a shell command.
pub struct CommandResult {
    pub text:        String,
    pub json:        Value,
    pub success:     bool,
    /// When `true`, the REPL loop should exit after printing the result.
    pub should_exit: bool,
}

impl CommandResult {
    pub fn ok(text: impl Into<String>) -> Self {
        let t = text.into();
        Self {
            json:        json!({ "ok": true, "msg": t }),
            text:        t,
            success:     true,
            should_exit: false,
        }
    }

    pub fn err(text: impl Into<String>) -> Self {
        let t = text.into();
        Self {
            json:        json!({ "ok": false, "error": t }),
            text:        format!("[ERROR] {t}"),
            success:     false,
            should_exit: false,
        }
    }

    pub fn exit_clean(text: impl Into<String>) -> Self {
        let t = text.into();
        Self {
            json:        json!({ "ok": true, "msg": t, "exit": true }),
            text:        t,
            success:     true,
            should_exit: true,
        }
    }

    pub fn exit_err(text: impl Into<String>) -> Self {
        let t = text.into();
        Self {
            json:        json!({ "ok": false, "error": t, "exit": true }),
            text:        format!("[ERROR] {t}"),
            success:     false,
            should_exit: true,
        }
    }
}

// ── parse_command ─────────────────────────────────────────────────────────────

/// Parse a trimmed, non-empty input line into a `ShellCommand`.
pub fn parse_command(line: &str) -> ShellCommand {
    let parts: Vec<&str> = line.splitn(20, ' ').collect();
    match parts[0].to_lowercase().as_str() {
        "build" => {
            if parts.len() < 2 {
                return ShellCommand::Unknown("build requires <intent>".into());
            }
            let mut intent   = String::new();
            let mut name     = None;
            let mut output   = None;
            let mut write    = true;
            let mut validate = true;
            let mut sign     = true;
            let mut i = 1usize;
            while i < parts.len() {
                match parts[i] {
                    "--name"   => { i += 1; if i < parts.len() { name   = Some(parts[i].into()); } }
                    "--out"    => { i += 1; if i < parts.len() { output = Some(parts[i].into()); } }
                    "--no-write"    => write    = false,
                    "--no-validate" => validate = false,
                    "--no-sign"     => sign     = false,
                    tok => {
                        if intent.is_empty() { intent = tok.into(); }
                        else { intent.push(' '); intent.push_str(tok); }
                    }
                }
                i += 1;
            }
            ShellCommand::Build { intent, name, output, write, validate, sign }
        }

        "recall" => {
            if parts.len() < 2 {
                return ShellCommand::Unknown("recall requires <query>".into());
            }
            ShellCommand::Recall { query: parts[1..].join(" ") }
        }

        "kernel" => match parts.get(1).copied() {
            Some("boot") => {
                let passphrase = parts.get(2).copied().unwrap_or("sovereign").to_string();
                ShellCommand::Kernel { sub: KernelSub::Boot { passphrase } }
            }
            Some("status") => ShellCommand::Kernel { sub: KernelSub::Status },
            Some("halt")   => ShellCommand::Kernel { sub: KernelSub::Halt },
            _ => ShellCommand::Unknown("kernel <boot|status|halt>".into()),
        },

        "session" => match parts.get(1).copied() {
            Some("info") => ShellCommand::Session { sub: SessionSub::Info },
            Some("wipe") => ShellCommand::Session { sub: SessionSub::Wipe },
            _ => ShellCommand::Unknown("session <info|wipe>".into()),
        },

        "ps" => ShellCommand::Ps,

        "spawn" => {
            if parts.len() < 2 {
                return ShellCommand::Unknown("spawn requires <name>".into());
            }
            let mut name     = parts[1].to_string();
            let mut priority = 5u8;
            let mut i = 2;
            while i < parts.len() {
                if parts[i] == "--priority" {
                    i += 1;
                    if i < parts.len() {
                        priority = parts[i].parse().unwrap_or(5);
                    }
                } else {
                    name.push(' ');
                    name.push_str(parts[i]);
                }
                i += 1;
            }
            ShellCommand::Spawn { name, priority }
        }

        "kill" => {
            if parts.len() < 2 {
                return ShellCommand::Unknown("kill requires <pid>".into());
            }
            ShellCommand::Kill { pid: parts[1].to_string() }
        }

        "quarantine" => {
            if parts.len() < 2 {
                return ShellCommand::Unknown("quarantine requires <pid>".into());
            }
            let reason = if parts.len() > 2 { parts[2..].join(" ") } else { "manual quarantine".into() };
            ShellCommand::Quarantine { pid: parts[1].to_string(), reason }
        }

        "ipc" => match parts.get(1).copied() {
            Some("send") => {
                if parts.len() < 4 {
                    return ShellCommand::Unknown("ipc send <pid> <msg>".into());
                }
                ShellCommand::Ipc { sub: IpcSub::Send {
                    pid: parts[2].into(),
                    msg: parts[3..].join(" "),
                }}
            }
            Some("poll") => {
                if parts.len() < 3 {
                    return ShellCommand::Unknown("ipc poll <pid>".into());
                }
                ShellCommand::Ipc { sub: IpcSub::Poll { pid: parts[2].into() } }
            }
            _ => ShellCommand::Unknown("ipc <send|poll>".into()),
        },

        "hb" => match parts.get(1).copied() {
            Some("pulse") => {
                if parts.len() < 3 {
                    return ShellCommand::Unknown("hb pulse <pid>".into());
                }
                ShellCommand::Hb { sub: HbSub::Pulse { pid: parts[2].into() } }
            }
            Some("check") => ShellCommand::Hb { sub: HbSub::Check },
            _ => ShellCommand::Unknown("hb <pulse|check>".into()),
        },

        "history" => ShellCommand::History,

        "alias" => {
            if parts.len() < 2 {
                ShellCommand::Alias { name: None, expansion: None }
            } else {
                let rest = parts[1..].join(" ");
                if let Some(eq) = rest.find('=') {
                    let name = rest[..eq].trim().to_string();
                    let expansion = rest[eq + 1..].trim()
                        .trim_matches('\'').trim_matches('"').to_string();
                    ShellCommand::Alias { name: Some(name), expansion: Some(expansion) }
                } else {
                    // `alias name` — show single alias
                    ShellCommand::Alias { name: Some(rest.trim().to_string()), expansion: None }
                }
            }
        }

        "unalias" => {
            if parts.len() < 2 {
                ShellCommand::Unknown("unalias requires <name>".into())
            } else {
                ShellCommand::Unalias { name: parts[1].to_string() }
            }
        }

        "export" => {
            if parts.len() < 2 {
                ShellCommand::Export { var: None, value: None }
            } else {
                let rest = parts[1..].join(" ");
                if let Some(eq) = rest.find('=') {
                    let var   = rest[..eq].trim().to_string();
                    let value = rest[eq + 1..].trim().to_string();
                    ShellCommand::Export { var: Some(var), value: Some(value) }
                } else {
                    // `export VAR` — show single var
                    ShellCommand::Export { var: Some(rest.trim().to_string()), value: None }
                }
            }
        }

        "unset" => {
            if parts.len() < 2 {
                ShellCommand::Unknown("unset requires <VAR>".into())
            } else {
                ShellCommand::Unset { var: parts[1].to_string() }
            }
        }

        "grep" => {
            if parts.len() < 2 {
                ShellCommand::Unknown("grep requires <pattern>".into())
            } else {
                ShellCommand::Grep { pattern: parts[1..].join(" ") }
            }
        }

        "help" => ShellCommand::Help { cmd: parts.get(1).map(|s| s.to_string()) },

        "exit" | "quit" => ShellCommand::Exit,

        _ => ShellCommand::Unknown(line.to_string()),
    }
}

// ── dispatch ──────────────────────────────────────────────────────────────────

/// Dispatch a parsed `ShellCommand` to the appropriate handler module.
///
/// `stdin` carries piped text from the preceding command (used by `grep`).
pub fn dispatch(cmd: ShellCommand, shell: &mut SovereignShell, stdin: Option<&str>) -> CommandResult {
    match cmd {
        ShellCommand::Build { intent, name, output, write, validate, sign } =>
            build::handle(shell, intent, name, output, write, validate, sign),

        ShellCommand::Recall { query } =>
            memory::handle(shell, query),

        ShellCommand::Kernel { sub } =>
            kernel::handle(shell, sub),

        ShellCommand::Session { sub } =>
            session::handle(shell, sub),

        ShellCommand::Ps =>
            process::handle_ps(shell),

        ShellCommand::Spawn { name, priority } =>
            process::handle_spawn(shell, name, priority),

        ShellCommand::Kill { pid } =>
            process::handle_kill(shell, pid),

        ShellCommand::Quarantine { pid, reason } =>
            process::handle_quarantine(shell, pid, reason),

        ShellCommand::Ipc { sub } =>
            ipc::handle(shell, sub),

        ShellCommand::Hb { sub } =>
            heartbeat::handle(shell, sub),

        ShellCommand::Help { cmd } =>
            help::handle(cmd),

        ShellCommand::History => builtin_history(shell),

        ShellCommand::Alias { name, expansion } =>
            builtin_alias(shell, name, expansion),

        ShellCommand::Unalias { name } =>
            builtin_unalias(shell, &name),

        ShellCommand::Export { var, value } =>
            builtin_export(shell, var, value),

        ShellCommand::Unset { var } =>
            builtin_unset(shell, &var),

        ShellCommand::Grep { pattern } =>
            builtin_grep(&pattern, stdin),

        ShellCommand::Exit => {
            shell.wipe_session();
            CommandResult::exit_clean(
                "Session wiped (Article II). Sovereign halt initiated.",
            )
        }

        ShellCommand::Unknown(raw) => {
            if raw.is_empty() {
                CommandResult::ok("")
            } else {
                CommandResult::err(format!("Unknown command: '{raw}'. Type 'help' for usage."))
            }
        }
    }
}

// ── Built-in handlers ─────────────────────────────────────────────────────────

/// `history` — print the in-RAM command history (Article II: never touches disk).
fn builtin_history(shell: &SovereignShell) -> CommandResult {
    if shell.history.is_empty() {
        return CommandResult::ok("(no history)");
    }
    let text = shell.history.iter().enumerate()
        .map(|(i, cmd)| format!("  {:>4}  {}", i + 1, cmd))
        .collect::<Vec<_>>()
        .join("\n");
    CommandResult::ok(text)
}

/// `alias [name=expansion]` — set or list aliases.
fn builtin_alias(
    shell: &mut SovereignShell,
    name:      Option<String>,
    expansion: Option<String>,
) -> CommandResult {
    match (name, expansion) {
        // alias name=expansion  — define
        (Some(n), Some(e)) => {
            shell.aliases.insert(n.clone(), e.clone());
            CommandResult::ok(format!("alias {n}='{e}'"))
        }
        // alias name  — show single alias
        (Some(n), None) => {
            if let Some(e) = shell.aliases.get(&n) {
                CommandResult::ok(format!("alias {n}='{e}'"))
            } else {
                CommandResult::err(format!("alias: {n}: not found"))
            }
        }
        // alias  — list all
        (None, _) => {
            if shell.aliases.is_empty() {
                CommandResult::ok("(no aliases defined)")
            } else {
                let mut pairs: Vec<(&String, &String)> = shell.aliases.iter().collect();
                pairs.sort_by_key(|(k, _)| k.as_str());
                let text = pairs.iter()
                    .map(|(k, v)| format!("alias {k}='{v}'"))
                    .collect::<Vec<_>>()
                    .join("\n");
                CommandResult::ok(text)
            }
        }
    }
}

/// `unalias <name>` — remove an alias.
fn builtin_unalias(shell: &mut SovereignShell, name: &str) -> CommandResult {
    if shell.aliases.remove(name).is_some() {
        CommandResult::ok(format!("unalias {name}"))
    } else {
        CommandResult::err(format!("unalias: {name}: not found"))
    }
}

/// `export [VAR=value]` — set or list sovereign shell environment variables.
///
/// Variables are RAM-scoped only (Article II). No OS environment is modified.
fn builtin_export(
    shell: &mut SovereignShell,
    var:   Option<String>,
    value: Option<String>,
) -> CommandResult {
    match (var, value) {
        // export VAR=value  — define
        (Some(k), Some(v)) => {
            shell.env_vars.insert(k.clone(), v.clone());
            CommandResult::ok(format!("export {k}={v}"))
        }
        // export VAR  — show single var
        (Some(k), None) => {
            if let Some(v) = shell.env_vars.get(&k) {
                CommandResult::ok(format!("export {k}={v}"))
            } else {
                CommandResult::err(format!("export: {k}: not set"))
            }
        }
        // export  — list all
        (None, _) => {
            if shell.env_vars.is_empty() {
                CommandResult::ok("(no exported variables)")
            } else {
                let mut pairs: Vec<(&String, &String)> = shell.env_vars.iter().collect();
                pairs.sort_by_key(|(k, _)| k.as_str());
                let text = pairs.iter()
                    .map(|(k, v)| format!("export {k}={v}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                CommandResult::ok(text)
            }
        }
    }
}

/// `unset <VAR>` — remove a sovereign shell environment variable.
fn builtin_unset(shell: &mut SovereignShell, var: &str) -> CommandResult {
    if shell.env_vars.remove(var).is_some() {
        CommandResult::ok(format!("unset {var}"))
    } else {
        CommandResult::err(format!("unset: {var}: not set"))
    }
}

/// `grep <pattern>` — filter piped text by line-substring match.
///
/// Only meaningful when used in a pipe (`<cmd> | grep <pattern>`).
/// Standalone invocation without piped input returns an error.
fn builtin_grep(pattern: &str, stdin: Option<&str>) -> CommandResult {
    let input = match stdin {
        Some(s) => s,
        None => return CommandResult::err(
            "grep: no piped input — usage: <command> | grep <pattern>",
        ),
    };
    let matched: Vec<&str> = input.lines()
        .filter(|line| line.contains(pattern))
        .collect();
    if matched.is_empty() {
        CommandResult::ok("(no matches)")
    } else {
        CommandResult::ok(matched.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── parse_command ──────────────────────────────────────────────────────────

    #[test]
    fn parse_exit_and_quit_variants() {
        assert!(matches!(parse_command("exit"), ShellCommand::Exit));
        assert!(matches!(parse_command("quit"), ShellCommand::Exit));
        assert!(matches!(parse_command("EXIT"), ShellCommand::Exit));
    }

    #[test]
    fn parse_build_without_intent_is_unknown() {
        assert!(matches!(parse_command("build"), ShellCommand::Unknown(_)));
    }

    #[test]
    fn parse_build_captures_intent_and_defaults() {
        let cmd = parse_command("build deploy the sovereign node");
        match cmd {
            ShellCommand::Build { intent, write, validate, sign, name, output } => {
                assert_eq!(intent, "deploy the sovereign node");
                assert!(write,    "write defaults to true");
                assert!(validate, "validate defaults to true");
                assert!(sign,     "sign defaults to true");
                assert!(name.is_none());
                assert!(output.is_none());
            }
            other => panic!("expected Build, got {other:?}"),
        }
    }

    #[test]
    fn parse_build_no_write_flag() {
        let cmd = parse_command("build my_intent --no-write");
        assert!(matches!(cmd, ShellCommand::Build { write: false, .. }));
    }

    #[test]
    fn parse_build_no_validate_flag() {
        let cmd = parse_command("build my_intent --no-validate");
        assert!(matches!(cmd, ShellCommand::Build { validate: false, .. }));
    }

    #[test]
    fn parse_build_no_sign_flag() {
        let cmd = parse_command("build my_intent --no-sign");
        assert!(matches!(cmd, ShellCommand::Build { sign: false, .. }));
    }

    #[test]
    fn parse_build_with_name_and_out() {
        let cmd = parse_command("build my_intent --name widget --out /tmp/build");
        match cmd {
            ShellCommand::Build { name, output, .. } => {
                assert_eq!(name,   Some("widget".to_string()));
                assert_eq!(output, Some("/tmp/build".to_string()));
            }
            other => panic!("expected Build, got {other:?}"),
        }
    }

    #[test]
    fn parse_kernel_subcommands() {
        assert!(matches!(parse_command("kernel status"), ShellCommand::Kernel { sub: KernelSub::Status }));
        assert!(matches!(parse_command("kernel halt"),   ShellCommand::Kernel { sub: KernelSub::Halt }));
        assert!(matches!(parse_command("kernel boot"),   ShellCommand::Kernel { sub: KernelSub::Boot { .. } }));
    }

    #[test]
    fn parse_kernel_boot_uses_explicit_passphrase() {
        let cmd = parse_command("kernel boot my_pass");
        match cmd {
            ShellCommand::Kernel { sub: KernelSub::Boot { passphrase } } => {
                assert_eq!(passphrase, "my_pass");
            }
            other => panic!("expected Kernel::Boot, got {other:?}"),
        }
    }

    #[test]
    fn parse_kernel_boot_defaults_passphrase_to_sovereign() {
        let cmd = parse_command("kernel boot");
        match cmd {
            ShellCommand::Kernel { sub: KernelSub::Boot { passphrase } } => {
                assert_eq!(passphrase, "sovereign");
            }
            other => panic!("expected Kernel::Boot, got {other:?}"),
        }
    }

    #[test]
    fn parse_session_subcommands() {
        assert!(matches!(parse_command("session info"), ShellCommand::Session { sub: SessionSub::Info }));
        assert!(matches!(parse_command("session wipe"), ShellCommand::Session { sub: SessionSub::Wipe }));
    }

    #[test]
    fn parse_ps_and_spawn() {
        assert!(matches!(parse_command("ps"), ShellCommand::Ps));
        let cmd = parse_command("spawn my_agent --priority 8");
        match cmd {
            ShellCommand::Spawn { name, priority } => {
                assert_eq!(name, "my_agent");
                assert_eq!(priority, 8);
            }
            other => panic!("expected Spawn, got {other:?}"),
        }
    }

    #[test]
    fn parse_ipc_send_and_poll() {
        let cmd = parse_command("ipc send pid-001 hello world");
        assert!(matches!(cmd, ShellCommand::Ipc { sub: IpcSub::Send { .. } }));

        let cmd = parse_command("ipc poll pid-001");
        assert!(matches!(cmd, ShellCommand::Ipc { sub: IpcSub::Poll { .. } }));
    }

    #[test]
    fn parse_history_help_alias() {
        assert!(matches!(parse_command("history"), ShellCommand::History));
        assert!(matches!(parse_command("help"),    ShellCommand::Help { cmd: None }));
        assert!(matches!(parse_command("alias"),   ShellCommand::Alias { name: None, expansion: None }));
    }

    #[test]
    fn parse_alias_with_assignment() {
        let cmd = parse_command("alias b=build");
        match cmd {
            ShellCommand::Alias { name: Some(n), expansion: Some(e) } => {
                assert_eq!(n, "b");
                assert_eq!(e, "build");
            }
            other => panic!("expected Alias with assignment, got {other:?}"),
        }
    }

    #[test]
    fn parse_export_with_assignment() {
        let cmd = parse_command("export NODE_ENV=production");
        match cmd {
            ShellCommand::Export { var: Some(v), value: Some(val) } => {
                assert_eq!(v,   "NODE_ENV");
                assert_eq!(val, "production");
            }
            other => panic!("expected Export with assignment, got {other:?}"),
        }
    }

    #[test]
    fn parse_unknown_returns_unknown_variant() {
        assert!(matches!(parse_command("xyzzy"), ShellCommand::Unknown(_)));
    }

    // ── CommandResult constructors ─────────────────────────────────────────────

    #[test]
    fn command_result_ok_is_success_no_exit() {
        let r = CommandResult::ok("done");
        assert!(r.success);
        assert!(!r.should_exit);
        assert_eq!(r.text, "done");
    }

    #[test]
    fn command_result_err_prefixes_error_label() {
        let r = CommandResult::err("something failed");
        assert!(!r.success);
        assert!(!r.should_exit);
        assert!(r.text.contains("[ERROR]"));
    }

    #[test]
    fn command_result_exit_clean_sets_exit_flag() {
        let r = CommandResult::exit_clean("bye");
        assert!(r.success);
        assert!(r.should_exit);
    }

    #[test]
    fn command_result_exit_err_sets_exit_flag_and_failure() {
        let r = CommandResult::exit_err("fatal");
        assert!(!r.success);
        assert!(r.should_exit);
    }
}
