// BSM-C Sovereign Key Generator
// BSM-C Marker: bsm_c.generate_key()
//
// Generates a 256-bit sovereign master key, stores it inside a Krypt.DB
// encrypted vault at the requested path, and emits a BSM-CODE provenance
// marker so the key is tracked in the Source Attribution Ledger.
//
// Encryption chain (BSM-C 6.13 — SovereigntyPoints 6.13.1, 6.13.3, 6.13.14):
//   OsRng → 32-byte raw key
//   └─► Argon2id KDF (passphrase → 32-byte wrapping key)
//       └─► AES-256-GCM encrypt(raw_key)
//           └─► Krypt.DB SQLite store at <output>
//               └─► SHA-3-256 fingerprint → BSM-CODE marker emitted (NIST FIPS 202)
//
// Zero-Trace: raw key is zeroized from RAM immediately after storage.
// Article II: no plaintext key material is written to disk or logs.

use anyhow::{Context, Result};
use rand::RngCore;
use std::path::Path;
use zeroize::Zeroize;

/// Configuration for a `generate-key` invocation.
pub struct GenerateKeyConfig<'a> {
    /// Destination file (e.g. `krypt.db`).
    pub output: &'a str,
    /// Encryption algorithm label (must be `"aes-256-gcm"`).
    pub encryption: &'a str,
    /// Passphrase used to derive the wrapping key via Argon2id.
    pub password: &'a [u8],
    /// Optional human-readable label stored with the key entry.
    pub label: Option<&'a str>,
}

/// Result returned to the caller / printed to stdout.
pub struct GenerateKeyResult {
    /// `BSM-CODE:krypt:generate-key:<sha3-hex>` marker.
    pub bsm_code_marker: String,
    /// SHA-3-256 hex fingerprint of the raw key (safe to display / log — NIST FIPS 202).
    pub key_fingerprint: String,
    /// Encryption algorithm used.
    pub encryption: String,
    /// Absolute path where the vault was written.
    pub vault_path: String,
}

/// Run the sovereign key generation pipeline.
pub async fn generate_key(cfg: GenerateKeyConfig<'_>) -> Result<GenerateKeyResult> {
    // ── Validate algorithm ────────────────────────────────────────────────
    if cfg.encryption.to_lowercase() != "aes-256-gcm" {
        anyhow::bail!(
            "Unsupported encryption algorithm '{}'. \
             Only 'aes-256-gcm' is permitted under BSM-C 6.13 (SovereigntyPoint 6.13.1).",
            cfg.encryption
        );
    }

    // ── Generate 32-byte sovereign key via OsRng ──────────────────────────
    // SovereigntyPoint 6.13.1: Snowflake Injection — every key is unique.
    let mut raw_key = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut raw_key);

    // ── SHA-3-256 fingerprint (safe to publish — does not reveal key material) ─
    // SovereigntyPoint 6.13.14: SHA-3 Attestation (BSM-C v7.0.0 — NIST FIPS 202).
    use sha3::{Sha3_256, Digest};
    let fingerprint_hex = hex::encode(Sha3_256::digest(&raw_key));

    // ── BSM-CODE provenance marker ────────────────────────────────────────
    let bsm_marker = format!("BSM-CODE:krypt:generate-key:{fingerprint_hex}");

    // ── Determine vault path ──────────────────────────────────────────────
    let vault_path = Path::new(cfg.output)
        .canonicalize()
        .unwrap_or_else(|_| std::path::PathBuf::from(cfg.output))
        .to_string_lossy()
        .to_string();

    // ── Initialise Krypt.DB and store encrypted key ───────────────────────
    // KryptDb::init derives an Argon2id wrapping key from the passphrase and
    // opens (or creates) the SQLite vault at the given path.
    let mut db = krypt_db::KryptDb::init(cfg.password, Some(cfg.output))
        .await
        .with_context(|| format!("Failed to open Krypt.DB at '{}'", cfg.output))?;

    // Store raw key under a well-known sovereign key entry name.
    let entry_name = cfg.label.unwrap_or("sovereign.master_key");
    db.set(entry_name, &raw_key)
        .await
        .with_context(|| "Failed to write encrypted key to Krypt.DB")?;

    // Also store the BSM provenance marker so the vault is self-describing.
    db.set("bsm.provenance_marker", bsm_marker.as_bytes())
        .await
        .with_context(|| "Failed to write BSM provenance marker")?;

    // Also store the fingerprint (public — safe to persist).
    db.set("bsm.key_fingerprint", fingerprint_hex.as_bytes())
        .await
        .with_context(|| "Failed to write key fingerprint")?;

    // ── Zero-Trace: wipe raw key from RAM before returning ────────────────
    // Article II: no key material survives beyond this point.
    raw_key.zeroize();

    // Terminate session — wipes RAM-resident cipher key.
    db.terminate();

    Ok(GenerateKeyResult {
        bsm_code_marker: bsm_marker,
        key_fingerprint: fingerprint_hex,
        encryption: cfg.encryption.to_string(),
        vault_path,
    })
}
