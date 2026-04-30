// Krypt.DB — Software Signing Key Store (SovereigntyPoint 6.13.8)
//
// Two signing primitives, both hardware-free:
//
// 1. SoftwareSigningKey — Ed25519 (ed25519-dalek, pure Rust): fast, 64-byte signatures.
//    Use when: standard Ed25519 compatibility is needed.
//
// 2. SovereignIdentity — Ed25519 + ML-DSA-65 (NIST FIPS 204 / Dilithium3).
//    Use when: BSM-C v7.0.0 mandates post-quantum signing (primary) alongside
//    Ed25519 (compatibility). sovereignty.init() calls this path.
//
// BSM-C v7.0.0: crypto.pq.dilithium_sign() = ML-DSA-65.
// Zero hardware dependencies. No YubiKey, no USB token required.
// Article V.1 — Keys derived from sovereign entropy, never stored plaintext.
// Article II  — Private key bytes zeroized on drop.
// Article VIII — All operations return Result; no panics.

use ed25519_dalek::{
    Signature as Ed25519Sig, Signer as Ed25519Signer, SigningKey as Ed25519SigningKey,
    Verifier as Ed25519Verifier, VerifyingKey as Ed25519VerifyingKey,
};
use getrandom::{rand_core::UnwrapErr, SysRng};
use ml_dsa::signature::{
    Keypair as MlDsaKeypair, Signer as MlDsaSigner, Verifier as MlDsaVerifier,
};
use ml_dsa::{
    EncodedSignature, EncodedVerifyingKey, KeyGen, MlDsa65,
    Signature as MlDsaSignature, SigningKey as MlDsaSigningKey,
    VerifyingKey as MlDsaVerifyingKey,
};
use rand::rngs::OsRng;
use thiserror::Error;
use zeroize::Zeroize;

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Error, Debug)]
pub enum SigningKeyError {
    #[error("Key generation failed: {0}")]
    GenerationFailed(String),
    #[error("Signing failed: {0}")]
    SignFailed(String),
    #[error("Key material invalid: {0}")]
    InvalidKey(String),
}

#[derive(Error, Debug)]
pub enum SovereignIdentityError {
    #[error("Identity generation failed: {0}")]
    GenerationFailed(String),
    #[error("ML-DSA signing failed: {0}")]
    MlDsaSignFailed(String),
    #[error("ML-DSA verification failed")]
    MlDsaVerifyFailed,
    #[error("Ed25519 signing failed: {0}")]
    Ed25519SignFailed(String),
}

// ── SoftwareSigningKey ────────────────────────────────────────────────────────

/// Ed25519 software signing key — pure Rust, no C compiler required.
///
/// Usage:
///   let key = SoftwareSigningKey::generate()?;
///   let sig = key.sign(b"data to sign")?;
///   let pub_bytes = key.public_key_bytes();
pub struct SoftwareSigningKey {
    /// Raw 32-byte Ed25519 secret scalar, held in RAM and zeroized on drop.
    secret_bytes: [u8; 32],
}

impl SoftwareSigningKey {
    pub fn generate() -> Result<Self, SigningKeyError> {
        let signing_key = Ed25519SigningKey::generate(&mut OsRng);
        tracing::info!("SoftwareSigningKey: new Ed25519 key pair generated (RAM-only)");
        Ok(Self {
            secret_bytes: signing_key.to_bytes(),
        })
    }

    pub fn from_pkcs8(doc: Vec<u8>) -> Result<Self, SigningKeyError> {
        if doc.len() != 32 {
            return Err(SigningKeyError::InvalidKey(format!(
                "expected 32-byte secret key, got {} bytes",
                doc.len()
            )));
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&doc);
        Ok(Self { secret_bytes: arr })
    }

    pub fn sign(&self, data: &[u8]) -> Result<Vec<u8>, SigningKeyError> {
        let sk = Ed25519SigningKey::from_bytes(&self.secret_bytes);
        let sig: Ed25519Sig = Ed25519Signer::sign(&sk, data);
        Ok(sig.to_bytes().to_vec())
    }

    pub fn public_key_bytes(&self) -> Vec<u8> {
        Ed25519SigningKey::from_bytes(&self.secret_bytes)
            .verifying_key()
            .to_bytes()
            .to_vec()
    }

    pub fn export_pkcs8(&self) -> Vec<u8> {
        self.secret_bytes.to_vec()
    }
}

impl Drop for SoftwareSigningKey {
    fn drop(&mut self) {
        self.secret_bytes.zeroize();
    }
}

/// Verify an Ed25519 signature against a public key and message.
pub fn verify_signature(public_key_bytes: &[u8], message: &[u8], signature: &[u8]) -> bool {
    if public_key_bytes.len() != 32 || signature.len() != 64 {
        return false;
    }
    let mut pk = [0u8; 32];
    pk.copy_from_slice(public_key_bytes);
    let mut sg = [0u8; 64];
    sg.copy_from_slice(signature);
    let Ok(vk) = Ed25519VerifyingKey::from_bytes(&pk) else {
        return false;
    };
    let sig = Ed25519Sig::from_bytes(&sg);
    Ed25519Verifier::verify(&vk, message, &sig).is_ok()
}

// ── SovereignIdentity ─────────────────────────────────────────────────────────

/// BSM-C v7.0.0 — Sovereign digital identity: Ed25519 + ML-DSA-65 (Dilithium3).
///
/// ML-DSA-65 (NIST FIPS 204) is the PRIMARY signing algorithm — post-quantum secure.
/// Ed25519 is provided for backward-compatibility with classical verifiers.
pub struct SovereignIdentity {
    ed25519_secret: [u8; 32],
    ed25519_pubkey: Vec<u8>,
    mldsa_sk: MlDsaSigningKey<MlDsa65>,
    mldsa_vk: MlDsaVerifyingKey<MlDsa65>,
}

impl SovereignIdentity {
    pub fn generate() -> Result<Self, SovereignIdentityError> {
        let ed_sk = Ed25519SigningKey::generate(&mut OsRng);
        let ed25519_pubkey = ed_sk.verifying_key().to_bytes().to_vec();
        let ed25519_secret = ed_sk.to_bytes();

        let mldsa_sk: MlDsaSigningKey<MlDsa65> = MlDsa65::key_gen(&mut UnwrapErr(SysRng));
        let mldsa_vk = MlDsaKeypair::verifying_key(&mldsa_sk);

        tracing::info!(
            algo = "Ed25519+ML-DSA-65",
            "SovereignIdentity: dual-algorithm identity generated (RAM-only, BSM-C v7.0.0)"
        );
        Ok(Self {
            ed25519_secret,
            ed25519_pubkey,
            mldsa_sk,
            mldsa_vk,
        })
    }

    pub fn sign(&self, data: &[u8]) -> Result<Vec<u8>, SovereignIdentityError> {
        let sig: MlDsaSignature<MlDsa65> = MlDsaSigner::sign(&self.mldsa_sk, data);
        Ok({
            let e = sig.encode();
            AsRef::<[u8]>::as_ref(&e).to_vec()
        })
    }

    pub fn verify(&self, data: &[u8], signature: &[u8]) -> Result<(), SovereignIdentityError> {
        let enc = EncodedSignature::<MlDsa65>::try_from(signature)
            .map_err(|_| SovereignIdentityError::MlDsaVerifyFailed)?;
        let sig = MlDsaSignature::<MlDsa65>::decode(&enc)
            .ok_or(SovereignIdentityError::MlDsaVerifyFailed)?;
        MlDsaVerifier::verify(&self.mldsa_vk, data, &sig)
            .map_err(|_| SovereignIdentityError::MlDsaVerifyFailed)
    }

    pub fn ed25519_sign(&self, data: &[u8]) -> Result<Vec<u8>, SovereignIdentityError> {
        let sk = Ed25519SigningKey::from_bytes(&self.ed25519_secret);
        let sig: Ed25519Sig = Ed25519Signer::sign(&sk, data);
        Ok(sig.to_bytes().to_vec())
    }

    pub fn public_key_bytes(&self) -> Vec<u8> {
        {
            let e = self.mldsa_vk.encode();
            AsRef::<[u8]>::as_ref(&e).to_vec()
        }
    }

    pub fn ed25519_public_key_bytes(&self) -> &[u8] {
        &self.ed25519_pubkey
    }
}

impl Drop for SovereignIdentity {
    fn drop(&mut self) {
        self.ed25519_secret.zeroize();
        self.ed25519_pubkey.zeroize();
    }
}

// ── Standalone ML-DSA-65 Verification ─────────────────────────────────────────

/// Verify an ML-DSA-65 signature against serialized public-key bytes.
///
/// **Standalone path** — used when the signing keypair is absent (e.g. auditing
/// a stored `ArtifactSignature`). This does NOT require a `SovereignIdentity`
/// to be in memory; it reconstructs the verifying key from its encoded form.
///
/// # Arguments
/// * `pk_bytes`  — ML-DSA-65 verifying key bytes, as returned by
///                 `SovereignIdentity::public_key_bytes()`.
/// * `message`   — The exact byte slice that was passed to `SovereignIdentity::sign()`.
/// * `sig_bytes` — ML-DSA-65 signature bytes, as returned by `SovereignIdentity::sign()`.
///
/// Returns `true` only when all three decode steps succeed **and** the
/// cryptographic check passes. Any length mismatch, encoding error, or
/// invalid signature returns `false` — never panics (Article VIII).
pub fn verify_ml_dsa_standalone(pk_bytes: &[u8], message: &[u8], sig_bytes: &[u8]) -> bool {
    // Decode verifying key from its serialised representation.
    let Ok(enc_vk) = EncodedVerifyingKey::<MlDsa65>::try_from(pk_bytes) else {
        tracing::warn!(
            bsm_code = "krypt.verify.bad_pubkey_len",
            got      = pk_bytes.len(),
            "ML-DSA-65 pubkey decode failed — length mismatch"
        );
        return false;
    };
    let vk = MlDsaVerifyingKey::<MlDsa65>::decode(&enc_vk);

    // Decode signature bytes.
    let Ok(enc_sig) = EncodedSignature::<MlDsa65>::try_from(sig_bytes) else {
        tracing::warn!(
            bsm_code = "krypt.verify.bad_sig_len",
            got      = sig_bytes.len(),
            "ML-DSA-65 signature decode failed — length mismatch"
        );
        return false;
    };
    let Some(sig) = MlDsaSignature::<MlDsa65>::decode(&enc_sig) else {
        tracing::warn!(
            bsm_code = "krypt.verify.bad_sig_decode",
            "ML-DSA-65 Signature decode failed — signature material invalid"
        );
        return false;
    };

    // Cryptographic verification (NIST FIPS 204 / Dilithium3).
    let valid = MlDsaVerifier::verify(&vk, message, &sig).is_ok();
    if !valid {
        tracing::error!(
            bsm_code = "krypt.verify.INVALID",
            "ML-DSA-65 cryptographic verification FAILED — forgery or key mismatch"
        );
    }
    valid
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_sign_verify_roundtrip() {
        let key = SoftwareSigningKey::generate().expect("generate");
        let msg = b"sovereign test message";
        let sig = key.sign(msg).expect("sign");
        assert_eq!(sig.len(), 64);
        assert!(verify_signature(&key.public_key_bytes(), msg, &sig));
    }

    #[test]
    fn tampered_message_fails_verify() {
        let key = SoftwareSigningKey::generate().expect("generate");
        let sig = key.sign(b"original").expect("sign");
        assert!(!verify_signature(
            &key.public_key_bytes(),
            b"tampered",
            &sig
        ));
    }

    #[test]
    fn pkcs8_roundtrip() {
        let key = SoftwareSigningKey::generate().expect("generate");
        let pub1 = key.public_key_bytes();
        let doc = key.export_pkcs8();
        let key2 = SoftwareSigningKey::from_pkcs8(doc).expect("from_pkcs8");
        assert_eq!(pub1, key2.public_key_bytes());
    }

    #[test]
    fn sovereign_identity_generate() {
        let id = SovereignIdentity::generate().expect("generate");
        assert_eq!(id.ed25519_public_key_bytes().len(), 32);
        assert!(!id.public_key_bytes().is_empty());
    }

    #[test]
    fn mldsa_sign_verify_roundtrip() {
        let id = SovereignIdentity::generate().expect("generate");
        let msg = b"BSM-C v7.0.0 post-quantum sovereign signature";
        let sig = id.sign(msg).expect("ML-DSA sign");
        id.verify(msg, &sig).expect("ML-DSA verify must succeed");
    }

    #[test]
    fn mldsa_wrong_message_fails_verify() {
        let id = SovereignIdentity::generate().expect("generate");
        let sig = id.sign(b"original").expect("sign");
        assert!(id.verify(b"tampered", &sig).is_err());
    }

    #[test]
    fn ed25519_compat_sign() {
        let id = SovereignIdentity::generate().expect("generate");
        let msg = b"compatibility layer";
        let sig = id.ed25519_sign(msg).expect("ed25519 sign");
        assert_eq!(sig.len(), 64);
        assert!(verify_signature(id.ed25519_public_key_bytes(), msg, &sig));
    }

    // ── verify_ml_dsa_standalone tests ────────────────────────────────────────

    #[test]
    fn standalone_verify_roundtrip() {
        let id  = SovereignIdentity::generate().expect("generate");
        let msg = b"genesis.sign.ok -- artifact sealed by ML-DSA-65";
        let sig = id.sign(msg).expect("sign");
        let pk  = id.public_key_bytes();
        assert!(
            verify_ml_dsa_standalone(&pk, msg, &sig),
            "standalone verify must accept a valid signature"
        );
    }

    #[test]
    fn standalone_verify_rejects_tampered_message() {
        let id  = SovereignIdentity::generate().expect("generate");
        let sig = id.sign(b"original").expect("sign");
        let pk  = id.public_key_bytes();
        assert!(
            !verify_ml_dsa_standalone(&pk, b"tampered", &sig),
            "standalone verify must reject tampered message"
        );
    }

    #[test]
    fn standalone_verify_rejects_wrong_pubkey() {
        let id1 = SovereignIdentity::generate().expect("id1");
        let id2 = SovereignIdentity::generate().expect("id2");
        let msg = b"cross-key test";
        let sig = id1.sign(msg).expect("sign");
        let pk2 = id2.public_key_bytes();
        assert!(
            !verify_ml_dsa_standalone(&pk2, msg, &sig),
            "standalone verify must reject mismatched public key"
        );
    }

    #[test]
    fn standalone_verify_rejects_truncated_inputs() {
        let id  = SovereignIdentity::generate().expect("generate");
        let msg = b"length-check";
        let sig = id.sign(msg).expect("sign");
        let pk  = id.public_key_bytes();
        // Truncated pubkey
        assert!(!verify_ml_dsa_standalone(&pk[..16], msg, &sig));
        // Truncated signature
        assert!(!verify_ml_dsa_standalone(&pk, msg, &sig[..16]));
        // Both empty
        assert!(!verify_ml_dsa_standalone(&[], msg, &sig));
    }
}
