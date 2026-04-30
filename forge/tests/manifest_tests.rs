// AUTARCH Sovereign — Forge Manifest Integration Tests
// BSM-C v7.0.0 · Phase III of E2E Verification Suite
//
// Verifies forge_lib::manifest chain-of-custody guarantees at the integration
// level: SHA-3-256 algorithm compliance (NIST FIPS 202), tamper detection,
// and manifest_hash consistency invariants.
//
// Constitutional basis: Article IV.4 — BSM-C output must include provenance
// marker. Every file written by FORGE carries a cryptographic seal.
//
// BSM-C Marker: forge.manifest.seal()

use forge_lib::{ForgeManifest, ManifestEntry};
use sha3::{Digest, Sha3_256};

// ── SHA-3-256 algorithm compliance ────────────────────────────────────────────

/// TEST 3.1 — SHA-3-256 output is exactly 256 bits (32 bytes / 64 hex chars).
/// BSM-C v7.0.0 mandates NIST FIPS 202 exclusively. Length is the first check.
#[test]
fn sha3_256_output_is_256_bits() {
    let hash = hex::encode(Sha3_256::digest(b"AUTARCH Sovereign Rust module content"));
    assert_eq!(
        hash.len(),
        64,
        "SHA-3-256 hex digest must be exactly 64 characters (256 bits)"
    );
}

/// TEST 3.2 — ManifestEntry::from_content() uses SHA-3-256 (not SHA-2 or FNV).
///
/// Verified via cross-check: compute hash with sha3::Sha3_256 directly and
/// confirm ManifestEntry produces the identical value. If ManifestEntry used
/// SHA-2 or FNV, the hashes would diverge.
#[test]
fn manifest_entry_uses_sha3_256_algorithm() {
    let content = "pub fn sovereign_auction() -> Result<(), SdbpError> { Ok(()) }";
    let expected = hex::encode(Sha3_256::digest(content.as_bytes()));
    let entry = ManifestEntry::from_content("src/auction.rs", content);

    assert_eq!(
        entry.sha3_256, expected,
        "ManifestEntry must use sha3::Sha3_256 — hash mismatch indicates wrong algorithm"
    );
    assert_eq!(
        entry.sha3_256.len(),
        64,
        "ManifestEntry.sha3_256 must be 64-char hex"
    );
}

/// TEST 3.3 — Hash is idempotent: same content always produces the same hash.
#[test]
fn manifest_entry_hash_is_deterministic() {
    let content = "pub struct EscrowKey { inner: [u8; 32] }";
    let e1 = ManifestEntry::from_content("src/payload.rs", content);
    let e2 = ManifestEntry::from_content("src/payload.rs", content);
    assert_eq!(e1.sha3_256, e2.sha3_256, "SHA-3-256 must be deterministic");
}

/// TEST 3.4 — Different content produces different hashes (collision resistance).
#[test]
fn different_content_produces_different_hashes() {
    let e1 = ManifestEntry::from_content("src/lib.rs", "pub fn version_a() {}");
    let e2 = ManifestEntry::from_content("src/lib.rs", "pub fn version_b() {}");
    assert_ne!(
        e1.sha3_256, e2.sha3_256,
        "Different content must produce different SHA-3-256 hashes"
    );
}

// ── ForgeManifest integrity ───────────────────────────────────────────────────

/// TEST 3.5 — A freshly constructed manifest must pass verify().
#[test]
fn fresh_manifest_passes_verification() {
    let entries = vec![
        ManifestEntry::from_content("src/lib.rs", "pub fn sovereign() {}"),
        ManifestEntry::from_content("src/main.rs", "fn main() {}"),
        ManifestEntry::from_content("Cargo.toml", "[package]\nname = \"test-crate\"\nversion = \"1.0.0\""),
    ];
    let manifest = ForgeManifest::new(
        "sovereign-test",
        "/workspace/sovereign-test",
        "crystal-abc123deadbeef",
        entries,
    );

    assert!(manifest.verify(), "Fresh manifest must pass verify()");
    assert_eq!(manifest.file_count, 3);
    assert_eq!(
        manifest.manifest_hash.len(),
        64,
        "manifest_hash must be 64-char SHA-3-256 hex"
    );
}

/// TEST 3.6 — Tampering a single entry's sha3_256 field invalidates the manifest.
///
/// Simulates a post-write file modification (malicious actor or hallucinating AI
/// injecting a backdoor). Even one hex char change must invalidate the seal.
#[test]
fn tampered_entry_hash_fails_verification() {
    let entries = vec![ManifestEntry::from_content("src/lib.rs", "pub fn sovereign() {}")];
    let mut manifest = ForgeManifest::new("test", "/tmp/test", "crystal-h", entries);

    assert!(manifest.verify(), "Pre-tamper manifest must pass verify()");

    // Simulate post-write modification: hash replaced with all-zeros (backdoor injection).
    manifest.entries[0].sha3_256 =
        "0000000000000000000000000000000000000000000000000000000000000000".to_string();

    assert!(
        !manifest.verify(),
        "Tampered entry sha3_256 must fail verify() — chain of custody violated"
    );
}

/// TEST 3.7 — Directly corrupting manifest_hash is also detected by verify().
#[test]
fn corrupted_manifest_hash_field_fails_verification() {
    let entries = vec![ManifestEntry::from_content("src/lib.rs", "fn main() {}")];
    let mut manifest = ForgeManifest::new("t", "/t", "h", entries);

    // Corrupt the outer manifest_hash directly (not an entry).
    manifest.manifest_hash = "deadbeef".repeat(8); // 64 chars but wrong value

    assert!(
        !manifest.verify(),
        "Corrupted manifest_hash must fail verify()"
    );
}

/// TEST 3.8 — manifest_hash covers all files atomically.
///
/// Adding or removing even one file must produce a different manifest_hash.
/// One byte change in any file content must propagate up to manifest_hash.
#[test]
fn manifest_hash_covers_all_files_atomically() {
    let entries_2 = vec![
        ManifestEntry::from_content("src/lib.rs", "pub fn a() {}"),
        ManifestEntry::from_content("src/main.rs", "fn main() {}"),
    ];
    let entries_3 = vec![
        ManifestEntry::from_content("src/lib.rs", "pub fn a() {}"),
        ManifestEntry::from_content("src/main.rs", "fn main() {}"),
        ManifestEntry::from_content("src/extra.rs", "pub fn extra() {}"),
    ];

    let m2 = ForgeManifest::new("proj", "/tmp", "h", entries_2);
    let m3 = ForgeManifest::new("proj", "/tmp", "h", entries_3);

    assert_ne!(
        m2.manifest_hash, m3.manifest_hash,
        "Adding a file must change the manifest_hash"
    );
}

/// One byte change in a file's content must change its sha3_256 which must
/// change the manifest_hash.
#[test]
fn single_byte_content_change_changes_manifest_hash() {
    let make = |content: &str| {
        ForgeManifest::new(
            "proj",
            "/tmp",
            "h",
            vec![ManifestEntry::from_content("src/lib.rs", content)],
        )
    };

    let m1 = make("pub fn sovereign() {}");
    let m2 = make("pub fn Sovereign() {}"); // capital S — one byte different

    assert_ne!(
        m1.manifest_hash, m2.manifest_hash,
        "Single byte content change must change manifest_hash"
    );
}

/// TEST 3.9 — Identical entries always produce identical manifest_hash (determinism).
///
/// Required for verification and audit replay — the same write operation
/// must produce the same manifest fingerprint.
#[test]
fn identical_entries_produce_identical_manifest_hash() {
    let make_entries = || {
        vec![
            ManifestEntry::from_content("src/a.rs", "fn a() {}"),
            ManifestEntry::from_content("src/b.rs", "fn b() {}"),
        ]
    };

    let m1 = ForgeManifest::new("proj", "/dir", "crystal-xyz", make_entries());
    let m2 = ForgeManifest::new("proj", "/dir", "crystal-xyz", make_entries());

    // Timestamps differ (written_at is RFC 3339 now()), but manifest_hash
    // is computed over entries only — not over timestamps. Must be equal.
    assert_eq!(
        m1.manifest_hash, m2.manifest_hash,
        "Identical entries must produce identical manifest_hash regardless of timestamp"
    );
}

/// TEST 3.10 — ManifestEntry size_bytes matches actual content byte length.
#[test]
fn manifest_entry_size_bytes_matches_content_length() {
    let content = "AUTARCH Sovereign — 44 bytes of classified data here";
    let entry = ManifestEntry::from_content("classified.rs", content);
    assert_eq!(
        entry.size_bytes,
        content.len() as u64,
        "size_bytes must equal content.len()"
    );
}

/// TEST 3.11 — display_summary() output contains all required sovereign fields.
#[test]
fn display_summary_contains_all_required_fields() {
    let entries = vec![ManifestEntry::from_content(
        "src/sovereign.rs",
        "pub struct SovereignNode;",
    )];
    let m = ForgeManifest::new(
        "autarch-core",
        "/workspace/autarch-core",
        "deadbeefcafe1234",
        entries,
    );
    let summary = m.display_summary();

    assert!(summary.contains("autarch-core"), "Project name missing from summary");
    assert!(summary.contains("src/sovereign.rs"), "File path missing from summary");
    assert!(summary.contains("Manifest hash"), "Manifest hash header missing");
    assert!(summary.contains("Crystal hash"), "Crystal hash reference missing");
    assert!(summary.contains("FORGE Manifest"), "Sovereign seal header missing");
    assert!(summary.contains("deadbeef"), "Crystal hash prefix missing from summary");
}

/// TEST 3.12 — Empty manifest (zero files) still produces a valid, verifiable seal.
#[test]
fn empty_manifest_verifies_correctly() {
    let m = ForgeManifest::new("empty-proj", "/tmp/empty", "crystal-empty", vec![]);
    assert_eq!(m.file_count, 0);
    assert!(m.verify(), "Empty manifest must verify correctly");
    assert_eq!(m.manifest_hash.len(), 64, "Empty manifest_hash must still be 64-char hex");
}
