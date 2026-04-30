// ADHDAI CLI — Burst Engine Command Interface
// A05: `cargo run --bin adhdai -- burst ./test`
// Zero-Trace: all session state RAM-only, no disk writes.

use adhdai::{BurstEngine, BurstThrottler};
use clap::{Parser, Subcommand};
use serde_json::json;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "adhdai",
    version = "7.0.0",
    about = "AUTARCH OS — ADHD-AI Burst Engine",
    long_about = "Hyperfocus burst session manager. All data is RAM-only (Zero-Trace)."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start a burst session for a task or directory
    Burst {
        /// Task description or path to analyse
        input: PathBuf,

        /// Namespace (e.g. autarch.core.bsm-c)
        #[arg(short, long, default_value = "autarch.burst")]
        namespace: String,

        /// Duration in minutes
        #[arg(short, long, default_value_t = 25)]
        duration: u32,
    },
    /// Show current burst status (RAM-only)
    Status,
    /// Show throttler headroom
    Throttle,
}

fn main() {
    let cli = Cli::parse();
    let start = Instant::now();

    match cli.command {
        Commands::Burst { input, namespace, duration } => {
            cmd_burst(input, namespace, duration, start);
        }
        Commands::Status => {
            cmd_status();
        }
        Commands::Throttle => {
            cmd_throttle();
        }
    }
}

fn cmd_burst(input: PathBuf, namespace: String, duration: u32, start: Instant) {
    let task_label = input.to_string_lossy().to_string();

    // Collect task hints from path if it exists
    let task_hints = if input.is_dir() {
        collect_dir_hints(&input)
    } else if input.is_file() {
        collect_file_hints(&input)
    } else {
        // Treat as raw task description string
        vec![task_label.clone()]
    };

    let mut engine = BurstEngine::new();
    engine.start_burst(&task_label, &namespace, duration);

    let elapsed_ms = start.elapsed().as_millis();

    let spec = json!({
        "burst": {
            "task": task_label,
            "namespace": namespace,
            "duration_minutes": duration,
            "hints": task_hints,
        },
        "meta": {
            "sovereignty": "AUTARCH-7.0.0",
            "zero_trace": true,
            "elapsed_ms": elapsed_ms,
            "status": "READY"
        }
    });

    println!("{}", serde_json::to_string_pretty(&spec).expect("JSON serialization"));
}

fn cmd_status() {
    let engine = BurstEngine::new();
    let spec = json!({
        "current_burst": engine.current().map(|b| json!({
            "task": b.task,
            "namespace": b.namespace,
            "duration_minutes": b.duration_minutes,
        })),
        "history_count": engine.history_count(),
        "zero_trace": true,
    });
    println!("{}", serde_json::to_string_pretty(&spec).expect("JSON serialization"));
}

fn cmd_throttle() {
    let t = BurstThrottler::new();
    let spec = json!({
        "throttler": {
            "limit_per_window": t.limit(),
            "remaining_this_window": t.remaining(),
            "window_seconds": 1,
            "zero_trace": true,
        }
    });
    println!("{}", serde_json::to_string_pretty(&spec).expect("JSON serialization"));
}

fn collect_dir_hints(path: &PathBuf) -> Vec<String> {
    let mut hints = Vec::new();
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten().take(30) {
            if let Some(name) = entry.file_name().to_str().map(|s| s.to_owned()) {
                hints.push(name);
            }
        }
    }
    hints
}

fn collect_file_hints(path: &PathBuf) -> Vec<String> {
    // Read first 30 words as context — never writes to disk
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .split_whitespace()
        .take(30)
        .map(|w| w.to_owned())
        .collect()
}
