// Forge CLI — BSM-C Marker: forge.compile()
// Dispatches the Forge compiler from the command line.
//
// Usage:
//   forge compile <intent-or-schema> --name <project-name> [--output <dir>] [--write]
//   forge crystallize <schema>
//   forge recall <query>

use clap::{Parser, Subcommand};
use forge_lib::{Compiler};
use autarch_core::bsm_c::crystal::CrystalEngine;
use ramgenie::{IntentParser, RAMemory};

#[derive(Parser)]
#[command(
    name = "forge",
    version = "7.0.0",
    author = "Hammurabi Coding Company <hcc@hammurabicodingcompany.com>",
    about = "AUTARCH Forge — L2 BSM Markers → L3 Sovereign Rust Workspace"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a schema/intent string into a sovereign Rust workspace
    Compile {
        /// Intent text, .autarch.yaml content, or path to schema file
        input: String,
        /// Project name for the generated workspace
        #[arg(short, long, default_value = "sovereign-app")]
        name: String,
        /// Output directory (default: current directory)
        #[arg(short, long, default_value = "./")]
        output: String,
        /// Write the workspace to disk (default: dry-run, prints spec only)
        #[arg(short, long)]
        write: bool,
    },
    /// Crystallize schema text into L2 BSM markers (no workspace generation)
    Crystallize {
        /// Schema text or path to .autarch.yaml
        input: String,
        /// Output format: text, json
        #[arg(short, long, default_value = "text")]
        format: String,
    },
    /// Recall sovereign code patterns from RAMemory
    Recall {
        /// Query string (namespace, tag, or description fragment)
        query: String,
    },
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_target(false).init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Compile { input, name, output, write } => {
            cmd_compile(&input, &name, &output, write)?;
        }
        Commands::Crystallize { input, format } => {
            cmd_crystallize(&input, &format)?;
        }
        Commands::Recall { query } => {
            cmd_recall(&query);
        }
    }

    Ok(())
}

fn cmd_compile(input: &str, name: &str, output: &str, write: bool) -> anyhow::Result<()> {
    // Resolve input: file path or inline text
    let schema = resolve_input(input)?;

    tracing::info!("Forge compiling: '{name}'");

    // L1: Parse intent
    let mut parser = IntentParser::new();
    let l1 = parser.parse(&schema)?;
    tracing::info!("  L1 schema: domain={}, project={}", l1.domain, l1.project_name);

    // L2: Crystallize to BSM markers
    let crystal = CrystalEngine::crystallize(&schema);
    tracing::info!("  L2 markers: {} markers, sovereignty={:.0}%",
        crystal.markers.len(), crystal.sovereignty_score);

    // L3: Forge workspace
    let compiler = Compiler::new(output);
    let workspace = compiler.compile(&crystal, name)?;

    if write {
        compiler.write(&workspace)?;
        println!("Forge wrote workspace to: {}", workspace.root_path.display());
    } else {
        // Dry-run: print summary and Cargo.toml
        println!("{}", workspace.summary());
        println!("\n--- Generated Cargo.toml ---");
        println!("{}", workspace.generate_cargo_toml());
        if !crystal.markers.is_empty() {
            println!("\n--- BSM-C Markers ---");
            for m in &crystal.markers {
                println!("  {}", m.notation_full());
            }
        }
        println!("\nRe-run with --write to generate files.");
    }

    Ok(())
}

fn cmd_crystallize(input: &str, format: &str) -> anyhow::Result<()> {
    let schema = resolve_input(input)?;
    let crystal = CrystalEngine::crystallize(&schema);

    match format {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&crystal)?);
        }
        _ => {
            println!("BSM-C Crystallization Report");
            println!("  Sovereignty Score: {:.0}%", crystal.sovereignty_score);
            println!("  Zero-Trace:        {}", crystal.zero_trace);
            println!("  Markers ({}):", crystal.markers.len());
            for m in &crystal.markers {
                println!("    {}", m.notation_full());
            }
            println!("\n--- BSM-C Source ---");
            println!("{}", crystal.bsm_source);
        }
    }

    Ok(())
}

fn cmd_recall(query: &str) {
    let mem = RAMemory::new();
    let results = mem.recall(query);

    if results.is_empty() {
        println!("No patterns found for query: '{query}'");
        return;
    }

    println!("RAMemory recall: '{}' → {} pattern(s)", query, results.len());
    for pattern in results {
        println!("\n  [{}] {} (ns: {})", pattern.id, pattern.description, pattern.namespace);
        println!("  Tags: {}", pattern.tags.join(", "));
        println!("  Usage: {}", pattern.usage_count);
    }
}

fn resolve_input(input: &str) -> anyhow::Result<String> {
    let path = std::path::Path::new(input);
    if path.exists() && path.is_file() {
        Ok(std::fs::read_to_string(path)?)
    } else {
        Ok(input.to_string())
    }
}
