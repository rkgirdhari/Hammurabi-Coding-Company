// AUTARCH IDE CLI — BSM-C v7.0.0 E2E IDE + FM-1 Sovereignty Boot
// "The IDE that builds itself, to build everything else."
//
// Boot sequence (mandatory, FM-1 Primary Axiom):
//   1. sovereignty::init()          — root of trust (Article I.3)
//   2. GenesisChain::init_root()    — constitution verification (Article IX)
//   3. SovereignIdentity::generate()— Ed25519 + ML-DSA-65 (RAM-only)
//   4. KryptDb::init()              — AES-256-GCM session store
//   5. NetworkGuard::from_env()     — ISOLATION by default (GAP-9)
//
// Commands (only reachable after successful boot):
//   build    <intent>    — Full L0→L4 pipeline
//   recall   <query>     — RAMemory code pattern recall
//   pipeline             — Show pipeline stage map
//
// Env vars:
//   AUTARCH_PASSPHRASE   — Genesis passphrase (required unless --dev)
//   AUTARCH_SPATIAL      — Spatial anchor, e.g. "LAT:44.8_LON:-91.5_ALT:274M"
//   AUTARCH_PUBKEY       — Ed25519 pubkey hex (prod mode)
//   AUTARCH_SIG          — Constitution signature hex (prod mode)
//   AUTARCH_DEV=1        — Dev mode: ephemeral keys, self-signed constitution

use clap::{Parser, Subcommand};
use autarch_ide::{dev_boot, prod_boot, print_boot_banner, IdePipeline};
use ramgenie::RAMemory;

#[cfg(feature = "tui")]
mod tui;

#[derive(Parser)]
#[command(
    name = "autarch-ide",
    version = "7.0.0",
    author = "R.K. Girdhari, Hammurabi Coding Company <hcc@hammurabicodingcompany.com>",
    about = "AUTARCH Sovereign IDE - BSM-C v7.0.0 E2E Pipeline",
    long_about = "Full L0->L4 sovereign build pipeline.\n\
                  L0: raw intent  L1: schema  L2: BSM markers  L3: workspace  L4: artifact\n\
                  Zero-Trace. Nine Gates. Self-replicating via Genesis Engine.\n\n\
                  Sovereignty boot (FM-1) runs before every command."
)]
struct Cli {
    /// Genesis passphrase - required for sovereignty boot.
    /// Reads from AUTARCH_PASSPHRASE env var if not provided.
    #[arg(short, long, env = "AUTARCH_PASSPHRASE", default_value = "")]
    passphrase: String,

    /// Spatial anchor string, e.g. "LAT:44.8113_LON:-91.4985_ALT:274M".
    /// Used as a component of the genesis root hash.
    #[arg(long, env = "AUTARCH_SPATIAL", default_value = "LAT:0.0000_LON:0.0000_ALT:0M")]
    spatial: String,

    /// Venice AI API key for AI-enhanced intent parsing.
    /// Reads VENICE_API_KEY env var if not provided here.
    /// Without a key RamGenie uses deterministic heuristic parse (offline mode).
    /// With a key: llama-3.3-70b classifies intent level + qwen-2.5-coder-32b
    /// enriches the schema description.
    #[arg(long, env = "VENICE_API_KEY", default_value = "")]
    venice_key: String,

    /// Development mode - generates ephemeral Ed25519 keys and self-signs the
    /// constitution. Safe for local development only. Set AUTARCH_DEV=1 or pass
    /// this flag.
    #[arg(long, env = "AUTARCH_DEV")]
    dev: bool,

    /// Launch the interactive TUI (ratatui terminal UI) instead of the CLI.
    /// Mirrors all CLI commands in an interactive terminal interface.
    #[arg(long)]
    #[cfg(feature = "tui")]
    tui: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the full L0->L4 sovereign build pipeline from a raw intent
    Build {
        /// L0 intent: raw natural language description of the app to build
        intent: String,
        /// Project name for the generated workspace
        #[arg(short, long, default_value = "sovereign-app")]
        name: String,
        /// Output directory for the generated workspace
        #[arg(short, long, default_value = "./")]
        output: String,
        /// Write workspace files to disk (default: dry-run)
        #[arg(short, long)]
        write: bool,
        /// Run Nine Gates validation after forge
        #[arg(long)]
        validate: bool,
        /// Run Genesis signing after build
        #[arg(long)]
        sign: bool,
        /// Output format: text, json
        #[arg(short, long, default_value = "text")]
        format: String,
    },
    /// Recall sovereign code patterns from RAMemory
    Recall {
        /// Query string (namespace, tag, or description fragment)
        query: String,
    },
    /// Show the AUTARCH BSM-C pipeline stage map
    Pipeline,
}

/// Sync entry-point. Spawns a 32 MiB stack thread and drives Tokio from there.
///
    /// Windows main-thread stack defaults to 1 MiB. The sovereignty boot chain
    /// (GenesisChain -> KryptDb -> ML-DSA key gen) produces large async future state
/// machines that overflow that limit. A dedicated thread with an adequate stack
/// avoids the overflow without requiring linker flags or manifest changes.
fn main() -> anyhow::Result<()> {
    let result = std::thread::Builder::new()
        .name("autarch-main".into())
        .stack_size(32 * 1024 * 1024) // 32 MiB - sufficient for sovereignty boot chain
        .spawn(|| {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("tokio runtime init failed")
                .block_on(ide_main())
        })
        .expect("failed to spawn autarch-main thread")
        .join()
        .expect("autarch-main thread panicked");
    result
}

async fn ide_main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("autarch_ide=info".parse()?)
                .add_directive("autarch_core=info".parse()?)
                .add_directive("ramgenie=info".parse()?)
                .add_directive("forge_lib=info".parse()?),
        )
        .init();

    let cli = Cli::parse();

    // -- FM-1: sovereignty::init() - mandatory pre-flight ---------------------
    // Every command must pass through this gate. A failed boot is a hard refusal.
    let passphrase = if cli.passphrase.is_empty() {
        anyhow::bail!(
            "Passphrase required. Set AUTARCH_PASSPHRASE env var or pass --passphrase. \
             Use --dev for development mode with ephemeral keys."
        );
    } else {
        cli.passphrase.as_str()
    };

    let dev_mode = cli.dev || std::env::var("AUTARCH_DEV").as_deref() == Ok("1");

    let session = if dev_mode {
        dev_boot(passphrase, &cli.spatial).await
    } else {
        prod_boot(passphrase, &cli.spatial).await
    }
    .map_err(|e| anyhow::anyhow!("sovereignty::init() failed - {e}"))?;

    print_boot_banner(&session);
    // -- Boot complete - session is live --------------------------------------

    // TUI mode
    #[cfg(feature = "tui")]
    if cli.tui {
        return tui::run_tui(&cli.venice_key)
            .map_err(|e| anyhow::anyhow!("TUI error: {e}"));
    }

    match cli.command {
        Some(Commands::Build { intent, name, output, write, validate, sign, format }) => {
            cmd_build(&session, &intent, &name, &output, write, validate, sign, &format, &cli.venice_key)?;
        }
        Some(Commands::Recall { query }) => {
            cmd_recall(&query);
        }
        Some(Commands::Pipeline) => {
            print_pipeline_map();
        }
        None => {
            // No subcommand and no --tui: print help
            eprintln!("No command specified. Use --tui for interactive mode or a subcommand (build/recall/pipeline).");
            eprintln!("Run with --help for usage.");
        }
    }

    // Session drops here - Article II zeroization runs automatically.
    Ok(())
}

fn cmd_build(
    session: &autarch_core::SovereignSession,
    intent: &str,
    name: &str,
    output: &str,
    write: bool,
    validate: bool,
    sign: bool,
    format: &str,
    venice_key: &str,
) -> anyhow::Result<()> {
    println!("==============================================================");
    println!("AUTARCH IDE - BSM-C v7.0.0 Sovereign Build Pipeline");
    println!("==============================================================");
    println!();

    let mut pipeline = IdePipeline::new(output, session.is_active());

    if validate {
        pipeline = pipeline.with_validation();
    }
    if sign {
        pipeline = pipeline.with_signing();
    }
    if !venice_key.is_empty() {
        pipeline = pipeline.with_venice(venice_key);
        println!("Venice AI : ENABLED  (llama-3.3-70b classify + qwen-2.5-coder-32b synthesize)");
    } else {
        println!("Venice AI : offline  (set --venice-key or VENICE_API_KEY to enable AI parse)");
    }
    println!();

    let result = pipeline.run(intent, name, write)?;

    match format {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        _ => {
            println!("L1 Schema");
            println!("  Project:    {}", result.l1_schema.project_name);
            println!("  Domain:     {}", result.l1_schema.domain);
            println!("  Entities:   {}", result.l1_schema.entity_count);
            println!("  Features:   {}", result.l1_schema.feature_count);
            println!("  Sovereignty: {}", result.l1_schema.sovereignty_markers.join(", "));
            println!();

            println!("L2 Crystal ({} markers)", result.l2_crystal.marker_count);
            for m in &result.l2_crystal.markers {
                println!("    {m}");
            }
            println!();

            println!("L3 Workspace");
            for line in result.l3_workspace_summary.lines() {
                println!("  {line}");
            }
            println!();

            println!("L4 Status");
            println!("  Validation: {}", result.l4_status.validation_note);
            println!("  Signing:    {}", result.l4_status.signing_note);
            println!();

            let score_indicator = if result.sovereignty_score >= 100.0 { "OK" }
                else if result.sovereignty_score >= 80.0 { "WARN" }
                else { "FAIL" };
            println!(
                "Sovereignty Score: {score_indicator} {:.0}%  |  Zero-Trace: {}",
                result.sovereignty_score,
                if result.zero_trace { "COMPLIANT" } else { "VIOLATION" }
            );

            if write {
                println!("\nWorkspace written. Next steps:");
                println!("  1. cd {output}/{name}");
                println!("  2. cargo build --release");
                println!("  3. cargo run --bin crucible -- validate .");
                println!("  4. genesis sign ./target/release/{name}");
            } else {
                println!("\nDry-run complete. Re-run with --write to generate files.");
            }
        }
    }

    Ok(())
}

fn cmd_recall(query: &str) {
    let mem = RAMemory::new();
    let results = mem.recall(query);

    if results.is_empty() {
        println!("RAMemory: no patterns found for '{query}'");
        return;
    }

    println!("RAMemory: '{}' -> {} pattern(s)\n", query, results.len());
    for p in results {
        println!("[{}] {}  (ns: {})", p.id, p.description, p.namespace);
        println!("  Tags:  {}", p.tags.join(", "));
        if !p.template.trim().is_empty() {
            let preview: String = p.template.lines().take(3).collect::<Vec<_>>().join("\n  ");
            println!("  Code preview:\n  {preview}");
        }
        println!();
    }
}

fn print_pipeline_map() {
    println!("==============================================================");
    println!("AUTARCH BSM-C Pipeline - L0->L4 Sovereign Build");
    println!("--------------------------------------------------------------");
    println!("BOOT sovereignty::init()  ->  FM-1 Primary Axiom");
    println!("--------------------------------------------------------------");
    println!("L0  Raw Intent       ->  ramgenie.intent.parse()");
    println!("L1  Schema           ->  bsm_c.crystallize()");
    println!("L2  BSM Markers      ->  forge.compile()");
    println!("L3  Rust Workspace   ->  crucible.validate() [Nine Gates]");
    println!("L4  Signed Artifact  ->  genesis.sign() [ML-DSA + Merkle]");
    println!("--------------------------------------------------------------");
    println!("Always active:  monitor.zero_trace()  memory.recall()");
    println!("                tailor.fit()  snowflake.generate()");
    println!("--------------------------------------------------------------");
    println!("Sovereignty:  Zero-Trace | Nine Gates | Article IX Genesis");
    println!("==============================================================");
}
