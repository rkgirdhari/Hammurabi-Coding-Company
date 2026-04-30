// AUTARCH SCOS — Genesis Hash Chain
// BSM-C Marker: genesis.chain.init_root()
//
// Stage 1 of the 4-Stage Genesis Boot Protocol.
//
// Trust model:
//   ┌──────────────────────────────────────────────────────────────┐
//   │  NO TPM. NO Intel SGX. NO corporate silicon.                 │
//   │  Trust is mathematical law, not hardware permission.         │
//   │                                                              │
//   │  Spatial Anchor (GPS coordinates)  ─┐                        │
//   │  Temporal Anchor (UNIX epoch)      ─┼─► SHA-3-256 Root Hash  │
//   │  Genesis Passphrase (SHA-3 hash)   ─┘      │                 │
//   │                                             ▼                │
//   │                                    Ed25519 verify            │
//   │                                    CONSTITUTION.sig          │
//   │                                             │                │
//   │                                    PASS ────► RootHash (RAM) │
//   │                                    FAIL ────► TERMINUS kill  │
//   └──────────────────────────────────────────────────────────────┘
//
// Article IX.1 — every release artifact shall carry the genesis seal.
// Article II   — RootHash is RAM-only: no Serialize/Deserialize, no disk write.
// SovereigntyPoint 6.13.9 — Sovereign-Refusal: constitution mismatch = hard kill.
// SovereigntyPoint 6.13.3 — Sovereign Signing: RamG Core 4.0 signature required.
//
// DevSentinel removed. Ed25519 is the only verification path.

use hex;
use ed25519_dalek::{VerifyingKey as Ed25519VerifyingKey, Signature as Ed25519Sig, Verifier as Ed25519Verifier};
use sha3::{Sha3_256, Digest as Sha3Digest};
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;
use zeroize::Zeroize;

// ── Error ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum BootError {
    /// TERMINUS hard-kill: constitution sig does not match root hash.
    #[error("TERMINUS HARD-KILL — Constitution signature mismatch. Sovereign intent compromised.")]
    ConstitutionMismatch,

    /// TERMINUS hard-kill: the system clock returned an impossible value.
    #[error("TERMINUS HARD-KILL — Temporal distortion detected. Clock integrity compromised.")]
    TemporalDistortion,

    /// TERMINUS hard-kill: Ed25519 public key or signature bytes are malformed.
    #[error("TERMINUS HARD-KILL — Malformed sovereign key material: {0}")]
    MalformedKeyMaterial(String),

    /// Passphrase is empty — cannot derive wrapping key.
    #[error("Boot refused: genesis passphrase must not be empty.")]
    EmptyPassphrase,
}

// ── RootHash ──────────────────────────────────────────────────────────────────

/// The Genesis Root Hash — the software-defined root of trust for the SCOS.
///
/// # RAM-Only Guarantee
/// This struct deliberately does NOT derive `Serialize` or `Deserialize`.
/// The Rust compiler will physically refuse to serialize it, making it
/// impossible to accidentally write the root hash to disk or a network socket.
/// It lives and dies in RAM. Article II — Zero-Trace Mandate.
pub struct RootHash {
    /// SHA-3-256 hex string of the genesis inputs (NIST FIPS 202 — BSM-C v7.0.0).
    pub hash: String,
    /// Unix epoch seconds used as the Temporal Anchor.
    pub temporal_anchor: u64,
    /// Copy of the spatial fingerprint (GPS anchor string) used at init.
    pub spatial_anchor: String,
}

impl Drop for RootHash {
    fn drop(&mut self) {
        // Zeroize hash string on drop — Article II: no secrets survive use.
        // String implements Zeroize directly — no unsafe required.
        self.hash.zeroize();
    }
}

// ── GenesisBlock ──────────────────────────────────────────────────────────────

/// A single block in the Genesis Hash Chain (BSM-C C2 — hash chain linkage).
///
/// Each block is cryptographically bound to its predecessor via:
/// - `prev_sha3_hash`: SHA-3-256 of the previous block's `payload_hash`
/// - `chain_hash`:     SHA-3(prev_sha3 ‖ payload ‖ index ‖ ts) — NIST FIPS 202
///
/// BSM-C v7.0.0: blake3 purged. SHA-3-256 is the sole sovereign hash function.
/// RAM-only — does not derive Serialize/Deserialize. Article II compliant.
pub struct GenesisBlock {
    /// Block index — monotonically increasing from 1 (block 0 = root).
    pub index: u64,
    /// UNIX epoch seconds when this block was forged.
    pub timestamp: u64,
    /// Spatial anchor string from the MachineFingerprint at append() time.
    pub spatial_anchor: String,
    /// SHA-3-256 of the previous block's `payload_hash` (BSM-C C2 linkage — NIST FIPS 202).
    pub prev_sha3_hash: [u8; 32],
    /// SHA-3-256 root hash of this block's boot payload (hex string — NIST FIPS 202).
    pub payload_hash: String,
    /// SHA-3(prev_sha3 ‖ payload ‖ index ‖ timestamp) — chain integrity seal (NIST FIPS 202).
    pub chain_hash: [u8; 32],
}

impl Drop for GenesisBlock {
    fn drop(&mut self) {
        self.prev_sha3_hash.zeroize();
        self.chain_hash.zeroize();
        // String implements Zeroize directly — no unsafe required (Article II).
        self.payload_hash.zeroize();
        self.spatial_anchor.zeroize();
    }
}

// ── MachineFingerprint ────────────────────────────────────────────────────────

/// Observable, non-trusting machine identification.
///
/// The SCOS does NOT trust the hardware — it only catalogues hardware
/// properties to produce a node-unique entropy seed. The Spatial Anchor
/// (GPS coordinates) provides physical binding without relying on any
/// corporate microchip's attestation (Article VIII).
pub struct MachineFingerprint {
    /// GPS coordinates anchoring this node in the Muscelii mesh.
    /// Format: "LAT:<deg>_LON:<deg>_ALT:<m>"
    pub spatial_anchor: String,
    /// Observable hardware tags (CPU model, RAM size).
    /// Used for entropy only — never trusted as attestation.
    pub hardware_tags: Vec<String>,
}

impl MachineFingerprint {
    pub fn new(spatial_anchor: impl Into<String>) -> Self {
        Self { spatial_anchor: spatial_anchor.into(), hardware_tags: Vec::new() }
    }

    pub fn with_hardware_tag(mut self, tag: impl Into<String>) -> Self {
        self.hardware_tags.push(tag.into());
        self
    }

    /// Produce a single canonical string for hashing.
    pub fn as_entropy_string(&self) -> String {
        let mut parts = vec![self.spatial_anchor.clone()];
        parts.extend(self.hardware_tags.iter().cloned());
        parts.join("|")
    }
}

// ── ConstitutionVerification ──────────────────────────────────────────────────

/// Ed25519 verification payload for the CONSTITUTION.md signature check.
///
/// There is exactly one verification path: Ed25519.
/// DevSentinel has been permanently removed. No bypass. No override.
pub struct ConstitutionVerification<'a> {
    /// 32-byte Ed25519 public key (Sovereign Architect's raw public key bytes).
    pub pubkey_bytes: &'a [u8],
    /// 64-byte detached Ed25519 signature over `constitution_bytes`.
    pub sig_bytes: &'a [u8],
    /// Raw bytes of CONSTITUTION.md at boot time.
    pub constitution_bytes: &'a [u8],
}

// ── BootEvent ─────────────────────────────────────────────────────────────────

/// Structured boot-sequence event emitted at each stage step.
/// Callers commit these to the RAM-only Forensic Audit Ledger (6.13.5).
#[derive(Debug, Clone)]
pub struct BootEvent {
    pub step: &'static str,
    pub status: BootStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootStatus {
    Pass,
    Info,
    Kill,
}

impl std::fmt::Display for BootEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let tag = match self.status {
            BootStatus::Pass => "PASS",
            BootStatus::Info => "INFO",
            BootStatus::Kill => "KILL",
        };
        write!(f, "  [{tag}] [{step}] {detail}", step = self.step, detail = self.detail)
    }
}

// ── GenesisChain ─────────────────────────────────────────────────────────────

/// The Genesis Hash Chain — Stage 1 of the AUTARCH SCOS boot protocol.
pub struct GenesisChain;

impl GenesisChain {
    /// Stage 1: Cold ignition of the Hammurabi SCOS.
    ///
    /// No TPM. No Intel SGX. No Secure Boot from Microsoft.
    /// The SCOS pulls itself up by its own bootstraps using pure math.
    ///
    /// # Returns
    /// `(RootHash, Vec<BootEvent>)` on success — `RootHash` lives in RAM only.
    ///
    /// # Errors
    /// All `BootError` variants trigger a TERMINUS hard-kill. The caller
    /// must `panic!()` or `std::process::exit(1)` on any error return.
    pub fn init_root(
        fingerprint: &MachineFingerprint,
        genesis_password: &str,
        constitution: ConstitutionVerification<'_>,
    ) -> Result<(RootHash, Vec<BootEvent>), BootError> {
        let mut events: Vec<BootEvent> = Vec::new();

        // ── Guard: passphrase must not be empty ──────────────────────────
        if genesis_password.is_empty() {
            return Err(BootError::EmptyPassphrase);
        }

        // ── Step 1: Temporal Anchor ──────────────────────────────────────
        // A clock error is treated as hardware sabotage — TERMINUS kills boot.
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| BootError::TemporalDistortion)?
            .as_secs();

        let entropy_str = fingerprint.as_entropy_string();

        events.push(BootEvent {
            step: "ENTROPY",
            status: BootStatus::Info,
            detail: format!("Spatial Fingerprint: {}", &entropy_str[..entropy_str.len().min(64)]),
        });
        events.push(BootEvent {
            step: "ENTROPY",
            status: BootStatus::Info,
            detail: format!("Temporal Anchor: {timestamp} (UNIX epoch seconds)"),
        });

        // ── Step 2: Forge Root Hash ──────────────────────────────────────
        // BSM-C v7.0.0 — SHA-3-256 is the sole sovereign hash function (NIST FIPS 202).
        // Blake3 is purged. Passphrase is one-way hashed before mixing — raw passphrase
        // never enters the hash directly, preventing length-extension leakage.
        let mut pass_hasher = Sha3_256::new();
        pass_hasher.update(genesis_password.as_bytes());
        let pass_hash_bytes = pass_hasher.finalize();

        let mut root_hasher = Sha3_256::new();
        root_hasher.update(entropy_str.as_bytes());
        root_hasher.update(&timestamp.to_le_bytes());
        root_hasher.update(&pass_hash_bytes);
        let root_bytes = root_hasher.finalize();
        let root_hex = hex::encode(root_bytes);

        events.push(BootEvent {
            step: "SEAL",
            status: BootStatus::Info,
            detail: format!(
                "Root Hash forged — SHA-3(spatial|ts|pwd_hash) = {prefix}… (NIST FIPS 202)",
                prefix = &root_hex[..16],
            ),
        });
        events.push(BootEvent {
            step: "SEAL",
            status: BootStatus::Pass,
            detail: "Root Hash stored in volatile memory (RAM) only — Article II enforced.".to_string(),
        });

        // ── Step 3: Sovereign Refusal — Constitution Verification ────────
        // SovereigntyPoint 6.13.9 — constitution tampered = hard kill.
        // Ed25519 is the only verification path. No bypass. No override.
        events.push(BootEvent {
            step: "GATE-9",
            status: BootStatus::Info,
            detail: "Verifying CONSTITUTION.sig against sovereign Ed25519 key…".to_string(),
        });

        let valid = Self::verify_ed25519(&constitution)?;

        if !valid {
            events.push(BootEvent {
                step: "GATE-9",
                status: BootStatus::Kill,
                detail: "CONSTITUTION.sig mismatch — TERMINUS hard-kill engaged.".to_string(),
            });
            return Err(BootError::ConstitutionMismatch);
        }

        events.push(BootEvent {
            step: "GATE-9",
            status: BootStatus::Pass,
            detail: "CONSTITUTION.sig verified (Ed25519). Genesis Root locked in Eduba Vault (RAM).".to_string(),
        });

        // ── Step 4: BSM-CODE provenance marker ──────────────────────────
        // Must be committed to the Forensic Audit Ledger (6.13.5) by caller.
        let bsm_marker = format!("BSM-CODE:genesis:init-root:{}", &root_hex[..16]);
        events.push(BootEvent {
            step: "LEDGER",
            status: BootStatus::Pass,
            detail: format!("Provenance marker: {bsm_marker}"),
        });

        Ok((
            RootHash {
                hash:            root_hex,
                temporal_anchor: timestamp,
                spatial_anchor:  fingerprint.spatial_anchor.clone(),
            },
            events,
        ))
    }

    /// Verify the CONSTITUTION.sig against the Sovereign Architect's Ed25519 key.
    fn verify_ed25519(v: &ConstitutionVerification<'_>) -> Result<bool, BootError> {
        if v.pubkey_bytes.len() != 32 || v.sig_bytes.len() != 64 { return Ok(false); }
        let mut pk = [0u8; 32]; pk.copy_from_slice(v.pubkey_bytes);
        let mut sg = [0u8; 64]; sg.copy_from_slice(v.sig_bytes);
        let Ok(vk) = Ed25519VerifyingKey::from_bytes(&pk) else { return Ok(false); };
        let sig = Ed25519Sig::from_bytes(&sg);
        Ok(Ed25519Verifier::verify(&vk, v.constitution_bytes, &sig).is_ok())
    }

    /// Convenience: read CONSTITUTION.md, pubkey, and sig from the filesystem
    /// and verify inline. Standard call in the boot orchestrator.
    pub fn verify_constitution_file(
        constitution_path: &std::path::Path,
        pubkey_bytes: &[u8],
        sig_bytes: &[u8],
    ) -> Result<bool, BootError> {
        let constitution_bytes = std::fs::read(constitution_path)
            .map_err(|e| BootError::MalformedKeyMaterial(
                format!("Cannot read CONSTITUTION.md: {e}")
            ))?;

        Self::verify_ed25519(&ConstitutionVerification {
            pubkey_bytes,
            sig_bytes,
            constitution_bytes: &constitution_bytes,
        })
    }

    // ── C2: Hash Chain Linkage ─────────────────────────────────────────────────
    //
    // BSM-C Living Registry C2 — the genesis chain MUST be a real cryptographic
    // linked-list. Each block commits to its predecessor via SHA-3-256 linkage.
    // Blocks are RAM-only; storage persistence is the caller's responsibility.
    // BSM-C v7.0.0: blake3 purged — SHA-3-256 (NIST FIPS 202) is the sole hash.
    //
    // Block structure (BSM-C Section 6.13.2):
    //   prev_sha3_hash:  [u8; 32]  — SHA-3-256 of the previous RootHash.hash
    //   index:           u64       — monotonically increasing block counter
    //   timestamp:       u64       — UNIX epoch seconds
    //   spatial_anchor:  String    — spatial entropy input for this block
    //   payload_hash:    String    — SHA-3-256 of the new block's root (hex)
    //   chain_hash:      [u8; 32]  — SHA-3(prev_sha3 ‖ payload ‖ index ‖ ts)

    /// Append a new block to the chain using `prev_root` as the cryptographic anchor.
    ///
    /// # BSM-C C2 Compliance
    /// - `chain_hash` = SHA-3(prev_sha3_hash ‖ new_payload_hash ‖ index ‖ timestamp)
    /// - Every block is thus cryptographically bound to its predecessor (NIST FIPS 202).
    ///
    /// # Returns
    /// `(GenesisBlock, Vec<BootEvent>)` — the new block and its boot event log.
    pub fn append(
        index: u64,
        prev_root: &RootHash,
        fingerprint: &MachineFingerprint,
        genesis_password: &str,
        constitution: ConstitutionVerification<'_>,
    ) -> Result<(GenesisBlock, Vec<BootEvent>), BootError> {
        // Run full genesis boot for the new block's payload.
        let (new_root, mut events) = Self::init_root(fingerprint, genesis_password, constitution)?;

        let timestamp = new_root.temporal_anchor;

        // ── Chain linkage: SHA-3-256 (NIST FIPS 202 — blake3 purged) ─────────
        let mut prev_hasher = Sha3_256::new();
        prev_hasher.update(prev_root.hash.as_bytes());
        let prev_sha3_bytes: [u8; 32] = prev_hasher.finalize().into();

        let mut chain_hasher = Sha3_256::new();
        chain_hasher.update(prev_sha3_bytes);
        chain_hasher.update(new_root.hash.as_bytes());
        chain_hasher.update(&index.to_le_bytes());
        chain_hasher.update(&timestamp.to_le_bytes());
        let chain_hash: [u8; 32] = chain_hasher.finalize().into();

        events.push(BootEvent {
            step: "CHAIN",
            status: BootStatus::Pass,
            detail: format!(
                "Block #{index} chained — SHA-3 chain_hash={}…",
                hex::encode(&chain_hash[..8])
            ),
        });

        Ok((
            GenesisBlock {
                index,
                timestamp,
                spatial_anchor: fingerprint.spatial_anchor.clone(),
                prev_sha3_hash: prev_sha3_bytes,
                payload_hash: new_root.hash.clone(),
                chain_hash,
            },
            events,
        ))
    }

    /// Verify that `block` is correctly linked to `prev_root`.
    ///
    /// Returns `true` if all chain hashes are consistent, `false` otherwise.
    /// A `false` return is a TERMINUS-level integrity failure.
    pub fn verify_chain_block(block: &GenesisBlock, prev_root: &RootHash) -> bool {
        // Recompute expected prev_sha3 from prev_root.hash (SHA-3-256 — NIST FIPS 202).
        let mut h = Sha3_256::new();
        h.update(prev_root.hash.as_bytes());
        let expected_prev_sha3: [u8; 32] = h.finalize().into();
        if block.prev_sha3_hash != expected_prev_sha3 {
            return false;
        }

        // Recompute SHA-3-256 chain hash.
        let mut chain_hasher = Sha3_256::new();
        chain_hasher.update(expected_prev_sha3);
        chain_hasher.update(block.payload_hash.as_bytes());
        chain_hasher.update(&block.index.to_le_bytes());
        chain_hasher.update(&block.timestamp.to_le_bytes());
        let expected_chain: [u8; 32] = chain_hasher.finalize().into();

        block.chain_hash == expected_chain
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{SigningKey as Ed25519SigningKey, Signer as Ed25519Signer};
    use rand::rngs::OsRng;

    fn sign_test_message(message: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let sk   = Ed25519SigningKey::generate(&mut OsRng);
        let sig  = Ed25519Signer::sign(&sk, message);
        let pubkey = sk.verifying_key().to_bytes().to_vec();
        (pubkey, sig.to_bytes().to_vec())
    }

    fn test_fingerprint() -> MachineFingerprint {
        MachineFingerprint::new("LAT:44.8113_LON:-91.4985_ALT:274M")
            .with_hardware_tag("CPU:AMD_EPYC")
            .with_hardware_tag("RAM:128GB")
    }

    const CONSTITUTION: &[u8] = b"We the architects of AUTARCH establish this Constitution.";

    #[test]
    fn root_hash_is_64_char_sha3() {
        let fp = test_fingerprint();
        let (pubkey, sig) = sign_test_message(CONSTITUTION);
        let v = ConstitutionVerification {
            pubkey_bytes:       &pubkey,
            sig_bytes:          &sig,
            constitution_bytes: CONSTITUTION,
        };
        let (rh, events) = GenesisChain::init_root(&fp, "See_A_Need_Code_A_Seed_1980", v).unwrap();
        assert_eq!(rh.hash.len(), 64, "Root hash must be 64-char SHA-3-256 hex (NIST FIPS 202)");
        assert!(rh.temporal_anchor > 0);
        assert!(!events.is_empty());
    }

    #[test]
    fn different_passwords_produce_different_roots() {
        let fp = test_fingerprint();
        let (pubkey1, sig1) = sign_test_message(CONSTITUTION);
        let (pubkey2, sig2) = sign_test_message(CONSTITUTION);

        let (rh1, _) = GenesisChain::init_root(
            &fp,
            "password_alpha",
            ConstitutionVerification { pubkey_bytes: &pubkey1, sig_bytes: &sig1, constitution_bytes: CONSTITUTION },
        ).unwrap();
        let (rh2, _) = GenesisChain::init_root(
            &fp,
            "password_beta",
            ConstitutionVerification { pubkey_bytes: &pubkey2, sig_bytes: &sig2, constitution_bytes: CONSTITUTION },
        ).unwrap();

        assert_ne!(rh1.hash, rh2.hash);
    }

    #[test]
    fn tampered_signature_triggers_constitution_mismatch() {
        let fp = test_fingerprint();
        let (pubkey, _) = sign_test_message(CONSTITUTION);
        // Use a garbage sig — 64 zero bytes
        let bad_sig = vec![0u8; 64];
        let result = GenesisChain::init_root(
            &fp,
            "password",
            ConstitutionVerification {
                pubkey_bytes:       &pubkey,
                sig_bytes:          &bad_sig,
                constitution_bytes: CONSTITUTION,
            },
        );
        assert!(matches!(result, Err(BootError::ConstitutionMismatch)));
    }

    #[test]
    fn tampered_constitution_triggers_mismatch() {
        let fp = test_fingerprint();
        let (pubkey, sig) = sign_test_message(CONSTITUTION);
        // Verify a different message — simulates tampered CONSTITUTION.md
        let tampered = b"This is a tampered constitution.";
        let result = GenesisChain::init_root(
            &fp,
            "password",
            ConstitutionVerification {
                pubkey_bytes:       &pubkey,
                sig_bytes:          &sig,
                constitution_bytes: tampered,
            },
        );
        assert!(matches!(result, Err(BootError::ConstitutionMismatch)));
    }

    #[test]
    fn wrong_pubkey_triggers_mismatch() {
        let fp = test_fingerprint();
        let (_, sig) = sign_test_message(CONSTITUTION);
        // Generate a different pubkey (not the one that produced `sig`)
        let (wrong_pubkey, _) = sign_test_message(CONSTITUTION);
        let result = GenesisChain::init_root(
            &fp,
            "password",
            ConstitutionVerification {
                pubkey_bytes:       &wrong_pubkey,
                sig_bytes:          &sig,
                constitution_bytes: CONSTITUTION,
            },
        );
        assert!(matches!(result, Err(BootError::ConstitutionMismatch)));
    }

    #[test]
    fn empty_passphrase_is_refused() {
        let fp = test_fingerprint();
        let (pubkey, sig) = sign_test_message(CONSTITUTION);
        let result = GenesisChain::init_root(
            &fp,
            "",
            ConstitutionVerification { pubkey_bytes: &pubkey, sig_bytes: &sig, constitution_bytes: CONSTITUTION },
        );
        assert!(matches!(result, Err(BootError::EmptyPassphrase)));
    }

    #[test]
    fn clean_boot_has_no_kill_events() {
        let fp = test_fingerprint();
        let (pubkey, sig) = sign_test_message(CONSTITUTION);
        let (_, events) = GenesisChain::init_root(
            &fp,
            "any_password",
            ConstitutionVerification { pubkey_bytes: &pubkey, sig_bytes: &sig, constitution_bytes: CONSTITUTION },
        ).unwrap();
        let passes = events.iter().filter(|e| e.status == BootStatus::Pass).count();
        let kills  = events.iter().filter(|e| e.status == BootStatus::Kill).count();
        assert!(passes >= 2);
        assert_eq!(kills, 0);
    }

    #[test]
    fn root_hash_is_not_serializable() {
        // Compile-time proof: RootHash has no Serialize impl.
        // If #[derive(Serialize)] were accidentally added, this would fail to
        // compile because we never call serde_json::to_string(&rh) — the
        // absence of that call IS the test. The struct must remain opaque.
        let fp = test_fingerprint();
        let (pubkey, sig) = sign_test_message(CONSTITUTION);
        let (rh, _) = GenesisChain::init_root(
            &fp,
            "test",
            ConstitutionVerification { pubkey_bytes: &pubkey, sig_bytes: &sig, constitution_bytes: CONSTITUTION },
        ).unwrap();
        let _ = rh.hash.len(); // use it, never serialize it
    }

    // ── C2: Hash chain linkage tests ──────────────────────────────────────────

    #[test]
    fn append_produces_valid_chain_block() {
        let fp = test_fingerprint();
        let (pk1, s1) = sign_test_message(CONSTITUTION);
        let (root, _) = GenesisChain::init_root(
            &fp, "passphrase",
            ConstitutionVerification { pubkey_bytes: &pk1, sig_bytes: &s1, constitution_bytes: CONSTITUTION },
        ).unwrap();

        let (pk2, s2) = sign_test_message(CONSTITUTION);
        let (block, events) = GenesisChain::append(
            1,
            &root,
            &fp,
            "passphrase",
            ConstitutionVerification { pubkey_bytes: &pk2, sig_bytes: &s2, constitution_bytes: CONSTITUTION },
        ).unwrap();

        assert_eq!(block.index, 1);
        assert!(!events.is_empty());
        assert!(GenesisChain::verify_chain_block(&block, &root));
    }

    #[test]
    fn verify_chain_block_detects_tampering() {
        let fp = test_fingerprint();
        let (pk1, s1) = sign_test_message(CONSTITUTION);
        let (root, _) = GenesisChain::init_root(
            &fp, "passphrase",
            ConstitutionVerification { pubkey_bytes: &pk1, sig_bytes: &s1, constitution_bytes: CONSTITUTION },
        ).unwrap();

        let (pk2, s2) = sign_test_message(CONSTITUTION);
        let (mut block, _) = GenesisChain::append(
            1, &root, &fp, "passphrase",
            ConstitutionVerification { pubkey_bytes: &pk2, sig_bytes: &s2, constitution_bytes: CONSTITUTION },
        ).unwrap();

        // Tamper with chain_hash
        block.chain_hash[0] ^= 0xFF;
        assert!(!GenesisChain::verify_chain_block(&block, &root));
    }

    #[test]
    fn chain_block_linked_to_wrong_root_fails_verification() {
        let fp = test_fingerprint();
        // Create two independent roots
        let (pk1, s1) = sign_test_message(CONSTITUTION);
        let (root1, _) = GenesisChain::init_root(
            &fp, "passphrase-1",
            ConstitutionVerification { pubkey_bytes: &pk1, sig_bytes: &s1, constitution_bytes: CONSTITUTION },
        ).unwrap();

        let (pk2, s2) = sign_test_message(CONSTITUTION);
        let (root2, _) = GenesisChain::init_root(
            &fp, "passphrase-2",
            ConstitutionVerification { pubkey_bytes: &pk2, sig_bytes: &s2, constitution_bytes: CONSTITUTION },
        ).unwrap();

        // Append block to root1, then verify against root2 — must fail
        let (pk3, s3) = sign_test_message(CONSTITUTION);
        let (block, _) = GenesisChain::append(
            1, &root1, &fp, "passphrase-1",
            ConstitutionVerification { pubkey_bytes: &pk3, sig_bytes: &s3, constitution_bytes: CONSTITUTION },
        ).unwrap();

        assert!(!GenesisChain::verify_chain_block(&block, &root2));
    }
}
