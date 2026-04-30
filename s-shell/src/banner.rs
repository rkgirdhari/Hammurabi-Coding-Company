// AUTARCH HammurabiSCOS — S-Shell Boot Banner
// BSM-C Marker: shell.banner
//
// Renders the sovereign boot banner and session status for the REPL prompt.
// Article II: No session secrets are printed — only truncated IDs and scores.

use autarch_core::SovereignSession;
use scos_kernel::{KernelReady, SovereignKernel};

// ── Boot Banner ───────────────────────────────────────────────────────────────

/// Print the S-Shell boot banner after FM-1 + FM-2 succeed.
pub fn print_sshell_banner(session: &SovereignSession, ready: &KernelReady) {
    println!();
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║  AUTARCH HammurabiSCOS — Sovereign Shell v7.0.0                 ║");
    println!("║  BSM-C Three Absolutes: Zero Cloud | Zero Trace | Zero Cost     ║");
    println!("╠══════════════════════════════════════════════════════════════════╣");
    println!("║  FM-1  sovereignty::init()      ✓  SOVEREIGN SESSION ACTIVE     ║");
    println!("║  FM-2  scos.kernel.init()       ✓  KERNEL READY                 ║");
    println!("╠══════════════════════════════════════════════════════════════════╣");
    println!(
        "║  Session:  {}…  Axioms: {}/9  Firmware: {}{}║",
        &ready.session_id[..8],
        ready.axiom_clearance.passed_count(),
        ready.firmware_version,
        " ".repeat(13usize.saturating_sub(ready.firmware_version.len())),
    );
    println!(
        "║  Network:  {:<56}║",
        format!("{}", session.network_guard.tier()),
    );
    println!("╠══════════════════════════════════════════════════════════════════╣");
    println!("║  Type 'help' for commands.  Type 'exit' to wipe and halt.       ║");
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();
}

/// Print the banner for degraded mode (FM-1 passed, FM-2 not yet run).
pub fn print_degraded_banner(session: &SovereignSession) {
    println!();
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║  AUTARCH HammurabiSCOS — Sovereign Shell v7.0.0  [DEGRADED]     ║");
    println!("╠══════════════════════════════════════════════════════════════════╣");
    println!("║  FM-1  sovereignty::init()      ✓  SESSION ACTIVE               ║");
    println!("║  FM-2  scos.kernel.init()       ✗  NOT STARTED                  ║");
    println!("╠══════════════════════════════════════════════════════════════════╣");
    println!(
        "║  Network:  {:<56}║",
        format!("{}", session.network_guard.tier()),
    );
    println!("╠══════════════════════════════════════════════════════════════════╣");
    println!("║  Run 'kernel boot' to start the sovereign kernel (FM-2).        ║");
    println!("║  Type 'help' for commands.  Type 'exit' to wipe session.        ║");
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();
}

// ── Session Status ────────────────────────────────────────────────────────────

/// Print a compact session status line (used by `session info`).
pub fn print_session_status(session: &SovereignSession, kernel: &SovereignKernel) {
    println!("── Session Status ────────────────────────────────────────────────");
    println!("  Active:         {}", session.is_active());
    println!("  Network tier:   {}", session.network_guard.tier());
    println!("  Root hash:      {}…", &session.root_hash.hash[..16]);
    println!("  Boot events:    {}", session.boot_events.len());
    println!();
    println!("── Kernel Status ─────────────────────────────────────────────────");
    println!("  State:          {}", kernel.state_name());
    if let Some(ready) = kernel.ready() {
        println!("  Session ID:     {}…", &ready.session_id[..8]);
        println!("  Boot SHA-3:     {}…", &ready.boot_sha3[..16]);
        println!("  Axioms passed:  {}/9", ready.axiom_clearance.passed_count());
        println!("  Booted at:      {}", ready.booted_at);
        println!("  Firmware:       {}", ready.firmware_version);
    }
    println!("─────────────────────────────────────────────────────────────────");
}

// ── Prompt ────────────────────────────────────────────────────────────────────

/// Return the REPL prompt string reflecting current sovereign state.
pub fn shell_prompt(session_active: bool, kernel_ready: bool) -> &'static str {
    match (session_active, kernel_ready) {
        (true,  true)  => "\n[S] ▶ ",
        (true,  false) => "\n[S!] ▶ ",
        _              => "\n[??] ▶ ",
    }
}
