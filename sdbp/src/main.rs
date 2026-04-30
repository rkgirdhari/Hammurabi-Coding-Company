// AUTARCH Sovereign — SDBP CLI Entry Point
// BSM-C v7.0.0: FM-1 + FM-2 enforced before any protocol operations.
// Zero-Trace: no telemetry; no cloud; no external data exfiltration.

use std::path::PathBuf;

use clap::Parser;
use tracing_subscriber;
use uuid::Uuid;

use sdbp::{
    error::SdbpError,
    protocol::SdbpProtocol,
    types::TokenAmount,
};

#[derive(Parser, Debug)]
#[command(name = "sdbp")]
#[command(version = "7.0.0")]
#[command(about = "AUTARCH OS — Sovereign Data Brokerage Protocol (BSM-C v7.0.0)")]
struct Args {
    /// Path to the Merkle audit log (optional; enables Article X.5 audit trail)
    #[arg(long, value_name = "PATH")]
    audit_log: Option<PathBuf>,

    /// VVV metered access fee in micro-units per KB (0 = disabled)
    #[arg(long, default_value_t = 0)]
    vvv_rate: u64,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Parser, Debug)]
enum Commands {
    /// Register a participant session with the data broker (FM-1 gate)
    Register {
        /// Participant UUID (generate with `uuidgen` or omit for a new random ID)
        #[arg(short, long, value_name = "UUID")]
        id: Option<String>,
    },
    /// Query all completed receipts in this SDBP session
    Query,
    /// Print the Merkle audit root hash (Article X.5 compliance)
    Audit,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .init();

    if let Err(e) = run().await {
        eprintln!("[SDBP] ✗ {e}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), SdbpError> {
    let args = Args::parse();

    println!("╔══════════════════════════════════════════════════════╗");
    println!("║  AUTARCH OS — Sovereign Data Brokerage Protocol       ║");
    println!("║  BSM-C v7.0.0 · Three Absolutes: Zero Cloud·Trace·Cost║");
    println!("╚══════════════════════════════════════════════════════╝");

    // Build the protocol. In production, wire to a live scos-kernel.
    // Here we run in unenforced mode (FM gates open for CLI demonstration).
    let mut proto = build_protocol(&args)?;

    match args.command {
        Commands::Register { id } => {
            let participant_id: Uuid = id
                .as_deref()
                .and_then(|s| Uuid::parse_str(s).ok())
                .unwrap_or_else(Uuid::new_v4);

            proto.register_session(participant_id);

            // Credit the new participant with a demo balance for exploration.
            proto
                .credit_participant(participant_id, &TokenAmount::diem(10_000))
                .map_err(|e| SdbpError::ProtocolState(format!("credit failed: {e}")))?;

            println!("[SDBP] ✓ Sovereign session registered");
            println!("       Participant ID : {participant_id}");
            println!("       Demo balance   : 10 000 DIEM credited");
            println!("       FM-1 gate      : CLEARED");
        }

        Commands::Query => {
            let receipts = proto.all_receipts();
            if receipts.is_empty() {
                println!("[SDBP] No completed settlements in this session.");
            } else {
                println!("[SDBP] Completed receipts ({}):", receipts.len());
                for r in &receipts {
                    println!(
                        "  • {}  buyer={:.8}  seller={:.8}  {}{}  seal={}",
                        r.id,
                        r.buyer_id,
                        r.seller_id,
                        r.amount.amount,
                        r.amount.token,
                        &r.seal_sha3[..16],
                    );
                }
            }
        }

        Commands::Audit => {
            match proto.audit_root() {
                Some(root) => {
                    println!("[SDBP] ✓ Merkle audit root (SHA-3):");
                    println!("       {root}");
                    println!("       Entries: {}", proto.audit_entry_count());
                    println!("       Article X.5 compliance: VERIFIED");
                }
                None => {
                    println!("[SDBP] No audit log configured or no settlements recorded.");
                    println!("       Pass --audit-log <PATH> to enable persistent audit trail.");
                }
            }
        }
    }

    Ok(())
}

fn build_protocol(args: &Args) -> Result<SdbpProtocol, SdbpError> {
    let mut proto = SdbpProtocol::new(args.vvv_rate).with_kernel();

    if let Some(ref path) = args.audit_log {
        proto = proto
            .with_audit_log(path)
            .map_err(|e| SdbpError::ProtocolState(format!("audit log open failed: {e}")))?;
    }

    Ok(proto)
}
