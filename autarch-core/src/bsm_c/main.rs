// BSM-C Compiler CLI — AUTARCH OS v7.0.0
// BSM-C Marker: bsm_c.cli()
//
// Entry point for the `bsm-c` binary.
// All subcommands enforce Zero-Trace (Article II): no plaintext secrets
// are written to disk or emitted on stdout.

mod generate_key;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name    = "bsm-c",
    version = "7.0.0",
    about   = "BSM-C Sovereign Compiler — AUTARCH OS v7.0.0"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a BSM-C intent file (L0 → L4)
    Compile {
        /// Path to .bs / .bsm intent file
        input: String,
        /// Output file path (default: stdout)
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Generate a sovereign AES-256-GCM master key and store it in a Krypt.DB vault
    ///
    /// Example:
    ///   bsm-c generate-key --output krypt.db --encryption aes-256-gcm --password <passphrase>
    ///
    /// The raw key is zeroized from RAM immediately after storage (Article II).
    /// A BSM-CODE provenance marker is emitted to stdout for the Audit Ledger.
    GenerateKey {
        /// Destination Krypt.DB vault file (e.g. krypt.db)
        #[arg(long)]
        output: String,

        /// Encryption algorithm — only "aes-256-gcm" accepted (BSM-C 6.13)
        #[arg(long, default_value = "aes-256-gcm")]
        encryption: String,

        /// Passphrase used to derive the Argon2id wrapping key.
        /// Keep this secret — it is the only way to unlock the vault.
        #[arg(long, env = "BSMC_KEY_PASSWORD")]
        password: String,

        /// Optional label for the key entry inside the vault
        /// (default: "sovereign.master_key")
        #[arg(long)]
        label: Option<String>,
    },

    /// List all registered BSM-C namespaces
    Namespaces,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .without_time()
        .init();

    let cli = Cli::parse();

    match cli.command {
        // ── compile ───────────────────────────────────────────────────────
        Commands::Compile { input, output } => {
            let source = std::fs::read_to_string(&input)
                .map_err(|e| anyhow::anyhow!("Cannot read '{input}': {e}"))?;

            let mut compiler = autarch_core::BsmCCompiler::new_rust();

            let result = compiler.compile(&source)?;

            println!("// {}", result.bsm_code_marker);
            match output {
                Some(path) => std::fs::write(&path, &result.source)
                    .map_err(|e| anyhow::anyhow!("Cannot write '{path}': {e}"))?,
                None => print!("{}", result.source),
            }
        }

        // ── generate-key ──────────────────────────────────────────────────
        Commands::GenerateKey { output, encryption, password, label } => {
            let cfg = generate_key::GenerateKeyConfig {
                output:     &output,
                encryption: &encryption,
                password:   password.as_bytes(),
                label:      label.as_deref(),
            };

            let result = generate_key::generate_key(cfg).await?;

            println!();
            println!("╔══════════════════════════════════════════════════════════════╗");
            println!("║         BSM-C SOVEREIGN KEY GENERATION — COMPLETE           ║");
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  {:<62}║", result.bsm_code_marker);
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  Encryption : {:<49}║", result.encryption);
            println!("║  Vault      : {:<49}║", result.vault_path);
            println!("║  Fingerprint: {:<49}║", &result.key_fingerprint[..48]);
            println!("║             : {:<49}║", &result.key_fingerprint[48..]);
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  ✓ Raw key zeroized from RAM (Article II — Zero-Trace)      ║");
            println!("║  ✓ SHA-3-256 attestation committed (SovereigntyPoint 6.13.14)║");
            println!("║  ✓ Argon2id wrapping key derived (SovereigntyPoint 6.13.1)  ║");
            println!("║  ✓ Sovereign signing ready (SovereigntyPoint 6.13.3)        ║");
            println!("╚══════════════════════════════════════════════════════════════╝");
            println!();
            println!("  Add to Audit Ledger:");
            println!("  {}", result.bsm_code_marker);
            println!();
        }

        // ── namespaces ────────────────────────────────────────────────────
        Commands::Namespaces => {
            use autarch_core::nine_gates::registry::NamespaceRegistry;
            let registry = NamespaceRegistry::new();
            println!("BSM-C Living Registry — {} namespaces", registry.len());
            println!();
            let mut names: Vec<&String> = registry.names().collect();
            names.sort();
            for name in names {
                println!("  {name}");
            }
        }
    }

    Ok(())
}
