// sovereignty — FM-1 Primary Axiom: sovereignty.init()
//
// BSM-C Living Registry FM-1, p.1:
//   "sovereignty.init(): Runs immediately after scos.kernel.init(),
//    generates user-controlled ed25519 and Kyber key pairs, then blinds
//    all host OS observation channels."
//
// This is the first callable function in every AUTARCH session. All other
// module init() calls must gate on this function's success.
//
// Sequence:
//   1. GenesisChain::init_root()    — cryptographic root of trust from spatial+temporal anchors
//   2. SovereignIdentity::generate()— Ed25519 + ML-DSA-65 session identity
//   3. KryptDb::init()              — encrypted RAM+SQLite session store
//   4. NetworkGuard::from_env()     — network tier (ISOLATION by default)
//   5. BridgeTierGate::from_env()   — Venice AI opt-in state
//
// Article I.3  — sovereignty.init() is the first function called in every session.
// Article II   — Zero-Trace Mandate: session is RAM-only, wiped on drop.
// Article IX   — Genesis Protocol: chain root verification before anything proceeds.

use krypt_db::{KryptDb, SovereignIdentity};
use genesis_lib::{
    GenesisChain, BootError, RootHash,
    MachineFingerprint, ConstitutionVerification, BootEvent,
};
use tracing::{error, info};
use thiserror::Error;

use crate::network::NetworkGuard;
use crate::venice::bridge_gate::BridgeTierGate;

// ── Error ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum SovereignInitError {
    #[error("Genesis chain boot failed: {0}")]
    GenesisBoot(#[from] BootError),

    #[error("KryptDb initialisation failed: {0}")]
    KryptDbInit(#[from] anyhow::Error),

    #[error("Passphrase must not be empty (Article I.3)")]
    EmptyPassphrase,

    #[error("SovereignIdentity generation failed: {0}")]
    IdentityGenFailed(String),
}

// ── SovereignSession ──────────────────────────────────────────────────────────

/// The process-scoped root of trust produced by `sovereignty::init()`.
///
/// All subsequent module init() calls should receive or validate against
/// this session. Dropping it triggers Article II zeroization of all
/// RAM-resident secrets.
pub struct SovereignSession {
    /// SHA-3-256 genesis root — the software root of trust (NIST FIPS 202).
    pub root_hash: RootHash,

    /// Boot event log from the genesis chain boot sequence.
    pub boot_events: Vec<BootEvent>,

    /// Ed25519 + ML-DSA-65 session identity (RAM-only).
    pub identity: SovereignIdentity,

    /// Encrypted session store (RAM session + AES-256-GCM SQLite).
    pub krypt_db: KryptDb,

    /// Network tier enforcer — ISOLATION by default (GAP-9).
    /// All outbound calls must pass through `network_guard.evaluate()`.
    pub network_guard: NetworkGuard,

    /// Bridge Tier access state (isolated by default).
    pub bridge_gate: BridgeTierGate,

    /// Session active flag — set to false after wipe().
    active: bool,
}

impl SovereignSession {
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Explicitly terminate the session, zeroizing all RAM-resident secrets.
    /// Called automatically on Drop per Article II.
    pub fn wipe(&mut self) {
        if self.active {
            self.krypt_db.session.wipe();
            self.active = false;
            info!(
                bsm_code = "sovereignty.session.wiped",
                "SovereignSession wiped - all RAM-resident secrets zeroized (Article II)"
            );
        }
    }
}

impl Drop for SovereignSession {
    fn drop(&mut self) {
        self.wipe();
    }
}

// ── sovereignty::init() ───────────────────────────────────────────────────────

/// **FM-1 Primary Axiom** — `sovereignty.init()`
///
/// Must be the first function called in every AUTARCH session. Establishes the
/// software root of trust from spatial + temporal anchors, generates session
/// identity keys, and initialises the encrypted session store.
///
/// # Arguments
/// * `passphrase`         — Genesis passphrase (zeroized after KDF; never stored plaintext)
/// * `spatial_anchor`     — GPS spatial string e.g. `"LAT:44.8113_LON:-91.4985_ALT:274M"`
/// * `constitution_bytes` — Raw bytes of CONSTITUTION.md
/// * `pubkey_bytes`       — 32-byte Ed25519 public key of the Sovereign Architect
/// * `sig_bytes`          — 64-byte Ed25519 detached signature of CONSTITUTION.md
/// * `db_path`            — Optional path for the encrypted SQLite store; `None` = `:memory:`
///
/// # Errors
/// Returns `SovereignInitError::GenesisBoot` if the constitution signature does
/// not match the public key — this is a hard-kill condition (Article IX).
pub async fn init(
    passphrase: &str,
    spatial_anchor: &str,
    constitution_bytes: &[u8],
    pubkey_bytes: &[u8],
    sig_bytes: &[u8],
    db_path: Option<&str>,
) -> Result<SovereignSession, SovereignInitError> {
    if passphrase.is_empty() {
        return Err(SovereignInitError::EmptyPassphrase);
    }

    info!(
        bsm_code = "sovereignty.init",
        spatial = spatial_anchor,
        "sovereignty.init() - establishing software root of trust (Article I.3)"
    );

    // ── Step 1: Genesis chain root ────────────────────────────────────────────
    let fingerprint = MachineFingerprint::new(spatial_anchor);
    let cv = ConstitutionVerification {
        pubkey_bytes,
        sig_bytes,
        constitution_bytes,
    };

    let (root_hash, boot_events) = GenesisChain::init_root(&fingerprint, passphrase, cv)
        .map_err(|e| {
            error!(
                bsm_code = "sovereignty.genesis.fail",
                error = %e,
                "TERMINUS: genesis chain boot failed - session refused"
            );
            SovereignInitError::GenesisBoot(e)
        })?;

    info!(
        bsm_code = "sovereignty.genesis.ok",
        boot_steps = boot_events.len(),
        root_hash  = %root_hash.hash,
        "sovereignty.init() - genesis root hash established"
    );

    // ── Step 2: Session identity (Ed25519 + ML-DSA-65) ───────────────────────
    let identity = SovereignIdentity::generate()
        .map_err(|e| SovereignInitError::IdentityGenFailed(e.to_string()))?;

    info!(
        bsm_code = "sovereignty.identity.ok",
        "sovereignty.init() - Ed25519 + ML-DSA-65 session identity generated (RAM-only)"
    );

    // ── Step 3: KryptDb ───────────────────────────────────────────────────────
    let krypt_db = KryptDb::init(passphrase.as_bytes(), db_path).await
        .map_err(SovereignInitError::KryptDbInit)?;

    info!(
        bsm_code = "sovereignty.kryptdb.ok",
        db = db_path.unwrap_or(":memory:"),
        "sovereignty.init() - KryptDb initialised (AES-256-GCM)"
    );

    // -- Step 4: NetworkGuard (ISOLATION by default - GAP-9) ------------------
    let network_guard = NetworkGuard::from_env();

    info!(
        bsm_code = "sovereignty.network.ok",
        tier = %network_guard.tier(),
        "sovereignty.init() - NetworkGuard active (GAP-9, tier: {})", network_guard.tier()
    );

    // ── Step 5: Bridge Tier gate ──────────────────────────────────────────────
    let bridge_gate = BridgeTierGate::from_env();

    info!(
        bsm_code = "sovereignty.complete",
        "sovereignty.init() - SovereignSession active. Zero Cloud. Zero Trace. Zero Cost."
    );

    Ok(SovereignSession {
        root_hash,
        boot_events,
        identity,
        krypt_db,
        network_guard,
        bridge_gate,
        active: true,
    })
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{SigningKey, Signer};
    use rand::rngs::OsRng;

    fn make_test_inputs() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let sk = SigningKey::generate(&mut OsRng);
        let vk = sk.verifying_key();
        let constitution = b"AUTARCH CONSTITUTION TEST FIXTURE";
        let sig = sk.sign(constitution);
        (constitution.to_vec(), vk.to_bytes().to_vec(), sig.to_bytes().to_vec())
    }

    /// Run an async closure on a fresh tokio runtime inside a thread with 32 MB
    /// of stack space. Required for tests that exercise ML-DSA-65 key generation
    /// + Argon2id simultaneously — both are stack-hungry in debug builds.
    fn on_large_stack<F, T>(f: F) -> T
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(f)
            .unwrap()
            .join()
            .unwrap()
    }

    #[test]
    fn init_succeeds_with_valid_inputs() {
        let (constitution, pubkey, sig) = make_test_inputs();
        let result = on_large_stack(move || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(super::init(
                    "test-passphrase",
                    "LAT:0.0000_LON:0.0000_ALT:0M",
                    &constitution,
                    &pubkey,
                    &sig,
                    None,
                ))
        });
        assert!(result.is_ok(), "sovereignty::init() should succeed: {:?}", result.err());
        assert!(result.unwrap().is_active());
    }

    #[tokio::test]
    async fn init_rejects_empty_passphrase() {
        let (constitution, pubkey, sig) = make_test_inputs();
        let result = init("", "LAT:0.0_LON:0.0_ALT:0M", &constitution, &pubkey, &sig, None).await;
        assert!(matches!(result, Err(SovereignInitError::EmptyPassphrase)));
    }

    #[tokio::test]
    async fn init_rejects_bad_signature() {
        let (constitution, pubkey, _) = make_test_inputs();
        let bad_sig = vec![0u8; 64];
        let result = init(
            "passphrase",
            "LAT:0.0_LON:0.0_ALT:0M",
            &constitution,
            &pubkey,
            &bad_sig,
            None,
        ).await;
        assert!(matches!(result, Err(SovereignInitError::GenesisBoot(_))));
    }

    #[test]
    fn session_wipes_on_drop() {
        let (constitution, pubkey, sig) = make_test_inputs();
        on_large_stack(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            let mut session = rt.block_on(super::init(
                "passphrase",
                "LAT:0.0_LON:0.0_ALT:0M",
                &constitution,
                &pubkey,
                &sig,
                None,
            )).unwrap();
            assert!(session.is_active());
            session.wipe();
            assert!(!session.is_active());
        });
    }
}
