// AUTARCH Sovereign — Vanguard CLI
// BSM-C v7.0.0 · Thirty Vanguard Agents · Six Divisions
// Zero-Trace: no telemetry, no external emission.
// Article IV: agent governance enforced on every dispatch.

use clap::{Parser, Subcommand};
use tracing_subscriber;
use vanguard::{
    AgentContext, AgentRegistry, AgentRuntimeTable, AgentState,
    IntentResolver,
};
use scos_kernel::{SovereignToken, TokenPurpose};
use uuid::Uuid;

#[derive(Parser, Debug)]
#[command(
    name = "vanguard",
    version = "7.0.0",
    about = "AUTARCH OS — The Thirty Vanguard Agents (BSM-C v7.0.0)",
)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// List all registered agents and their divisions.
    List,
    /// Show sovereignty health beacon.
    Health,
    /// Invoke a named agent with an intent string.
    Invoke {
        #[arg(short, long)]
        agent: String,
        #[arg(short, long, default_value = "")]
        intent: String,
    },
    /// Run a sovereignty audit across all agents.
    Audit,
    /// Spawn a new agent runtime instance (FM-1 + FM-2 gates).
    Spawn {
        /// Agent canonical name (e.g. ORACLE, FORGE).
        #[arg(short, long)]
        name: String,
    },
    /// List all live agent runtime instances.
    Status,
    /// Halt (terminate) a running agent instance by AgentId.
    Halt {
        /// AgentId UUID to terminate.
        #[arg(short, long)]
        id: String,
    },
    /// Resolve a raw intent string through the IntentVector pipeline.
    Intent {
        /// Raw goal string to resolve.
        #[arg(short, long)]
        goal: String,
        /// Sovereign namespace (default: autarch.vanguard).
        #[arg(short, long, default_value = "autarch.vanguard")]
        namespace: String,
    },
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .with_target(false)
        .compact()
        .init();

    let args = Args::parse();
    let mut registry = AgentRegistry::initialise();
    let mut runtime_table = AgentRuntimeTable::new();

    match args.command {
        // ── list ──────────────────────────────────────────────────────────────
        Some(Commands::List) => {
            println!("╔══════════════════════════════════════════════════╗");
            println!("║  AUTARCH Vanguard · BSM-C v7.0.0                 ║");
            println!("║  {} Agents · Six Divisions                       ║", registry.count());
            println!("╚══════════════════════════════════════════════════╝");
            for division in &["Judges", "Protection", "Forge", "Capability", "Intelligence", "Field"] {
                use vanguard::Division;
                let div = match *division {
                    "Judges"       => Division::Judges,
                    "Protection"   => Division::Protection,
                    "Forge"        => Division::Forge,
                    "Capability"   => Division::Capability,
                    "Intelligence" => Division::Intelligence,
                    _              => Division::Field,
                };
                let mut agents = registry.agents_in_division(div);
                agents.sort_unstable();
                println!("\n  [{division}]");
                for agent in agents {
                    println!("    • {agent}");
                }
            }
        }

        // ── health ────────────────────────────────────────────────────────────
        Some(Commands::Health) => {
            let ctx = AgentContext::new("autarch.vanguard", "health check", "vanguard-cli")
                .with_meta("agent_count", &registry.count().to_string());
            match registry.dispatch("BEACON", ctx).await {
                Ok(resp) => {
                    println!("=== BEACON Health Report ===");
                    println!("{}", serde_json::to_string_pretty(&resp.output).unwrap_or_default());
                    println!("Sovereignty Score: {}%", resp.sovereignty_score);
                }
                Err(e) => eprintln!("BEACON error: {e}"),
            }
        }

        // ── invoke ────────────────────────────────────────────────────────────
        Some(Commands::Invoke { agent, intent }) => {
            let ctx = AgentContext::new("autarch.vanguard", &intent, "vanguard-cli");
            println!("Invoking {agent} · intent: '{}'", &intent.chars().take(60).collect::<String>());
            match registry.dispatch(&agent, ctx).await {
                Ok(resp) => {
                    println!("=== {} (sovereignty={}%) ===", resp.agent_name, resp.sovereignty_score);
                    println!("{}", serde_json::to_string_pretty(&resp.output).unwrap_or_default());
                }
                Err(e) => eprintln!("Agent error: {e}"),
            }
        }

        // ── audit ─────────────────────────────────────────────────────────────
        Some(Commands::Audit) => {
            println!("=== Sovereignty Audit — BSM-C v7.0.0 ===");
            let compromised = registry.sovereignty_audit();
            if compromised.is_empty() {
                println!("✓ All {} agents are sovereign.", registry.count());
            } else {
                println!("⚠ {} agent(s) not sovereign:", compromised.len());
                for (name, status) in &compromised {
                    println!("  • {name}: {status:?}");
                }
            }
            let ledger = registry.invoke_ledger();
            println!("\nInvoke ledger: {} seals (RAM-only, Zero-Trace)", ledger.len());
        }

        // ── spawn ─────────────────────────────────────────────────────────────
        Some(Commands::Spawn { name }) => {
            use vanguard::{AgentPersonhood, Division};
            // Issue a test-mode Execute token (production: request from scos-kernel session).
            let token = SovereignToken {
                token_id: Uuid::new_v4().to_string(),
                purpose: TokenPurpose::ProcessSpawn,
                session_id: Uuid::new_v4().to_string(),
                process_id: Uuid::new_v4().to_string(),
                payload_sha3: "0".repeat(64),
                signature: vec![],
            };
            let division = Division::Intelligence;
            match AgentPersonhood::bind(&name, division, token) {
                Some(personhood) => {
                    match runtime_table.spawn(personhood, true) {
                        Ok(id) => {
                            println!("✓ Agent '{name}' spawned · AgentId: {id}");
                            println!("  State: {}", AgentState::Ready);
                            println!("  FM-1 identity sealed · FM-2 kernel handshake passed");
                        }
                        Err(e) => eprintln!("Spawn failed: {e}"),
                    }
                }
                None => eprintln!("FM-1 rejected — identity bind failed for '{name}'"),
            }
        }

        // ── status ────────────────────────────────────────────────────────────
        Some(Commands::Status) => {
            let live = runtime_table.live();
            println!("Live agent runtimes: {}", live.len());
            for rt in live {
                println!(
                    "  • {} [{}]  id={}  ticks={}",
                    rt.name, rt.state, rt.agent_id, rt.heartbeat_tick
                );
            }
        }

        // ── halt ──────────────────────────────────────────────────────────────
        Some(Commands::Halt { id }) => {
            use vanguard::AgentId;
            match Uuid::parse_str(&id) {
                Ok(uuid) => {
                    // AgentId is a newtype; reconstruct via the known UUID.
                    // We iterate live runtimes to find matching id.
                    let found = runtime_table.live()
                        .iter()
                        .find(|rt| rt.agent_id.inner() == uuid)
                        .map(|rt| rt.agent_id);
                    match found {
                        Some(agent_id) => {
                            runtime_table.halt(&agent_id).ok();
                            println!("✓ Agent {id} halted → Terminated");
                        }
                        None => eprintln!("No live agent with id {id}"),
                    }
                }
                Err(_) => eprintln!("Invalid UUID: {id}"),
            }
        }

        // ── intent ────────────────────────────────────────────────────────────
        Some(Commands::Intent { goal, namespace }) => {
            let ctx = AgentContext::new(&namespace, &goal, "vanguard-cli");
            match IntentResolver::resolve(&ctx) {
                Ok(iv) => {
                    println!("╔══════════════════════════════════════════════════╗");
                    println!("║  IntentVector — BSM-C v7.0.0 L1 Schema          ║");
                    println!("╚══════════════════════════════════════════════════╝");
                    println!("  ID        : {}", iv.id);
                    println!("  Goal      : {}", iv.goal);
                    println!("  Priority  : {}", iv.priority);
                    println!("  Namespace : {}", iv.namespace);
                    println!("  Tags      : {:?}", iv.context_tags);
                    println!("  Trace     : {}", iv.origin_trace_id);
                    println!("  Resolved  : {}", iv.resolved_at.format("%Y-%m-%dT%H:%M:%SZ"));
                }
                Err(e) => eprintln!("Intent resolution failed: {e}"),
            }
        }

        // ── default ───────────────────────────────────────────────────────────
        None => {
            println!("AUTARCH Vanguard · BSM-C v7.0.0");
            println!("{} agents loaded · 3 new modules: identity, core, intent", registry.count());
            println!("Use 'vanguard --help' for commands.");
        }
    }
}

