use clap::{Parser, Subcommand};
use colored::Colorize;
use tracing_subscriber::EnvFilter;

mod gates;
mod report;
mod validators;

use gates::GateRunner;

#[derive(Parser)]
#[command(
    name = "crucible",
    version = "7.0.0",
    author = "Hammurabi Coding Company <hcc@hammurabicodingcompany.com>",
    about = "AUTARCH Nine Gates CLI Validator — sovereignty enforcement"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run all Nine Gates validation on a project directory
    Validate {
        /// Path to the project root
        #[arg(default_value = "./")]
        path: String,
        /// Output format: text, json
        #[arg(short = 'o', long, default_value = "text")]
        format: String,
        /// Fail fast on first gate violation
        #[arg(short = 'f', long)]
        fail_fast: bool,
    },
    /// Run a specific gate only
    Gate {
        /// Gate number (1-9)
        #[arg(value_parser = clap::value_parser!(u8).range(1..=9))]
        number: u8,
        /// Path to the project root
        #[arg(default_value = "./")]
        path: String,
    },
    /// Show gate descriptions
    Info,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Validate { path, format, fail_fast } => {
            run_validate(&path, &format, fail_fast).await?;
        }
        Commands::Gate { number, path } => {
            run_single_gate(number, &path).await?;
        }
        Commands::Info => {
            print_gate_info();
        }
    }

    Ok(())
}

async fn run_validate(path: &str, format: &str, fail_fast: bool) -> anyhow::Result<()> {
    println!(
        "\n{}",
        "╔══════════════════════════════════════╗".bright_cyan()
    );
    println!(
        "{}",
        "║   CRUCIBLE — Nine Gates Validation   ║".bright_cyan()
    );
    println!(
        "{}\n",
        "╚══════════════════════════════════════╝".bright_cyan()
    );

    let runner = GateRunner::new(path, fail_fast);
    let report = runner.run_all().await?;

    match format {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        _ => {
            report.print_text();
        }
    }

    if !report.all_passed() {
        std::process::exit(1);
    }

    Ok(())
}

async fn run_single_gate(number: u8, path: &str) -> anyhow::Result<()> {
    let runner = GateRunner::new(path, false);
    let result = runner.run_gate(number).await?;
    println!("{:?}", result);
    if !result.passed {
        std::process::exit(1);
    }
    Ok(())
}

fn print_gate_info() {
    let gates = [
        (1, "Type Safety", "Rust type system compliance"),
        (2, "Security Scan", "Vulnerability and unsafe code detection"),
        (3, "Dependency Integrity", "Supply chain verification"),
        (4, "Compliance Check", "Regulatory conformance"),
        (5, "Performance Bounds", "Runtime efficiency checks"),
        (6, "Memory Safety", "No unsafe without justification"),
        (7, "API Contract", "Interface consistency"),
        (8, "Schema Conformance", "Data structure validation"),
        (9, "Philosophy", "Zero-Trace sovereignty enforcement"),
    ];

    println!("\n{}", "Nine Gates — AUTARCH Validation Protocol".bright_cyan().bold());
    println!("{}", "─".repeat(60).bright_black());
    for (n, name, desc) in &gates {
        println!(
            "  {} {} — {}",
            format!("Gate {n}:").bright_yellow().bold(),
            name.white().bold(),
            desc.bright_black()
        );
    }
    println!();
}
