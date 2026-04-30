// AUTARCH HammurabiSCOS — `help` command handler
// BSM-C Marker: shell.cmd.help

use crate::commands::CommandResult;

const USAGE: &str = r#"
S-Shell v7.0.0 — AUTARCH HammurabiSCOS Sovereign Terminal

COMMANDS
  build <intent> [--name <n>] [--out <dir>] [--no-write] [--no-validate] [--no-sign]
       Run the L0→L4 sovereign build pipeline.
       Requires FM-1 + FM-2 (session + kernel).

  recall <query>
       Query the RAMemory knowledge base for code patterns.
       Requires FM-1.

  kernel boot [<passphrase>]
       Initialize the sovereign kernel (FM-2 — Article X axiom checks).
  kernel status
       Display current kernel state and boot metadata.
  kernel halt
       Gracefully terminate the kernel.

  session info
       Print current FM-1 session and FM-2 kernel status.
  session wipe
       Wipe session RAM secrets (Article II — Zero Trace). Exits shell.

  ps
       List all registered sovereign processes.
  spawn <name> [--priority <0-9>]
       Spawn a new sovereign process (requires FM-2).
  kill <pid>
       Mark a process as exited.
  quarantine <pid> [<reason>]
       Quarantine a process (Article X.9 violation).

  ipc send <pid> <message>
       Send a signed IPC message to a process mailbox (Article X.3, X.8).
  ipc poll <pid>
       Drain and display all pending IPC messages for a process.

  hb pulse <pid>
       Record a heartbeat pulse for a process (Article X.9).
  hb check
       Check for stale processes; auto-quarantine violators (Article X.9).

  history
       Print the in-RAM command history (Zero Trace — never written to disk).

  alias [name=expansion]
       Define or list command aliases.  `alias` alone lists all.
  unalias <name>
       Remove a previously defined alias.

  export [VAR=value]
       Set or list sovereign shell environment variables (RAM-scoped, Article II).
  unset <VAR>
       Remove an exported variable.

  grep <pattern>
       Filter piped output by line-substring match.  Use with `|`.

  PIPE OPERATOR
  <cmd1> | <cmd2> | ...
       Chain commands — each command's text output becomes the next command's input.
       Example: `ps | grep sentinel`

  help [<command>]
       Show this help or details for a specific command.

  exit | quit
       Wipe session (Article II) and halt the shell.
"#;

const HELP_BUILD: &str = r#"
build <intent> [OPTIONS]

  Runs the full L0→L4 sovereign build pipeline:
    L0: Intent parser → L1 enriched schema
    L1: BSM-C crystallization → L2 crystal output
    L2: Forge compile → L3 workspace on disk
    L3: Nine-Gates validation (crucible) → L4 artifact
    L4: ML-DSA-65 genesis signature → sealed workspace

  OPTIONS
    --name <n>        Workspace name (default: first 3 words of intent)
    --out  <dir>      Output directory (default: ./build/<name>)
    --no-write        Dry-run — do not write to disk
    --no-validate     Skip Nine-Gates validation (dangerous)
    --no-sign         Skip genesis signature

  Requires FM-1 (session active) + FM-2 (kernel ready).
"#;

const HELP_KERNEL: &str = r#"
kernel <boot|status|halt>

  boot [<passphrase>]
    Initialize the sovereign kernel.
    Runs 9 Article X axiom checks.  Produces KernelReady proof token (FM-2).
    Default passphrase: "sovereign"

  status
    Print current kernel state (Uninitialized / Booting / Ready / Terminated),
    session ID, boot SHA-3 binding, axiom count, and firmware version.

  halt
    Gracefully terminate the kernel (TerminusReason::GracefulShutdown).
    The kernel can be re-booted with 'kernel boot'.
"#;

pub fn handle(cmd: Option<String>) -> CommandResult {
    let text = match cmd.as_deref() {
        Some("build")  => HELP_BUILD,
        Some("kernel") => HELP_KERNEL,
        _              => USAGE,
    };
    CommandResult::ok(text)
}
