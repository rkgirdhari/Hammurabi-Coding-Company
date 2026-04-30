#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// AUTARCH Sovereign Protocol Active.
// Step 12 — Genesis + Provenance
// BSM-C v7.0.0: ML-DSA-65 (NIST FIPS 204) + SHA-3 (NIST FIPS 202) sealing.
// GAP-4: GPG/PGP removed. All signing is in-process and post-quantum.

pub mod chain;
pub mod merkle;
pub mod provenance;
pub mod sealer;
pub mod self_copy;
pub mod signing;
pub mod verification;

pub use chain::{BootError, BootEvent, BootStatus, ConstitutionVerification, GenesisBlock, GenesisChain, MachineFingerprint, RootHash};
pub use merkle::MerkleLog;
pub use provenance::{BuildManifest, ProvenanceBundle};
pub use sealer::{GenesisSealer, SealedWorkspace, SealError};
pub use self_copy::SelfCopy;
pub use signing::Signer;
pub use verification::{CosignRecord, Verifier};

/// Standalone ML-DSA-65 artifact verifier — no file path, no `ArtifactSignature` struct.
///
/// Intended for external auditors who receive artifact bytes out-of-band.
/// Returns `Ok(true)` iff SHA-3-256 matches and ML-DSA-65 signature is valid.
pub fn verify_artifact(
    artifact_bytes: &[u8],
    sha3_hex: &str,
    pk_hex: &str,
    sig_hex: &str,
) -> anyhow::Result<bool> {
    verification::Verifier::verify_artifact_bytes(artifact_bytes, sha3_hex, pk_hex, sig_hex)
}
