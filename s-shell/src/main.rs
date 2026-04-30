// AUTARCH HammurabiSCOS — S-Shell Entry Point
// BSM-C Marker: shell.main
//
// Boot sequence:
//   1. Parse CLI args
//   2. FM-1: sovereignty::init() → SovereignSession
//   3. FM-2: SovereignKernel::init() → KernelReady
//   4. Wire up shell struct (scheduler, IPC, heartbeat, pipeline)
//   5. Print banner
//   6. Enter REPL loop
//   7. On exit: session wipe (Article II) + kernel halt

use std::path::PathBuf;

use autarch_ide::boot::{dev_boot, print_boot_banner, prod_boot};
use clap::Parser;
use scos_kernel::SovereignKernel;
use tracing_subscriber::EnvFilter;

use s_shell::{
    banner::{print_degraded_banner, print_sshell_banner},
    repl::run_repl,
    shell::{OutputFormat, SovereignShell},
};

// ── CLI Args ──────────────────────────────────────────────────────────────────

#[derive(Parser, Debug)]
#[command(
    name  = "s-shell",
    about = "AUTARCH HammurabiSCOS — Sovereign Interactive Terminal v7.0.0",
    long_about = "BSM-C Three Absolutes: Zero Cloud | Zero Trace | Zero Cost\n\
                  FM-1 (sovereignty::init) + FM-2 (scos-kernel) enforced at boot."
)]
struct Args {
    /// Sovereign session passphrase.
    #[arg(long, default_value = "sovereign")]
    passphrase: String,

    /// Spatial anchor (location-bound identity token).
    #[arg(long, default_value = "SCOS-NODE-0")]
    spatial: String,

    /// Path for the Merkle audit log.
    #[arg(long, default_value = "./audit.log")]
    audit_log: PathBuf,

    /// Output directory for build artifacts.
    #[arg(long, default_value = "./build")]
    output: String,

    /// Output format for command results: text | json.
    #[arg(long, default_value = "text")]
    format: String,

    /// Dev mode: ephemeral Ed25519 key, self-signed CONSTITUTION.
    #[arg(long, default_value = "true")]
    dev: bool,

    /// Skip FM-2 at boot (starts in degraded mode; run 'kernel boot' manually).
    #[arg(long, default_value = "false")]
    no_kernel: bool,
}

// ── Main ──────────────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() {
    // Initialise tracing (respects RUST_LOG env, defaults to info).
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .compact()
        .init();

    let args = Args::parse();
    let format = OutputFormat::from_str(&args.format);

    // ── FM-1: sovereignty::init() ─────────────────────────────────────────────
    let session = if args.dev {
        match dev_boot(&args.passphrase, &args.spatial).await {
            Ok(s)  => s,
            Err(e) => { eprintln!("[FATAL] FM-1 failed (dev mode): {e}"); std::process::exit(1); }
        }
    } else {
        match prod_boot(&args.passphrase, &args.spatial).await {
            Ok(s)  => s,
            Err(e) => { eprintln!("[FATAL] FM-1 failed: {e}"); std::process::exit(1); }
        }
    };

    print_boot_banner(&session);
    tracing::info!("FM-1 ✓ — SovereignSession active");

    // ── FM-2: SovereignKernel::init() ─────────────────────────────────────────
    let audit_log_path = args.audit_log.clone();

    if args.no_kernel {
        // Degraded mode — user will run 'kernel boot' manually from the REPL.
        print_degraded_banner(&session);
        let kernel = SovereignKernel::new(&audit_log_path, "7.0.0");
        let shell  = SovereignShell::new(session, kernel, None, audit_log_path, &args.output, format);
        run_repl(shell);
        return;
    }

    let mut kernel = SovereignKernel::new(&audit_log_path, "7.0.0");
    let kernel_ready = match kernel.init(&args.passphrase) {
        Ok(r)  => r.clone(),
        Err(e) => {
            eprintln!("[FATAL] FM-2 failed (kernel init): {e}");
            eprintln!("  Tip: Run with --no-kernel to start in degraded mode,");
            eprintln!("  then use 'kernel boot' from the REPL.");
            std::process::exit(2);
        }
    };

    tracing::info!("FM-2 ✓ — SovereignKernel ready  session_id={}…", &kernel_ready.session_id[..8]);

    print_sshell_banner(&session, &kernel_ready);

    let shell = SovereignShell::new(
        session,
        kernel,
        Some(kernel_ready),
        audit_log_path,
        &args.output,
        format,
    );

    // ── REPL ──────────────────────────────────────────────────────────────────
    run_repl(shell);
}
