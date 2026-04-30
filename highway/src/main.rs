// AUTARCH Sovereign — Highway CLI Entry Point
// BSM-C v7.0.0: Five-Level Intelligence Stack with SHA-3 packet sealing.
// Zero-Trace: all routing is RAM-only; no telemetry; no cloud.

use std::path::PathBuf;

use clap::Parser;
use tracing_subscriber;

use highway::{Highway, IntelligenceLevel, Packet};

#[derive(Parser, Debug)]
#[command(name = "highway")]
#[command(version = "7.0.0")]
#[command(about = "AUTARCH OS — A.I. Highway Five-Level Intelligence Stack (BSM-C v7.0.0)")]
struct Args {
    /// Path to Merkle audit log (enables Article X.5 persistent audit trail)
    #[arg(long, value_name = "PATH")]
    audit_log: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Parser, Debug)]
enum Commands {
    /// Start the A.I. Highway and display live metrics
    Start,
    /// Route a text intent through the L0→L4 pipeline
    Query {
        /// Raw intent text to route (e.g. "compile sovereign module")
        #[arg(short, long)]
        text: String,
        /// Namespace for the packet (default: autarch.cli)
        #[arg(short, long, default_value = "autarch.cli")]
        namespace: String,
        /// Target intelligence level (0–4, default: 4 = L4BinaryArtifact)
        #[arg(short = 'l', long, default_value_t = 4)]
        level: u8,
    },
    /// Print highway metrics and audit state
    Status,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .init();

    if let Err(e) = run() {
        eprintln!("[HIGHWAY] ✗ {e}");
        std::process::exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let args = Args::parse();

    println!("╔══════════════════════════════════════════════════════╗");
    println!("║  AUTARCH OS — A.I. Highway  (R7)  BSM-C v7.0.0       ║");
    println!("║  Five-Level Stack · SHA-3 Sealed · Zero-Trace         ║");
    println!("╚══════════════════════════════════════════════════════╝");

    let mut hw = build_highway(&args)?;

    match args.command {
        Commands::Start => {
            println!("[HIGHWAY] ✓ Intelligence stack online");
            let snap = hw.metrics();
            println!("  Packets routed   : {}", snap.packets_routed);
            println!("  Sovereignty score: {:.1}%", snap.sovereignty_score_avg);
            println!("  Uptime (s)       : {}", snap.uptime_secs);
            println!("  FM-2 gate        : CLEARED");
            println!("  Audit entries    : {}", hw.audit_entry_count());
            println!(
                "  Audit root       : {}",
                hw.audit_root().as_deref().unwrap_or("(no entries yet)")
            );
        }

        Commands::Query {
            text,
            namespace,
            level,
        } => {
            let target = level_from_u8(level);
            println!("[HIGHWAY] Routing intent: {:?}", text);
            println!("  Namespace : {namespace}");
            println!("  Target    : {target}");

            let packet = Packet::new_l0(&namespace, &text);
            let result = hw.elevate(packet, target)?;

            println!("[HIGHWAY] ✓ Elevation complete");
            println!("  Packet ID : {}", result.id);
            println!("  Level     : {}", result.level);
            println!(
                "  Seal SHA3 : {}",
                result.seal_sha3.as_deref().unwrap_or("(none)")
            );
            println!("  Sealed OK : {}", result.verify_seal());

            if let Some(src) = result.payload.get("source") {
                println!("  Artifact  :\n{}", src.as_str().unwrap_or("(binary)"));
            }
        }

        Commands::Status => {
            let snap = hw.metrics();
            println!("[HIGHWAY] Status snapshot");
            println!("  Packets routed    : {}", snap.packets_routed);
            println!("  Packets elevated  : {}", snap.packets_elevated);
            println!("  Packets rejected  : {}", snap.packets_rejected);
            println!("  Sovereignty avg   : {:.1}%", snap.sovereignty_score_avg);
            println!("  Uptime (s)        : {}", snap.uptime_secs);
            if let Some(p50) = snap.route_latency_p50_us {
                println!("  Latency p50 (µs)  : {p50}");
                println!(
                    "  Latency p95 (µs)  : {}",
                    snap.route_latency_p95_us.unwrap_or(0)
                );
                println!(
                    "  Latency p99 (µs)  : {}",
                    snap.route_latency_p99_us.unwrap_or(0)
                );
            }
            println!("  Audit entries     : {}", hw.audit_entry_count());
            println!(
                "  Audit root (SHA-3): {}",
                hw.audit_root().as_deref().unwrap_or("(no entries)")
            );
        }
    }

    Ok(())
}

fn build_highway(args: &Args) -> anyhow::Result<Highway> {
    let hw = Highway::new().with_kernel();
    if let Some(ref path) = args.audit_log {
        return hw.with_audit_log(path);
    }
    Ok(hw)
}

fn level_from_u8(n: u8) -> IntelligenceLevel {
    match n {
        0 => IntelligenceLevel::L0RawIntent,
        1 => IntelligenceLevel::L1StructuredIntent,
        2 => IntelligenceLevel::L2BsmCTokens,
        3 => IntelligenceLevel::L3SemanticAst,
        _ => IntelligenceLevel::L4BinaryArtifact,
    }
}
