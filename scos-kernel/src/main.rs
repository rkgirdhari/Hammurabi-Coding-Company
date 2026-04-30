// AUTARCH HammurabiSCOS — scos-kernel CLI
// BSM-C Marker: scos.kernel.cli
//
// Commands:
//   boot   — FM-2: run scos.kernel.init() and report the KernelReady token
//   status — show the current kernel state
//   halt   — cleanly terminate the kernel (TerminusReason::ExplicitHalt)

use clap::{Parser, Subcommand};
use scos_kernel::{SovereignKernel, TerminusReason};
use std::path::PathBuf;

// ── CLI definition ────────────────────────────────────────────────────────────

#[derive(Parser, Debug)]
#[command(
    name    = "scos-kernel",
    version = "7.0.0",
    about   = "AUTARCH HammurabiSCOS — Sovereign Process Kernel",
    long_about = "\
HammurabiSCOS Sovereign Kernel (AUTARCH v7.0.0)
BSM-C Three Absolutes: Zero Cloud | Zero Trace | Zero Cost

FM-2: scos.kernel.init() must succeed before any process is scheduled.
      This CLI is the sovereign boot interface.

CONSTITUTION Article X enforced from first line of code."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,

    /// Path to the Merkle audit log.
    #[arg(
        long,
        default_value = "scos-audit.json",
        env = "SCOS_AUDIT_LOG"
    )]
    audit_log: PathBuf,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// FM-2: Boot the sovereign kernel — runs all 9 Article X axiom checks.
    Boot {
        /// Passphrase for the sovereign session (Article II: never stored plaintext).
        #[arg(long, env = "SCOS_PASSPHRASE")]
        passphrase: String,
    },

    /// Print the current kernel state (Uninitialized / Ready / Terminated).
    Status,

    /// Cleanly halt a running kernel (TerminusReason::ExplicitHalt).
    Halt {
        /// Passphrase required to authenticate the halt request.
        #[arg(long, env = "SCOS_PASSPHRASE")]
        passphrase: String,
    },
}

// ── Entry point ───────────────────────────────────────────────────────────────

fn main() {
    // Initialize tracing (Zero Trace — output to stderr only, no cloud)
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("scos_kernel=info".parse()
                    .expect("infallible: known-good tracing directive literal")),
        )
        .with_target(false)
        .init();

    let cli = Cli::parse();

    match cli.command {
        Command::Boot { passphrase } => {
            run_boot(&cli.audit_log, &passphrase);
        }
        Command::Status => {
            run_status(&cli.audit_log);
        }
        Command::Halt { passphrase } => {
            run_halt(&cli.audit_log, &passphrase);
        }
    }
}

// ── Command implementations ───────────────────────────────────────────────────

fn run_boot(audit_log: &PathBuf, passphrase: &str) {
    println!("AUTARCH HammurabiSCOS — Sovereign Boot Sequence");
    println!("FM-2: Running scos.kernel.init() ...");
    println!();

    let mut kernel = SovereignKernel::new(audit_log, "7.0.0");

    match kernel.init(passphrase) {
        Ok(ready) => {
            println!("✓ KernelReady issued");
            println!("  Session ID:       {}", &ready.session_id[..8]);
            println!("  Boot SHA-3:       {}", &ready.boot_sha3[..16]);
            println!("  Axioms passed:    {}/9", ready.axiom_clearance.passed_count());
            println!("  Firmware:         {}", ready.firmware_version);
            println!("  Booted at:        {}", ready.booted_at);
            println!();
            println!("FM-2 SATISFIED — sovereign kernel is live.");
        }
        Err(e) => {
            eprintln!("✗ FM-2 VIOLATION: scos.kernel.init() FAILED");
            eprintln!("  Error: {e}");
            eprintln!();
            eprintln!("SOVEREIGN KERNEL CANNOT BOOT — PROCESS SCHEDULING PROHIBITED.");
            std::process::exit(1);
        }
    }
}

fn run_status(audit_log: &PathBuf) {
    // Status check: kernel is uninitialized (no persistent state between CLI calls
    // — use scos-kernel as a library for persistent state in production).
    let kernel = SovereignKernel::new(audit_log, "7.0.0");
    println!("Kernel state: {}", kernel.state_name());
    println!("Audit log:    {}", audit_log.display());
    println!();
    println!("Note: The CLI creates a new kernel instance per invocation.");
    println!("      Use scos-kernel as a library for persistent in-process state.");
}

fn run_halt(audit_log: &PathBuf, passphrase: &str) {
    println!("AUTARCH HammurabiSCOS — Sovereign Halt");

    let mut kernel = SovereignKernel::new(audit_log, "7.0.0");

    match kernel.init(passphrase) {
        Ok(_) => {
            kernel.terminate(TerminusReason::ExplicitHalt);
            println!("✓ Kernel halted (ExplicitHalt).");
            println!("  State: {}", kernel.state_name());
        }
        Err(e) => {
            eprintln!("✗ Halt failed — kernel init error: {e}");
            std::process::exit(1);
        }
    }
}
