use clap::{Parser, Subcommand};
use soul_garden::{EntityKind, GerminationSpec, SoulGarden};
use serde_json::json;

#[derive(Parser, Debug)]
#[command(
    name = "soul-garden",
    version = "5.0.0",
    about = "AUTARCH OS — Soul-Garden: Sovereign Entity Incubation Protocol",
    long_about = "RAM-only entity lifecycle manager. Seed → Sprout → Sapling → Growth → Bloom → Fruit → Harvest.\nAll state is Zero-Trace (Article II). No disk writes within this crate."
)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Run a full lifecycle demo: germinate an entity and advance it to Fruit
    Demo {
        /// Entity name
        #[arg(default_value = "genesis-agent")]
        name: String,
        /// Entity kind: VanguardAgent | BsmCModule | AiModel | ApiEndpoint | DataSchema | ProtocolHandler
        #[arg(short, long, default_value = "VanguardAgent")]
        kind: String,
    },
    /// Show consciousness levels and advancement requirements
    Info,
    /// Show garden metrics for a sample sovereign garden
    Audit,
    /// Show entity kinds available in the protocol
    Kinds,
}

fn parse_kind(s: &str) -> EntityKind {
    match s {
        "BsmCModule"      => EntityKind::BsmCModule,
        "AiModel"         => EntityKind::AiModel,
        "ApiEndpoint"     => EntityKind::ApiEndpoint,
        "DataSchema"      => EntityKind::DataSchema,
        "ProtocolHandler" => EntityKind::ProtocolHandler,
        _                 => EntityKind::VanguardAgent,
    }
}

fn main() {
    let args = Args::parse();
    if let Err(e) = run(args) {
        eprintln!("soul-garden error: {e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> anyhow::Result<()> {
    match args.command {
        None => {
            println!("Soul-Garden v5.0 — Sovereign Entity Incubation Protocol");
            println!("  Levels: Seed → Sprout → Sapling → Growth → Bloom → Fruit");
            println!("  Zero-Trace: all state RAM-only (Article II)");
            println!("  Agent Gov: Article V lifecycle gates");
            println!("Use 'soul-garden --help' for commands");
        }

        Some(Commands::Demo { name, kind }) => {
            let entity_kind = parse_kind(&kind);
            println!("╔══════════════════════════════════════════════════════╗");
            println!("║  Soul-Garden — Full Lifecycle Demo                  ║");
            println!("╚══════════════════════════════════════════════════════╝");

            let mut garden = SoulGarden::new();

            let spec = GerminationSpec::new(&name, entity_kind)
                .with_sovereignty(90)
                .with_spec(json!({
                    "version": "1.0.0",
                    "entrypoint": "run",
                    "permissions": ["read", "write"],
                    "genesis": true
                }));

            let entity = garden.germinate(spec)?;
            let id = entity.id;
            println!("  [GERMINATED] '{}' — Level: {:?}  Score: {}", name, entity.level, entity.sovereignty_score);

            // Advance through all levels
            let levels = ["Sprout", "Sapling", "Growth", "Bloom", "Fruit"];
            for level in levels {
                match garden.advance(id) {
                    Ok(new_level) => println!("  [ADVANCE]    → {:?}", new_level),
                    Err(e) => {
                        println!("  [BLOCKED]    at {level}: {e}");
                        break;
                    }
                }
            }

            // Harvest
            match garden.harvest(id) {
                Ok(harvested) => {
                    println!("  [HARVESTED]  '{}' ready for production", harvested.name);
                    println!();
                    let metrics = garden.garden_metrics();
                    println!("  Garden after harvest:");
                    println!("    Live entities : {}", metrics.live_entity_count);
                    println!("    Harvestable   : {}", metrics.harvestable_count);
                    println!("    Tier          : {}", metrics.sovereignty_tier);
                }
                Err(e) => println!("  [HARVEST FAILED] {e}"),
            }
        }

        Some(Commands::Info) => {
            println!("╔══════════════════════════════════════════════════════╗");
            println!("║  Soul-Garden — Consciousness Levels                 ║");
            println!("╠══════════════════════════════════════════════════════╣");
            let levels = [
                ("Seed",   "Initial state. Score ≥ 10 + spec present to advance."),
                ("Sprout", "Score ≥ 10, spec non-empty object."),
                ("Sapling","Spec has 'version' field."),
                ("Growth", "Spec has 'version' + 'entrypoint'. Score ≥ 35."),
                ("Bloom",  "VanguardAgent: 'permissions' required. Score ≥ 60."),
                ("Fruit",  "Score ≥ 85. Lineage or genesis:true in spec."),
                ("Compost","Secure destruction. Entity zeroized from RAM."),
            ];
            for (level, req) in levels {
                println!("║  {:8} — {}{}║",
                    level, req,
                    " ".repeat(50_usize.saturating_sub(req.len())));
            }
            println!("╚══════════════════════════════════════════════════════╝");
        }

        Some(Commands::Audit) => {
            println!("╔══════════════════════════════════════════════════════╗");
            println!("║  Soul-Garden — Sovereignty Audit                    ║");
            println!("╚══════════════════════════════════════════════════════╝");

            let mut garden = SoulGarden::new();

            // Seed a representative set
            let seeds: &[(&str, EntityKind, u8)] = &[
                ("alpha-agent",  EntityKind::VanguardAgent,   90),
                ("beta-module",  EntityKind::BsmCModule,       75),
                ("gamma-schema", EntityKind::DataSchema,       60),
                ("delta-api",    EntityKind::ApiEndpoint,      45),
            ];
            let mut ids = vec![];
            for (name, kind, score) in seeds {
                let spec = GerminationSpec::new(*name, kind.clone())
                    .with_sovereignty(*score)
                    .with_spec(json!({ "version": "1.0.0", "entrypoint": "run", "genesis": true }));
                let e = garden.germinate(spec)?;
                ids.push(e.id);
            }

            // Advance each as far as possible
            for id in &ids {
                for _ in 0..6 {
                    if garden.advance(*id).is_err() { break; }
                }
            }

            let metrics = garden.garden_metrics();
            println!("  Live entities : {}", metrics.live_entity_count);
            println!("  Harvestable   : {} (at Fruit level)", metrics.harvestable_count);
            println!("  Mean score    : {:.0}%", metrics.mean_sovereignty_score.unwrap_or(0.0));
            println!("  Tier          : {}", metrics.sovereignty_tier);
            println!();
            println!("  Level distribution:");
            let mut levels: Vec<_> = metrics.level_distribution.iter().collect();
            levels.sort_by_key(|(k, _)| k.as_str());
            for (level, count) in levels {
                println!("    {:10} : {count}", level);
            }
            println!();
            println!("  Entity reports:");
            for r in &metrics.entity_reports {
                println!("    {:20} score={:3}  level={:?}", r.entity_name, r.sovereignty_score, r.level);
            }
        }

        Some(Commands::Kinds) => {
            println!("Soul-Garden — Entity Kinds");
            println!("  VanguardAgent   — Autonomous AI agent (requires 'permissions' at Bloom)");
            println!("  BsmCModule      — BSM-C compiler module");
            println!("  AiModel         — Machine learning model artifact");
            println!("  ApiEndpoint     — REST/gRPC API surface");
            println!("  DataSchema      — Data structure definition");
            println!("  ProtocolHandler — Network or IPC protocol handler");
        }
    }

    Ok(())
}

