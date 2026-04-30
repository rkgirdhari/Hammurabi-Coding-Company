// genesis/tests/merkle_e2e.rs
// End-to-end Merkle log tests: append, root verification, persistence, mutation detection.
// Validates the BSM-C v7.0.0 provenance chain (Article IX, GAP-16 SHA-3-256).

use genesis_lib::merkle::MerkleLog;
use std::path::Path;
use tempfile::tempdir;

#[test]
fn test_merkle_append_and_verify() {
    let dir = tempdir().expect("tempdir");
    let log_path = dir.path().join("merkle.json");
    let mut log = MerkleLog::open(Path::new(&log_path)).expect("open log");

    let artifacts = [
        ("autarch-core", "sha3_abc123", "7.0.0"),
        ("krypt-db",     "sha3_def456", "7.0.0"),
        ("crucible",     "sha3_ghi789", "7.0.0"),
        ("genesis",      "sha3_jkl012", "7.0.0"),
        ("s-shell",      "sha3_mno345", "7.0.0"),
    ];

    for (i, (name, hash, ver)) in artifacts.iter().enumerate() {
        let idx = log.append(name, hash, ver).expect("append");
        assert_eq!(idx, i, "index should be sequential");
    }

    assert_eq!(log.entries().len(), 5);
    assert!(log.root().is_some(), "root must be present after appends");
    assert!(log.verify(), "all entries should verify");
}

#[test]
fn test_merkle_root_changes_after_append() {
    let dir = tempdir().expect("tempdir");
    let log_path = dir.path().join("merkle.json");
    let mut log = MerkleLog::open(Path::new(&log_path)).expect("open log");

    log.append("crate-a", "sha3_111", "1.0.0").expect("append");
    let root_1 = log.root().expect("root after 1 entry");

    log.append("crate-b", "sha3_222", "1.0.0").expect("append");
    let root_2 = log.root().expect("root after 2 entries");

    assert_ne!(root_1, root_2, "root must change with each new entry");
}

#[test]
fn test_merkle_log_persistence_roundtrip() {
    let dir = tempdir().expect("tempdir");
    let log_path = dir.path().join("merkle.json");

    // Phase 1: write and save
    let root_before = {
        let mut log = MerkleLog::open(Path::new(&log_path)).expect("open log");
        log.append("autarch-ide", "sha3_persist_test", "7.0.2")
            .expect("append");
        log.root().expect("root")
    };

    // Phase 2: reload and verify root matches
    {
        let log = MerkleLog::open(Path::new(&log_path)).expect("reload log");
        let root_after = log.root().expect("root after reload");
        assert_eq!(
            root_before, root_after,
            "root must survive serialisation roundtrip"
        );
        assert!(log.verify(), "reloaded log must verify");
    }

    // Phase 3: append to reloaded log — count must increase
    {
        let mut log = MerkleLog::open(Path::new(&log_path)).expect("reload log again");
        let prev_count = log.entries().len();
        log.append("vanguard", "sha3_new_entry", "7.0.2")
            .expect("append after reload");
        assert_eq!(log.entries().len(), prev_count + 1);
    }
}

#[test]
fn test_merkle_empty_log_has_no_root() {
    let dir = tempdir().expect("tempdir");
    let log_path = dir.path().join("merkle.json");
    let log = MerkleLog::open(Path::new(&log_path)).expect("open empty log");

    assert!(log.root().is_none(), "empty log should have no root");
    assert!(log.is_empty());
    assert_eq!(log.len(), 0);
}

#[test]
fn test_merkle_verify_passes_on_large_log() {
    let dir = tempdir().expect("tempdir");
    let log_path = dir.path().join("merkle.json");
    let mut log = MerkleLog::open(Path::new(&log_path)).expect("open log");

    for i in 0..20 {
        log.append(
            &format!("crate-{i}"),
            &format!("sha3_{i:064x}"),
            "7.0.0",
        )
        .expect("append");
    }

    assert_eq!(log.len(), 20);
    assert!(log.verify(), "20-entry log must verify");
}

#[test]
fn test_merkle_hash_bytes_is_sha3_256_length() {
    // SHA-3-256 produces 32 bytes = 64 hex chars (GAP-16 compliance check).
    let hash_hex = MerkleLog::hash_bytes(b"AUTARCH sovereign OS");
    assert_eq!(hash_hex.len(), 64, "SHA-3-256 hex is always 64 chars");
    assert!(!hash_hex.chars().any(|c| !c.is_ascii_hexdigit()), "output must be hex");
}

#[test]
fn test_merkle_same_content_produces_same_root() {
    // Determinism: same entries in same order must always produce the same root.
    let dir1 = tempdir().expect("tempdir 1");
    let dir2 = tempdir().expect("tempdir 2");

    for dir in [&dir1, &dir2] {
        let mut log = MerkleLog::open(&dir.path().join("merkle.json")).expect("open");
        log.append("crate-x", "sha3_xxx", "1.0.0").expect("append");
        log.append("crate-y", "sha3_yyy", "1.0.0").expect("append");
    }

    let root_a = MerkleLog::open(&dir1.path().join("merkle.json"))
        .expect("open a")
        .root()
        .expect("root a");

    let root_b = MerkleLog::open(&dir2.path().join("merkle.json"))
        .expect("open b")
        .root()
        .expect("root b");

    assert_eq!(root_a, root_b, "Merkle root must be deterministic for identical entries");
}
