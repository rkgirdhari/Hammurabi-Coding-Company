// RAMGenie — Sovereign CLI
// BSM-C v7.0.0: L0 Intent Parser + RAMemory + DIEM Economic Gate
//
// Subcommands:
//   parse   -- L0 → L1 intent parse (deterministic or Venice AI-assisted)
//   recall  -- recall sovereign code patterns from RAM
//   balance -- check DIEM compute credit balance from SDBP session file
//   stake   -- compute DIEM yield from a VVV stake amount (offline, no disk write)
//   status  -- pipeline position and module status
//
// DIEM Tokenomics (BSM-C v7.0.0):
//   VVV earned via SDBP data auctions.
//   VVV staked in SDBP → mints DIEM compute credits (10 VVV = 1 DIEM).
//   DIEM burned to pay for Venice AI inference calls.
//   Inference is PURCHASED work, not earned work.

use clap::{Parser, Subcommand};
use ramgenie::{compute_diem_mint, DiemGate, IntentParser, RAMemory};

#[derive(Parser, Debug)]
#[command(
    name = "ramgenie",
    version = "7.0.0",
    about = "AUTARCH OS — RAMGenie L0 Intent Parser + DIEM Economic Gate",
    long_about = None
)]
struct Args {
    /// Path to SDBP session file (for DIEM balance read/write).
    /// If omitted, the DIEM gate runs in dev mode (no balance enforcement).
    #[arg(long, global = true)]
    session_file: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Parse raw intent text into an L1 sovereign schema.
    Parse {
        /// Raw intent text (L0 → L1 pipeline).
        #[arg(short, long)]
        text: String,

        /// Use Venice AI assistance (llama-3.3-70b + qwen-2.5-coder-32b).
        /// Requires VENICE_API_KEY in OS keyring or environment.
        /// Burns 1 DIEM per call from --participant's balance.
        #[arg(long)]
        ai: bool,

        /// Participant UUID to charge DIEM for AI inference.
        /// Required when --ai is set and --session-file is provided.
        #[arg(long)]
        participant: Option<String>,

        /// Output format: text (default) or json.
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Recall sovereign code patterns from RAM memory.
    Recall {
        /// Query: namespace, tag, or description fragment.
        #[arg(short, long)]
        key: String,
    },

    /// Check DIEM compute credit balance for a participant.
    /// Reads from the SDBP session file specified by --session-file.
    Balance {
        /// Participant UUID to query.
        #[arg(long)]
        participant: String,
    },

    /// Compute DIEM yield for a VVV stake amount (offline calculation).
    /// Sovereign exchange rate: 10 VVV = 1 DIEM (anti-inflationary, v7.0.0).
    /// NOTE: This does NOT execute the stake — use 'sdbp stake' to stake.
    Stake {
        /// Amount of VVV to hypothetically stake.
        #[arg(long)]
        vvv: u64,
    },

    /// Show pipeline position and module status.
    Status,
}

fn main() {
    let args = Args::parse();
    // Use tokio single-thread runtime — ramgenie is a CLI, not a server.
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime init failed");
    if let Err(e) = rt.block_on(run(args)) {
        eprintln!("ramgenie error: {e}");
        std::process::exit(1);
    }
}

async fn run(args: Args) -> anyhow::Result<()> {
    // Build the DIEM gate from the global --session-file flag.
    let gate = match &args.session_file {
        Some(path) => DiemGate::with_session(path),
        None => DiemGate::dev_mode(),
    };

    match args.command {
        None => {
            println!("RAMGenie v4.0 — L0 Intent Parser + DIEM Economic Gate");
            println!("  Pipeline: L0 (raw intent) -> L1 (structured schema)");
            println!("  Tokenomics: VVV (SDBP auctions) -> stake -> DIEM -> burn -> Venice AI");
            println!("  Zero-Trace: all state RAM-only (Article II)");
            println!("Use 'ramgenie --help' for available commands");
        }

        Some(Commands::Parse {
            text,
            ai,
            participant,
            format,
        }) => {
            let mut parser = IntentParser::new();

            if ai {
                // AI-assisted parse with DIEM Economic Gate.
                let gate_param = participant.as_deref().map(|pid| (&gate, pid));

                let (schema, commitment) = parser
                    .parse_with_ai(&text, gate_param)
                    .await
                    .map_err(|e| anyhow::anyhow!("{e}"))?;

                match format.as_str() {
                    "json" => {
                        let out = serde_json::json!({
                            "schema": schema,
                            "diem_burn": commitment,
                        });
                        println!("{}", serde_json::to_string_pretty(&out)?);
                    }
                    _ => {
                        print_schema_text(&schema);
                        if let Some(c) = &commitment {
                            println!();
                            println!("  DIEM Burn ──────────────────────────────────");
                            println!("  Cost          : {} DIEM", c.cost_diem);
                            println!(
                                "  Remaining     : {}",
                                if c.diem_remaining == u64::MAX {
                                    "∞ (dev mode)".to_string()
                                } else {
                                    c.diem_remaining.to_string()
                                }
                            );
                            println!(
                                "  Commitment    : {}...{}",
                                &c.commitment_hash[..8],
                                &c.commitment_hash[c.commitment_hash.len() - 8..]
                            );
                            println!(
                                "  Inference hash: {}...{}",
                                &c.inference_hash[..8],
                                &c.inference_hash[c.inference_hash.len() - 8..]
                            );
                            println!("  Timestamp     : {}", c.timestamp_utc);
                        } else if args.session_file.is_none() {
                            println!("\n  [dev mode — no DIEM deducted, no session file]");
                        }
                    }
                }
            } else {
                // Deterministic heuristic parse — no Venice call, no DIEM burn.
                let schema = parser.parse(&text)?;
                match format.as_str() {
                    "json" => {
                        println!("{}", serde_json::to_string_pretty(&schema)?);
                    }
                    _ => {
                        print_schema_text(&schema);
                    }
                }
            }
        }

        Some(Commands::Recall { key }) => {
            let mem = RAMemory::new();
            let results = mem.recall(&key);

            if results.is_empty() {
                println!("RAMemory: no patterns found for '{key}'");
                println!("  Try: auth, sovereign, zero-trace, api, kernel, session");
                return Ok(());
            }

            println!("RAMemory: '{}' -> {} pattern(s)\n", key, results.len());
            for p in results {
                println!("[{}] {}", p.id, p.description);
                println!("  Namespace : {}", p.namespace);
                println!("  Tags      : {}", p.tags.join(", "));
                println!("  Usage     : {}", p.usage_count);
                if !p.template.trim().is_empty() {
                    let preview: String =
                        p.template.lines().take(3).collect::<Vec<_>>().join("\n  ");
                    println!("  Code:\n  {preview}");
                }
                println!();
            }
        }

        Some(Commands::Balance { participant }) => {
            if args.session_file.is_none() {
                println!(
                    "  [dev mode — no session file; use --session-file PATH to read live balance]"
                );
                return Ok(());
            }
            match gate.check_balance(&participant) {
                Ok(balance) => {
                    println!("╔══════════════════════════════════════════════════════╗");
                    println!("║  RAMGenie — DIEM Compute Credit Balance             ║");
                    println!("╠══════════════════════════════════════════════════════╣");
                    println!("  Participant : {}", &participant);
                    println!(
                        "  DIEM        : {} (1 DIEM = 1 Venice AI inference)",
                        balance
                    );
                    println!("  Earn more   : stake VVV in SDBP (10 VVV = 1 DIEM)");
                    println!("╚══════════════════════════════════════════════════════╝");
                }
                Err(e) => {
                    eprintln!("Balance query failed: {e}");
                    std::process::exit(1);
                }
            }
        }

        Some(Commands::Stake { vvv }) => {
            let (diem_yield, vvv_consumed) = compute_diem_mint(vvv);
            let vvv_remainder = vvv - vvv_consumed;
            println!("╔══════════════════════════════════════════════════════╗");
            println!("║  RAMGenie — VVV Stake Calculator (offline)          ║");
            println!("╠══════════════════════════════════════════════════════╣");
            println!("  Exchange rate : 10 VVV = 1 DIEM (anti-inflationary)");
            println!("  VVV to stake  : {vvv}");
            println!("  VVV consumed  : {vvv_consumed}");
            println!("  VVV remainder : {vvv_remainder} (returned to balance)");
            println!("  DIEM yield    : {diem_yield}");
            println!("  Inference cap : {diem_yield} Venice AI calls");
            if vvv_consumed == 0 {
                println!();
                println!("  WARNING: minimum stake is 10 VVV (yields 1 DIEM).");
            }
            println!("╚══════════════════════════════════════════════════════╝");
            println!("  Run 'sdbp stake --participant <UUID> --vvv {vvv}' to execute.");
        }

        Some(Commands::Status) => {
            println!("╔══════════════════════════════════════════════════════╗");
            println!("║  RAMGenie Status — BSM-C v4.0 / Sovereign v7.0.0   ║");
            println!("╠══════════════════════════════════════════════════════╣");
            println!("║  Pipeline        : L0 -> L1                         ║");
            println!("║  IntentParser    : ACTIVE (ramgenie.intent.parse())  ║");
            println!("║  RAMemory        : ACTIVE (memory.recall())          ║");
            println!("║  DIEM Gate       : ACTIVE (diem.gate.check() | burn) ║");
            println!("║  Venice AI       : BRIDGE TIER (opt-in required)     ║");
            println!("║  Zero-Trace      : COMPLIANT (RAM-only, no tracking) ║");
            let mem = RAMemory::new();
            let total = mem.recall("").len();
            println!("║  Pattern bank    : {total:<3} patterns loaded               ║");
            let session_status = match &args.session_file {
                Some(p) => format!("attached ({})", p),
                None => "dev mode (no session file)".to_string(),
            };
            println!("  Session file  : {session_status}");
            println!("╚══════════════════════════════════════════════════════╝");
        }
    }

    Ok(())
}

fn print_schema_text(schema: &ramgenie::L1Schema) {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║  RAMGenie — L0 -> L1 Intent Parse Result            ║");
    println!("╚══════════════════════════════════════════════════════╝");
    println!("  Project    : {}", schema.project_name);
    println!("  Domain     : {}", schema.domain);
    println!("  Level      : {}", schema.intent_level);
    println!("  Entities   : {}", schema.entities.len());
    println!("  Features   : {}", schema.features.len());
    println!("  Sovereignty: {}", schema.sovereignty_markers.join(", "));
    if !schema.entities.is_empty() {
        println!("\n  Entities:");
        for e in &schema.entities {
            println!("    [Entity] {} ({} fields)", e.name, e.fields.len());
        }
    }
    if !schema.features.is_empty() {
        println!("\n  Features:");
        for f in &schema.features {
            println!("    + {} ({})", f.name, f.feature_type);
        }
    }
}
