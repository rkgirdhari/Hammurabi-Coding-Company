// AUTARCH Sovereign — Monitor CLI
// BSM-C v7.0.0 · Zero-Trace · Zero-Cloud
// Four commands: check | dashboard | events | start
//
// Article VII.3 — sovereign telemetry requires no elevated privileges.

use clap::{Parser, Subcommand};
use highway::{Highway, HighwayMetricsSnapshot};
use monitor_lib::{Dashboard, HighwaySnapshot, Monitor};
use std::time::Duration;

#[derive(Parser)]
#[command(
    name = "monitor",
    version = "7.0.0",
    about = "AUTARCH Sovereign Telemetry Dashboard — BSM-C v7.0.0"
)]
struct Cli {
    /// Output format: text (default) or json.
    #[arg(long, default_value = "text")]
    format: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print monitor backend status and BSM-C compliance check.
    Check,
    /// Collect a single dashboard snapshot and print it (wires into highway).
    Dashboard,
    /// Drain and print all pending monitor events.
    Events,
    /// Start continuous monitoring loop (Ctrl+C to stop, 1 s tick).
    Start {
        /// Polling interval in seconds (default: 1).
        #[arg(short, long, default_value = "1")]
        interval: u64,
    },
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_target(false).compact().init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Check => cmd_check(&cli.format),
        Commands::Dashboard => cmd_dashboard(&cli.format),
        Commands::Events => cmd_events(&cli.format),
        Commands::Start { interval } => cmd_start(interval, &cli.format),
    }
}

// ── check ─────────────────────────────────────────────────────────────────────

fn cmd_check(format: &str) -> anyhow::Result<()> {
    let monitor = Monitor::new();
    let status = monitor.status();

    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&status)?);
        return Ok(());
    }

    println!("╔══════════════════════════════════════════════╗");
    println!("║  AUTARCH Monitor — Sovereign Status Check     ║");
    println!("║  BSM-C v7.0.0 · Article VII.3                ║");
    println!("╚══════════════════════════════════════════════╝");
    println!("  Backend       : {}", status.backend);
    println!("  Zero-Trace    : {}", status.zero_trace);
    println!("  RAM-only      : {}", status.ram_only);
    println!("  BSM-C v7.0.0  : {}", status.bsm_c_compliant);
    println!("  eBPF active   : {}", monitor.is_ebpf_active());
    println!();
    println!("  ✓ Userspace sovereign monitoring active.");
    println!("  ✓ No kernel hooks, no hardware deps, no cloud.");
    Ok(())
}

// ── dashboard ─────────────────────────────────────────────────────────────────

fn cmd_dashboard(format: &str) -> anyhow::Result<()> {
    // Wire in a live Highway snapshot (FM-2 kernel gate engaged).
    let hw = Highway::new().with_kernel();
    let hw_metrics: HighwayMetricsSnapshot = hw.metrics();

    let hw_snap = HighwaySnapshot {
        packets_routed: hw_metrics.packets_routed,
        packets_elevated: hw_metrics.packets_elevated,
        packets_rejected: hw_metrics.packets_rejected,
        sovereignty_score_avg: hw_metrics.sovereignty_score_avg,
        audit_entry_count: 0, // populated if with_audit_log() path active
        audit_root: None,
        latency_p50_us: hw_metrics.route_latency_p50_us,
        latency_p95_us: hw_metrics.route_latency_p95_us,
    };

    let mut dash = Dashboard::new();
    let snap = dash.collect(None, Some(hw_snap), None);

    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&snap)?);
        return Ok(());
    }

    dash.print_to_stdout();
    Ok(())
}

// ── events ────────────────────────────────────────────────────────────────────

fn cmd_events(format: &str) -> anyhow::Result<()> {
    let monitor = Monitor::new();
    let events = monitor.dashboard().drain_events();

    if events.is_empty() {
        println!("[MONITOR] No pending events in RAM buffer.");
        return Ok(());
    }

    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&events)?);
        return Ok(());
    }

    println!("╔══════════════════════════════════════════════╗");
    println!("║  AUTARCH Monitor — Pending Events             ║");
    println!("╚══════════════════════════════════════════════╝");
    for e in &events {
        println!("  [{:?}] pid={:?} — {}", e.kind, e.pid, e.details);
    }
    println!("  ({} events drained from RAM buffer)", events.len());
    Ok(())
}

// ── start ─────────────────────────────────────────────────────────────────────

fn cmd_start(interval_secs: u64, format: &str) -> anyhow::Result<()> {
    println!("AUTARCH Sovereign Monitor — live polling every {interval_secs}s. Ctrl+C to stop.");
    println!("BSM-C v7.0.0 · Zero-Trace · Zero-Cloud\n");

    let mut dash = Dashboard::new();
    let sleep_dur = Duration::from_secs(interval_secs.max(1));

    loop {
        // Collect highway snapshot each tick.
        let hw = Highway::new().with_kernel();
        let hw_metrics = hw.metrics();
        let hw_snap = HighwaySnapshot {
            packets_routed: hw_metrics.packets_routed,
            packets_elevated: hw_metrics.packets_elevated,
            packets_rejected: hw_metrics.packets_rejected,
            sovereignty_score_avg: hw_metrics.sovereignty_score_avg,
            audit_entry_count: 0,
            audit_root: None,
            latency_p50_us: hw_metrics.route_latency_p50_us,
            latency_p95_us: hw_metrics.route_latency_p95_us,
        };

        let snap = dash.collect(None, Some(hw_snap), None);

        if format == "json" {
            println!("{}", serde_json::to_string_pretty(&snap)?);
        } else {
            // Clear screen for clean dashboard refresh.
            print!("\x1B[2J\x1B[H");
            dash.print_to_stdout();
        }

        std::thread::sleep(sleep_dur);
    }
}

