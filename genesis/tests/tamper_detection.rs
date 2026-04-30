// Genesis — Tamper Detection Tests
//
// Article IX.1: a modified artifact MUST fail signature verification.
// These tests prove that a single-byte mutation breaks trust.
//
// cargo test --test tamper_detection -p genesis

use genesis_lib::{Signer, Verifier, MerkleLog};
use std::io::Write;

// ── Helpers ───────────────────────────────────────────────────────────────────

fn tmp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(name)
}

fn write_tmp(name: &str, content: &[u8]) -> std::path::PathBuf {
    let p = tmp(name);
    let mut f = std::fs::File::create(&p).unwrap();
    f.write_all(content).unwrap();
    p
}

// ── Hash integrity ────────────────────────────────────────────────────────────

/// A tampered artifact must produce a different SHA-256 than the original.
#[test]
fn test_tampered_hash_mismatch() {
    let artifact = write_tmp("genesis_tamper_orig.bin", b"AUTARCH Sovereign Binary v4.0.0");
    let signer = Signer::new("hcc@hammurabicodingcompany.com");

    let original_hash = signer.hash_artifact(&artifact).unwrap();

    // Tamper: flip one byte
    let mut bytes = std::fs::read(&artifact).unwrap();
    bytes[0] ^= 0xFF;
    std::fs::write(&artifact, &bytes).unwrap();

    let tampered_hash = signer.hash_artifact(&artifact).unwrap();

    assert_ne!(
        original_hash, tampered_hash,
        "A tampered artifact must produce a different SHA-256 hash"
    );

    let _ = std::fs::remove_file(&artifact);
}

/// Verifying a tampered artifact against its original hash must return false.
#[test]
fn test_hash_verification_fails_after_tamper() {
    let artifact = write_tmp("genesis_tamper_verify.bin", b"Sovereign binary content -- untampered");
    let signer = Signer::new("hcc@hammurabicodingcompany.com");
    let original_hash = signer.hash_artifact(&artifact).unwrap();

    // Tamper: append a byte
    let mut bytes = std::fs::read(&artifact).unwrap();
    bytes.push(0xDE);
    std::fs::write(&artifact, &bytes).unwrap();

    let ok = Verifier::verify_hash_sha3(&artifact, &original_hash).unwrap();
    assert!(!ok, "verify_hash must return false for a tampered artifact");

    let _ = std::fs::remove_file(&artifact);
}

/// An unmodified artifact must pass hash verification.
#[test]
fn test_untampered_artifact_verifies_ok() {
    let artifact = write_tmp("genesis_intact.bin", b"AUTARCH Sovereign -- pristine");
    let signer = Signer::new("hcc@hammurabicodingcompany.com");
    let hash = signer.hash_artifact(&artifact).unwrap();

    let ok = Verifier::verify_hash_sha3(&artifact, &hash).unwrap();
    assert!(ok, "An untampered artifact must pass hash verification");

    let _ = std::fs::remove_file(&artifact);
}

// ── Merkle log integrity ──────────────────────────────────────────────────────

/// The Merkle root must change when a new entry is appended.
#[test]
fn test_merkle_root_changes_on_append() {
    let log_path = tmp("genesis_tamper_merkle.json");
    let _ = std::fs::remove_file(&log_path); // clean slate

    let mut log = MerkleLog::open(&log_path).unwrap();
    log.append("artifact-v1", "aabbcc", "4.0.0").unwrap();
    let root_before = log.root().unwrap();

    log.append("artifact-v2", "ddeeff", "4.0.0").unwrap();
    let root_after = log.root().unwrap();

    assert_ne!(
        root_before, root_after,
        "Adding a new entry must change the Merkle root"
    );

    let _ = std::fs::remove_file(&log_path);
}

/// Reloading the persisted log must reproduce the same Merkle root.
#[test]
fn test_merkle_log_roundtrip_integrity() {
    let log_path = tmp("genesis_merkle_roundtrip.json");
    let _ = std::fs::remove_file(&log_path);

    let mut log = MerkleLog::open(&log_path).unwrap();
    log.append("origami-fe", "hash1", "4.0.0").unwrap();
    log.append("accordion-be", "hash2", "4.0.0").unwrap();
    log.append("krypt-db", "hash3", "4.0.0").unwrap();
    let root_original = log.root().unwrap();

    // Reload from disk
    let reloaded = MerkleLog::open(&log_path).unwrap();
    let root_reloaded = reloaded.root().unwrap();

    assert_eq!(
        root_original, root_reloaded,
        "Merkle root must be identical after round-trip persist/reload"
    );
    assert_eq!(reloaded.len(), 3);

    let _ = std::fs::remove_file(&log_path);
}

// ── BuildManifest + ProvenanceBundle ─────────────────────────────────────────

/// A ProvenanceBundle written to disk must deserialize back to an equal record.
#[test]
fn test_provenance_bundle_persists_correctly() {
    use genesis_lib::{BuildManifest, ProvenanceBundle};

    let manifest = BuildManifest::new(
        vec!["origami-fe".to_string(), "accordion-be".to_string(), "krypt-db".to_string()],
        "merkle_root_deadbeef",
        "4.0.0",
        "R.K. Girdhari",
    );
    let bundle = ProvenanceBundle::new(manifest, "artifact_sha3_cafebabe");

    let artifact = write_tmp("genesis_provenance_test.bin", b"dummy");
    bundle.write_alongside(&artifact).unwrap();

    let provenance_path = artifact.with_extension("provenance.json");
    assert!(provenance_path.exists(), "Provenance JSON must be written to disk");

    let json = std::fs::read_to_string(&provenance_path).unwrap();
    let restored: ProvenanceBundle = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.artifact_sha3, "artifact_sha3_cafebabe");
    assert_eq!(restored.manifest.firmware_version, "4.0.0");
    assert_eq!(restored.manifest.crates_signed.len(), 3);

    let _ = std::fs::remove_file(&artifact);
    let _ = std::fs::remove_file(&provenance_path);
}
