// Step 12 — Genesis + Provenance
// Article IX.3 — every release shall embed a Software Bill of Materials (SBOM)
// and carry a BuildManifest binding the build identity to its cryptographic seal.
//
// Zero-Trace: ProvenanceBundle lives in RAM; callers decide if/when it hits disk.
// No external SBOM library dependency — sovereign JSON encoding only.

use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── BuildManifest ─────────────────────────────────────────────────────────────

/// The canonical identity record for a release build.
/// Binds the build UUID, crate list, Merkle root, and ML-DSA-65 signature (NIST FIPS 204).
/// Article IX.3 — stored alongside every signed artifact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildManifest {
    /// UUID v4 — unique identifier for this build run.
    pub build_id: String,
    /// RFC-3339 UTC timestamp of when the build was sealed.
    pub date_utc: String,
    /// Crates included in this release (e.g. "origami-fe", "accordion-be", "krypt-db").
    pub crates_signed: Vec<String>,
    /// Author / release authority.
    pub composer: String,
    /// Semantic version of the AUTARCH firmware.
    pub firmware_version: String,
    /// SHA-3-256 Merkle root of all artifact hashes in the log (GAP-16).
    pub merkle_root: String,
    /// File name of the ML-DSA-65 detached signature (relative to the manifest).
    pub ml_dsa_sig_filename: String,
    /// CycloneDX-compatible SBOM embedded inline (JSON string).
    pub sbom_json: String,
}

impl BuildManifest {
    /// Construct a new manifest for `crates_signed` using the given Merkle root.
    pub fn new(
        crates_signed: Vec<String>,
        merkle_root: impl Into<String>,
        firmware_version: impl Into<String>,
        composer: impl Into<String>,
    ) -> Self {
        let build_id = Uuid::new_v4().to_string();
        let ml_dsa_sig_filename = format!("genesis-{}.mldsa.sig", &build_id[..8]);
        let firmware_version = firmware_version.into();
        let sbom_json = generate_cyclonedx_json(&crates_signed, &firmware_version);

        Self {
            build_id,
            date_utc: Utc::now().to_rfc3339(),
            crates_signed,
            composer: composer.into(),
            firmware_version,
            merkle_root: merkle_root.into(),
            ml_dsa_sig_filename,
            sbom_json,
        }
    }

    /// Write the manifest as a pretty-printed JSON file.
    pub fn write(&self, path: &std::path::Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        tracing::info!("BuildManifest written: {}", path.display());
        Ok(())
    }

    /// Load a manifest from a JSON file.
    pub fn load(path: &std::path::Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&content)?)
    }
}

// ── ProvenanceBundle ──────────────────────────────────────────────────────────

/// A complete provenance record for one signed artifact.
/// Carries the manifest, the per-artifact hash, and an optional detached sig.
#[derive(Debug, Serialize, Deserialize)]
pub struct ProvenanceBundle {
    pub manifest: BuildManifest,
    /// SHA-3-256 of the primary artifact binary (GAP-16).
    pub artifact_sha3: String,
    /// ML-DSA-65 signature bytes (hex-encoded), if available.
    pub ml_dsa_signature: Option<String>,
}

impl ProvenanceBundle {
    pub fn new(manifest: BuildManifest, artifact_sha3: impl Into<String>) -> Self {
        Self {
            manifest,
            artifact_sha3: artifact_sha3.into(),
            ml_dsa_signature: None,
        }
    }

    pub fn with_ml_dsa_signature(mut self, sig: impl Into<String>) -> Self {
        self.ml_dsa_signature = Some(sig.into());
        self
    }

    /// Write the bundle alongside the artifact.
    /// Outputs `<artifact>.provenance.json` in the same directory.
    pub fn write_alongside(&self, artifact: &std::path::Path) -> Result<()> {
        let provenance_path = artifact.with_extension("provenance.json");
        std::fs::write(&provenance_path, serde_json::to_string_pretty(self)?)?;
        tracing::info!("ProvenanceBundle written: {}", provenance_path.display());
        Ok(())
    }
}

// ── CycloneDX SBOM generation ─────────────────────────────────────────────────

/// Generate a CycloneDX-compatible JSON SBOM for a list of crates.
/// Sovereign implementation — no external cyclonedx dependency required.
fn generate_cyclonedx_json(crates: &[String], version: &str) -> String {
    let components: Vec<serde_json::Value> = crates.iter().map(|name| {
        serde_json::json!({
            "type": "library",
            "group": "@autarch",
            "name": name,
            "version": version,
            "purl": format!("pkg:cargo/autarch/{name}@{version}"),
            "licenses": [{ "license": { "id": "UNLICENSED" } }]
        })
    }).collect();

    let bom = serde_json::json!({
        "bomFormat": "CycloneDX",
        "specVersion": "1.4",
        "serialNumber": format!("urn:uuid:{}", Uuid::new_v4()),
        "version": 1,
        "metadata": {
            "timestamp": Utc::now().to_rfc3339(),
            "tools": [{
                "vendor": "Hammurabi Coding Company",
                "name": "ACCORDION_BUILD_CHAIN",
                "version": version
            }]
        },
        "components": components
    });

    serde_json::to_string_pretty(&bom).unwrap_or_else(|_| "{}".to_string())
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manifest_has_unique_build_ids() {
        let a = BuildManifest::new(
            vec!["origami-fe".to_string()],
            "abc123",
            "7.0.0",
            "R.K. Girdhari",
        );
        let b = BuildManifest::new(
            vec!["origami-fe".to_string()],
            "abc123",
            "7.0.0",
            "R.K. Girdhari",
        );
        assert_ne!(a.build_id, b.build_id, "Each build must have a unique UUID");
    }

    #[test]
    fn test_sbom_contains_all_crates() {
        let crates = vec![
            "origami-fe".to_string(),
            "accordion-be".to_string(),
            "krypt-db".to_string(),
        ];
        let manifest = BuildManifest::new(crates.clone(), "deadbeef", "7.0.0", "HCC");
        for name in &crates {
            assert!(
                manifest.sbom_json.contains(name.as_str()),
                "SBOM must list crate '{name}'"
            );
        }
    }

    #[test]
    fn test_provenance_bundle_roundtrip() {
        let manifest = BuildManifest::new(
            vec!["krypt-db".to_string()],
            "merkle_root_hex",
            "7.0.0",
            "HCC",
        );
        let bundle = ProvenanceBundle::new(manifest, "sha3_of_artifact")
            .with_ml_dsa_signature("ml_dsa_sig_hex_placeholder_for_test");

        let json = serde_json::to_string(&bundle).unwrap();
        let restored: ProvenanceBundle = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.artifact_sha3, "sha3_of_artifact");
        assert!(restored.ml_dsa_signature.is_some());
    }
}
