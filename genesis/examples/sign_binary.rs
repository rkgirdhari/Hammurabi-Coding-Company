// Genesis Engine — sign_binary example
//
// Demonstrates the complete Genesis pipeline:
//   1. Hash artifact (SHA-3-256 / GAP-16)
//   2. Sign with ML-DSA-65 (RAM-only, no GPG / GAP-4)
//   3. Append to Merkle audit log
//   4. Build BuildManifest + ProvenanceBundle
//   5. Write .provenance.json alongside artifact
//
// Usage:
//   cargo run --example sign_binary -p genesis -- [/path/to/artifact]
//
// If no artifact path is given, a temp demo artifact is created.
//
// Article IX.1 — every release artifact shall be cryptographically signed.

use genesis_lib::{Signer, MerkleLog, BuildManifest, ProvenanceBundle};
use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_target(false).init();

    // ── CLI arguments ─────────────────────────────────────────────────────────
    let args: Vec<String> = std::env::args().collect();
    let artifact_path = args.get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let p = std::env::temp_dir().join("genesis_demo_artifact.bin");
            std::fs::write(&p, b"AUTARCH Sovereign Build -- Demo Artifact v7.0.0").unwrap();
            tracing::info!("Demo mode: created temp artifact at {}", p.display());
            p
        });

    let key_id = args.get(2)
        .cloned()
        .unwrap_or_else(|| "hcc@hammurabicodingcompany.com".to_string());

    let log_path = std::env::temp_dir().join("genesis-log.json");

    // ── Step 1-2: Hash + Sign ─────────────────────────────────────────────────
    println!("[ Genesis ] Processing artifact: {}", artifact_path.display());

    let signer = Signer::new(&key_id);

    // Generate a demo identity for signing (ML-DSA-65, RAM-only).
    let identity = krypt_db::SovereignIdentity::generate()
        .map_err(|e| anyhow::anyhow!("Identity generation failed: {e:?}"))?;

    let signature = signer.sign_artifact(&artifact_path, &identity)?;

    println!("  SHA-3-256: {}", signature.sha3);
    println!("  Signed at: {}", signature.signed_at);
    println!("  Signer   : {}", signature.signer);
    match &signature.ml_dsa_sig {
        Some(sig) => println!("  ML-DSA-65: {}…", &sig[..16]),
        None      => println!("  ML-DSA-65: (unavailable)"),
    }

    // ── Step 3: Merkle audit log ──────────────────────────────────────────────
    let mut merkle = MerkleLog::open(&log_path)?;
    let idx = merkle.append(
        &signature.artifact_path,
        &signature.sha3,
        "7.0.0",
    )?;

    println!("  Merkle   : entry #{idx} appended");
    println!("  Root     : {}", merkle.root().unwrap_or_default());

    // ── Step 4: BuildManifest ─────────────────────────────────────────────────
    let manifest = BuildManifest::new(
        vec![
            "origami-fe".to_string(),
            "accordion-be".to_string(),
            "krypt-db".to_string(),
        ],
        merkle.root().unwrap_or_default(),
        "7.0.0",
        "R.K. Girdhari, Hammurabi Coding Company",
    );

    println!("\n[ Manifest ]");
    println!("  Build ID : {}", manifest.build_id);
    println!("  Date UTC : {}", manifest.date_utc);
    println!("  Sig file : {}", manifest.ml_dsa_sig_filename);

    // ── Step 5: ProvenanceBundle ──────────────────────────────────────────────
    let mut bundle = ProvenanceBundle::new(manifest, &signature.sha3);
    if let Some(sig_hex) = &signature.ml_dsa_sig {
        bundle = bundle.with_ml_dsa_signature(sig_hex.clone());
    }

    bundle.write_alongside(&artifact_path)?;
    println!("\n[ Genesis ] Provenance sealed. Artifact is sovereign.");

    Ok(())
}

