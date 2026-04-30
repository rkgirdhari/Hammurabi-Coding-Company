// AUTARCH IDE Boot — FM-1 Primary Axiom
//
// BSM-C Living Registry FM-1, p.1:
//   "sovereignty.init() runs immediately after scos.kernel.init(),
//    generates user-controlled Ed25519 and ML-DSA key pairs, then
//    blinds all host OS observation channels."
//
// Two modes:
//   DEV  — ephemeral Ed25519 keys generated at runtime; constitution
//           is self-signed. Safe for local development. Never deploy.
//   PROD — reads AUTARCH_PUBKEY (hex) and AUTARCH_SIG (hex) from env.
//           The pubkey must match the Ed25519 key that signed CONSTITUTION.md.
//
// Article I.3  — sovereignty::init() is the first function called.
// Article II   — SovereignSession is RAM-only; drop() wipes all secrets.
// Article VIII — No TPM, no HSM; trust is mathematical, not hardware.

use autarch_core::{sovereignty_init, SovereignSession, SovereignInitError};
use ed25519_dalek::{SigningKey, Signer};
use rand::rngs::OsRng;
use tracing::{error, info, warn};

// Embed the constitution at compile time — always available, never a runtime
// file read (Article II: no disk observation channels opened during boot).
const CONSTITUTION_BYTES: &[u8] = include_bytes!("../../CONSTITUTION.md");

/// **DEV MODE** — Ephemeral self-signed boot.
///
/// Generates a fresh Ed25519 keypair, signs the embedded CONSTITUTION.md,
/// then calls `sovereignty::init()`. The keypair exists only in RAM for the
/// duration of boot; it is never written to disk.
///
/// ⚠️  Do NOT use in production. The constitution signature is unverified
///     against any long-term sovereign key.
pub async fn dev_boot(
    passphrase: &str,
    spatial: &str,
) -> Result<SovereignSession, SovereignInitError> {
    warn!(
        bsm_code = "sovereignty.boot.dev",
        "DEV MODE - ephemeral Ed25519 key generated for constitution signing. \
         Set AUTARCH_PUBKEY + AUTARCH_SIG for production."
    );

    let sk = SigningKey::generate(&mut OsRng);
    let vk = sk.verifying_key();
    let sig = sk.sign(CONSTITUTION_BYTES);

    sovereignty_init(
        passphrase,
        spatial,
        CONSTITUTION_BYTES,
        vk.as_bytes(),
        &sig.to_bytes(),
        None,
    )
    .await
}

/// **PRODUCTION MODE** — Verified sovereign boot.
///
/// Reads the Sovereign Architect's Ed25519 public key and constitution
/// signature from environment variables. The genesis chain will hard-kill
/// (TERMINUS) if the signature does not match the embedded CONSTITUTION.md.
///
/// Required env vars:
///   `AUTARCH_PUBKEY` — 32-byte Ed25519 verifying key, hex-encoded (64 chars)
///   `AUTARCH_SIG`    — 64-byte Ed25519 signature of CONSTITUTION.md, hex-encoded (128 chars)
pub async fn prod_boot(
    passphrase: &str,
    spatial: &str,
) -> Result<SovereignSession, SovereignInitError> {
    let pubkey_hex = std::env::var("AUTARCH_PUBKEY").unwrap_or_default();
    let sig_hex = std::env::var("AUTARCH_SIG").unwrap_or_default();

    if pubkey_hex.is_empty() || sig_hex.is_empty() {
        error!(
            bsm_code = "sovereignty.boot.missing_keys",
            "AUTARCH_PUBKEY and AUTARCH_SIG must be set for production boot. \
             Use --dev for development."
        );
        return Err(SovereignInitError::EmptyPassphrase); // closest sentinel error
    }

    let pubkey_bytes = hex::decode(&pubkey_hex).unwrap_or_default();
    let sig_bytes = hex::decode(&sig_hex).unwrap_or_default();

    info!(
        bsm_code = "sovereignty.boot.prod",
        pubkey_prefix = &pubkey_hex[..8.min(pubkey_hex.len())],
        "PROD MODE - verifying constitution against sovereign key"
    );

    sovereignty_init(
        passphrase,
        spatial,
        CONSTITUTION_BYTES,
        &pubkey_bytes,
        &sig_bytes,
        None,
    )
    .await
}

/// Print the boot result banner to stdout.
pub fn print_boot_banner(session: &SovereignSession) {
    println!("==============================================================");
    println!("AUTARCH Sovereign Boot - FM-1 Primary Axiom");
    println!("--------------------------------------------------------------");
    println!("sovereignty::init()        OK   Article I.3");
    println!("GenesisChain::init_root()  OK   Article IX");
    println!("SovereignIdentity          OK   Ed25519 + ML-DSA-65 (RAM)");
    println!("KryptDb                    OK   AES-256-GCM");
    println!("NetworkGuard               OK   Tier: {}", session.network_guard.tier());
    println!("--------------------------------------------------------------");
    println!("Zero Cloud. Zero Trace. Zero Cost.");
    println!("==============================================================");
    println!();
}
