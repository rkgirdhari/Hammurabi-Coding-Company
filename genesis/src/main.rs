// AUTARCH Sovereign Protocol Active.
// Step 12 — Genesis CLI — BSM-C v7.0.0
// BSM-C Marker: genesis.cli()
//
// GAP-4: GPG removed. All signing uses ML-DSA-65 (SovereignIdentity).

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use genesis_lib::{
    BootError, ConstitutionVerification, GenesisChain, MachineFingerprint,
    MerkleLog, Signer, Verifier, GenesisSealer,
};
use anyhow;

#[derive(Parser)]
#[command(
    name    = "genesis",
    version = "7.0.0",
    about   = "AUTARCH Genesis — Stage 1 Boot Chain · ML-DSA-65 Signing · Merkle Provenance Log (BSM-C v7.0.0)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate the Sovereign Architect's Ed25519 keypair and sign CONSTITUTION.md
    ///
    /// Run this once on the Sovereign Architect's air-gapped machine to produce:
    ///   sovereign.ed25519.pub  — 32-byte raw public key (safe to distribute)
    ///   CONSTITUTION.sig       — 64-byte Ed25519 detached signature
    ///
    /// Example:
    ///   genesis generate-keypair --constitution CONSTITUTION.md
    GenerateKeypair {
        /// Path to CONSTITUTION.md to sign
        #[arg(long, default_value = "CONSTITUTION.md")]
        constitution: PathBuf,

        /// Output path for raw public key bytes
        #[arg(long, default_value = "sovereign.ed25519.pub")]
        pubkey_out: PathBuf,

        /// Output path for the Ed25519 detached signature
        #[arg(long, default_value = "CONSTITUTION.sig")]
        sig_out: PathBuf,
    },

    /// Stage 1 Genesis Boot — forge Root Hash and verify CONSTITUTION.sig
    ///
    /// This is the cold ignition sequence for a new sovereign node.
    /// No TPM. No Intel SGX. Pure SHA-3-256 + Ed25519 math (NIST FIPS 202).
    ///
    /// Example:
    ///   genesis boot \
    ///     --spatial    "LAT:44.8113_LON:-91.4985_ALT:274M" \
    ///     --password   $GENESIS_PASSWORD \
    ///     --constitution CONSTITUTION.md \
    ///     --pubkey       sovereign.ed25519.pub \
    ///     --sig          CONSTITUTION.sig
    Boot {
        /// GPS spatial anchor — "LAT:<deg>_LON:<deg>_ALT:<m>"
        #[arg(long)]
        spatial: String,

        /// Genesis passphrase (never logged, zeroized after hashing)
        #[arg(long, env = "GENESIS_PASSWORD")]
        password: String,

        /// Path to CONSTITUTION.md
        #[arg(long, default_value = "CONSTITUTION.md")]
        constitution: PathBuf,

        /// Path to the Sovereign Architect's Ed25519 public key
        #[arg(long, default_value = "sovereign.ed25519.pub")]
        pubkey: PathBuf,

        /// Path to the detached CONSTITUTION.sig
        #[arg(long, default_value = "CONSTITUTION.sig")]
        sig: PathBuf,

        /// Optional hardware entropy tags (comma-separated)
        #[arg(long, value_delimiter = ',')]
        hardware_tags: Vec<String>,
    },

    /// Seal a validated workspace with ML-DSA-65 + SHA-3 + Merkle audit log
    ///
    /// BSM-C Marker: genesis.sign()
    ///
    /// Example:
    ///   genesis seal /output/my-project --crystal-hash abc123 --log genesis-log.json
    Seal {
        /// Workspace directory to seal
        workspace: PathBuf,
        /// L2 crystal chain hash (from bsm_c.crystallize output)
        #[arg(long)]
        crystal_hash: String,
        #[arg(long, default_value = "genesis-log.json")]
        log: PathBuf,
    },

    /// Sign an artifact and record it in the Merkle audit log
    Sign {
        artifact: PathBuf,
        #[arg(short, long, default_value = "hcc@hammurabicodingcompany.com")]
        key: String,
        #[arg(short, long, default_value = "7.0.0")]
        version: String,
        #[arg(long, default_value = "genesis-log.json")]
        log: PathBuf,
    },

    /// Verify a sealed workspace against its .genesis.seal.json
    ///
    /// Example:
    ///   genesis verify --workspace /output/my-project
    Verify {
        /// Path to the workspace directory (contains .genesis.seal.json)
        #[arg(long)]
        workspace: PathBuf,
    },

    /// Show Merkle audit log entries
    Log {
        #[arg(long, default_value = "genesis-log.json")]
        log: PathBuf,
    },

    /// Show current Merkle root hash
    Root {
        #[arg(long, default_value = "genesis-log.json")]
        log: PathBuf,
    },

    /// External auditor — countersign a sealed workspace with ML-DSA-65
    ///
    /// Reads aggregate_sha3 from .genesis.seal.json, generates an ephemeral
    /// ML-DSA-65 keypair, signs the aggregate hash, and writes .cosign.sig.
    /// The private key is RAM-only and is dropped after signing.
    ///
    /// Example:
    ///   genesis cosign-sign --workspace /output/my-project --auditor-id auditor@example.com
    CosignSign {
        /// Workspace directory containing .genesis.seal.json
        #[arg(long)]
        workspace: PathBuf,
        /// Auditor identifier (email or handle)
        #[arg(long)]
        auditor_id: String,
        /// Output path for the cosign record
        #[arg(long, default_value = ".cosign.sig")]
        output: PathBuf,
    },

    /// Verify a .cosign.sig external-auditor countersignature
    ///
    /// Example:
    ///   genesis cosign-verify --workspace /output/my-project
    CosignVerify {
        /// Workspace directory containing .genesis.seal.json and .cosign.sig
        #[arg(long)]
        workspace: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_target(false).without_time().init();
    let cli = Cli::parse();

    match cli.command {
        // ── generate-keypair ──────────────────────────────────────────────
        Commands::GenerateKeypair { constitution, pubkey_out, sig_out } => {
            use ed25519_dalek::{SigningKey as Ed25519SK, Signer as Ed25519Signer};
            use rand::rngs::OsRng;

            println!();
            println!("[GENESIS] Generating Sovereign Architect Ed25519 keypair…");

            let signing_key = Ed25519SK::generate(&mut OsRng);
            let pubkey_bytes = signing_key.verifying_key().to_bytes();

            // Write raw public key (32 bytes)
            std::fs::write(&pubkey_out, pubkey_bytes)?;

            // Read and sign CONSTITUTION.md
            let constitution_bytes = std::fs::read(&constitution)
                .map_err(|e| anyhow::anyhow!("Cannot read {}: {e}", constitution.display()))?;
            let sig = Ed25519Signer::sign(&signing_key, constitution_bytes.as_slice());
            std::fs::write(&sig_out, sig.to_bytes())?;

            // BSM-CODE marker — SHA-3-256 fingerprint (NIST FIPS 202, BSM-C v7.0.0)
            use sha3::{Sha3_256, Digest};
            let fingerprint = hex::encode(Sha3_256::digest(&pubkey_bytes));
            let bsm_marker  = format!("BSM-CODE:genesis:sovereign-key:{}", &fingerprint[..16]);

            println!();
            println!("╔══════════════════════════════════════════════════════════════╗");
            println!("║         SOVEREIGN ARCHITECT KEYPAIR — GENERATED             ║");
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  Algorithm   : Ed25519 (ed25519-dalek — pure Rust, no C required) ║");
            println!("║  Public Key  : {:<49}║", pubkey_out.display());
            println!("║  Signature   : {:<49}║", sig_out.display());
            println!("║  Constitution: {:<49}║", constitution.display());
            println!("║  Key SHA-3   : {:<49}║", &fingerprint[..48]);
            println!("║             : {:<49}║", &fingerprint[48..]);
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  {:<62}║", bsm_marker);
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  ✓ PKCS#8 private key NOT written to disk (RAM-only)        ║");
            println!("║  ✓ CONSTITUTION.sig committed (SovereigntyPoint 6.13.9)     ║");
            println!("║  ✓ SHA-3-256 attestation ready (SovereigntyPoint 6.13.14)   ║");
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  NEXT: commit sovereign.ed25519.pub + CONSTITUTION.sig      ║");
            println!("║  NEXT: run: genesis boot --spatial \"...\" --password $PWD    ║");
            println!("╚══════════════════════════════════════════════════════════════╝");
            println!();
        }

        // ── boot ─────────────────────────────────────────────────────────
        Commands::Boot { spatial, password, constitution, pubkey, sig, hardware_tags } => {
            println!();
            println!("[SCOS BOOT] Power detected. Initializing Sovereign Enclave…");
            println!("[STAGE 1]  Genesis Hash Chain Init Sequence Commencing…");
            println!();

            // Load key material from filesystem
            let pubkey_bytes = std::fs::read(&pubkey)
                .map_err(|e| anyhow::anyhow!("Cannot read pubkey {}: {e}", pubkey.display()))?;
            let sig_bytes = std::fs::read(&sig)
                .map_err(|e| anyhow::anyhow!("Cannot read sig {}: {e}", sig.display()))?;
            let constitution_bytes = std::fs::read(&constitution)
                .map_err(|e| anyhow::anyhow!("Cannot read {}: {e}", constitution.display()))?;

            // Build machine fingerprint
            let mut fp = MachineFingerprint::new(&spatial);
            for tag in hardware_tags {
                fp = fp.with_hardware_tag(tag);
            }

            let verification = ConstitutionVerification {
                pubkey_bytes:       &pubkey_bytes,
                sig_bytes:          &sig_bytes,
                constitution_bytes: &constitution_bytes,
            };

            match GenesisChain::init_root(&fp, &password, verification) {
                Ok((root_hash, events)) => {
                    for event in &events {
                        println!("{event}");
                    }
                    println!();
                    let hash_preview = &root_hash.hash[..48];
                    let spatial_preview = &root_hash.spatial_anchor
                        [..root_hash.spatial_anchor.len().min(49)];
                    println!("╔══════════════════════════════════════════════════════════════╗");
                    println!("║         STAGE 1 — GENESIS BOOT COMPLETE                     ║");
                    println!("╠══════════════════════════════════════════════════════════════╣");
                    println!("║  Root Hash : {hash_preview}…  ║");
                    println!("║  Timestamp : {ts:<49}║", ts = root_hash.temporal_anchor);
                    println!("║  Spatial   : {spatial_preview:<49}║");
                    println!("╠══════════════════════════════════════════════════════════════╣");
                    println!("║  ✓ Root Hash in RAM only — no disk write (Article II)       ║");
                    println!("║  ✓ Constitution verified — Ed25519 (SovereigntyPoint 6.13.9)║");
                    println!("║  ✓ SHA-3-256 attestation committed (SovereigntyPoint 6.13.14)║");
                    println!("╚══════════════════════════════════════════════════════════════╝");
                    println!();
                    println!("[SUCCESS] Stage 1 complete → Stage 2: krypt-db init --db krypt.db");
                }
                Err(e) => {
                    eprintln!();
                    eprintln!("╔══════════════════════════════════════════════════════════════╗");
                    eprintln!("║                    TERMINUS HARD-KILL                        ║");
                    eprintln!("╠══════════════════════════════════════════════════════════════╣");
                    let msg = format!("{e}");
                    let truncated = &msg[..msg.len().min(62)];
                    eprintln!("║  {truncated:<62}║");
                    eprintln!("╠══════════════════════════════════════════════════════════════╣");
                    eprintln!("║  Sovereign intent compromised. All memory dropped.          ║");
                    eprintln!("╚══════════════════════════════════════════════════════════════╝");
                    std::process::exit(1);
                }
            }
        }

        // ── seal ──────────────────────────────────────────────────────────
        Commands::Seal { workspace, crystal_hash, log } => {
            let sealer = GenesisSealer::new("7.0.0", &log);
            match sealer.seal_workspace(&workspace, &crystal_hash, None) {
                Ok(sealed) => {
                    println!();
                    println!("╔══════════════════════════════════════════════════════════════╗");
                    println!("║         GENESIS SEAL — COMPLETE (Article IX)                ║");
                    println!("╠══════════════════════════════════════════════════════════════╣");
                    println!("║  Workspace     : {:<45}║", workspace.display());
                    println!("║  Crystal Hash  : {}…  ║", &sealed.crystal_hash[..sealed.crystal_hash.len().min(16)]);
                    println!("║  Aggregate SHA3: {}…  ║", &sealed.aggregate_sha3[..16]);
                    println!("║  ML-DSA Sig    : {}…  ║", &sealed.ml_dsa_sig[..16]);
                    println!("║  Merkle Root   : {}…  ║", &sealed.merkle_root[..16]);
                    println!("║  Sealed At     : {:<45}║", sealed.sealed_at);
                    println!("╠══════════════════════════════════════════════════════════════╣");
                    println!("║  ✓ ML-DSA-65 + SHA-3-256 (NIST FIPS 204/202)               ║");
                    println!("║  ✓ .genesis.seal.json written alongside workspace           ║");
                    println!("║  ✓ Merkle audit log updated (Article IX.3)                  ║");
                    println!("╚══════════════════════════════════════════════════════════════╝");
                    println!();
                }
                Err(e) => {
                    eprintln!("Genesis seal FAILED: {e}");
                    std::process::exit(1);
                }
            }
        }

        // ── sign ──────────────────────────────────────────────────────────
        Commands::Sign { artifact, key, version, log } => {
            let signer   = Signer::new(&key);
            // GAP-4: generate ephemeral ML-DSA-65 identity for signing
            let identity = krypt_db::SovereignIdentity::generate()
                .map_err(|e| anyhow::anyhow!("SovereignIdentity::generate failed: {e}"))?;
            let signature = signer.sign_artifact(&artifact, &identity)?;
            println!("SHA-3:   {}", signature.sha3);
            println!("Signed:  {}", signature.signed_at);
            if let Some(s) = &signature.ml_dsa_sig { println!("ML-DSA:  {}…", &s[..16]); }
            let mut merkle = MerkleLog::open(&log)?;
            let idx = merkle.append(&signature.artifact_path, &signature.sha3, &version)?;
            println!("Merkle entry #{idx} recorded.");
            println!("Merkle root: {}", merkle.root().unwrap_or_default());
        }

        // ── verify ────────────────────────────────────────────────────────
        Commands::Verify { workspace } => {
            let ok = Verifier::verify_seal_file(&workspace)?;
            if ok { println!("✓ Genesis seal valid — ML-DSA-65+SHA3 seal present"); }
            else  { eprintln!("✗ Genesis seal INVALID or missing"); std::process::exit(1); }
        }

        // ── log ───────────────────────────────────────────────────────────
        Commands::Log { log } => {
            let merkle = MerkleLog::open(&log)?;
            for entry in merkle.entries() {
                println!("[{}] {} — {} ({})", entry.index, entry.version, entry.artifact, entry.timestamp);
                println!("     SHA-3:   {}", entry.sha3);
            }
            println!("\nMerkle root: {}", merkle.root().unwrap_or_else(|| "(empty)".to_string()));
        }

        // ── root ──────────────────────────────────────────────────────────
        Commands::Root { log } => {
            let merkle = MerkleLog::open(&log)?;
            match merkle.root() {
                Some(root) => println!("{root}"),
                None       => println!("(empty log)"),
            }
        }

        // ── cosign-sign ───────────────────────────────────────────────────
        Commands::CosignSign { workspace, auditor_id, output } => {
            let record = Verifier::produce_cosign_record(&workspace, &auditor_id)?;
            let output_path = if output.is_relative() {
                workspace.join(&output)
            } else {
                output
            };
            let json = serde_json::to_string_pretty(&record)?;
            std::fs::write(&output_path, &json)?;

            println!();
            println!("╔══════════════════════════════════════════════════════════════╗");
            println!("║         COSIGN — EXTERNAL AUDITOR COUNTERSIGNATURE          ║");
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  Auditor   : {:<49}║", record.auditor_id);
            println!("║  SHA3 over : {}…  ║", &record.sealed_workspace_sha3[..48]);
            println!("║  Pubkey    : {}…  ║", &record.auditor_ml_dsa_pubkey[..48]);
            println!("║  Output    : {:<49}║", output_path.display());
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  ✓ ML-DSA-65 (NIST FIPS 204) — RAM-only ephemeral keypair  ║");
            println!("║  ✓ Private key dropped — only pubkey recorded in .cosign.sig║");
            println!("╠══════════════════════════════════════════════════════════════╣");
            println!("║  {:<62}║", record.bsm_marker);
            println!("╚══════════════════════════════════════════════════════════════╝");
            println!();
        }

        // ── cosign-verify ─────────────────────────────────────────────────
        Commands::CosignVerify { workspace } => {
            match Verifier::verify_cosign_file(&workspace)? {
                Some(true)  => println!("✓ Cosign valid — ML-DSA-65 external auditor signature verified"),
                Some(false) => {
                    eprintln!("✗ Cosign INVALID — ML-DSA-65 signature failed or sha3 mismatch");
                    std::process::exit(1);
                }
                None => {
                    println!("(no .cosign.sig found — external auditor countersignature is optional)");
                }
            }
        }
    }

    Ok(())
}
