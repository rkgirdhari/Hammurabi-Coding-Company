// Forge Compiler
// BSM-C Marker: forge.compile()
//
// Translates L2 BSM markers (CrystalOutput) into L3 stack bindings
// (WorkspaceSpec). The WorkspaceSpec is an in-RAM description of the
// sovereign Rust workspace that Forge will generate.
//
// Pipeline position: L2 (BSM markers) → L3 (Rust workspace)
//
// Zero-Trace: GeneratedWorkspace is RAM-resident until write() is called.
// Article III: no external toolchain dependencies beyond `rustc`.
// Article VIII: ForgeError returned on failures, never panic.

use std::path::PathBuf;
use thiserror::Error;
use autarch_core::bsm_c::crystal::{BsmMarker, CrystalOutput};
use crate::manifest::{ForgeManifest, ManifestEntry};
use crate::workspace::{CrateSpec, WorkspaceSpec};

#[derive(Error, Debug)]
pub enum ForgeError {
    #[error("No BSM markers to compile — run bsm_c.crystallize() first")]
    EmptyMarkers,
    #[error("IO error writing workspace: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Forge compiler — transforms CrystalOutput (L2) into WorkspaceSpec (L3).
pub struct Compiler {
    /// Base directory for generated workspace output
    pub output_dir: PathBuf,
}

impl Compiler {
    pub fn new(output_dir: impl Into<PathBuf>) -> Self {
        Self { output_dir: output_dir.into() }
    }

    /// Compile L2 BSM markers into an L3 WorkspaceSpec.
    /// BSM-C Marker: forge.compile()
    pub fn compile(
        &self,
        crystal: &CrystalOutput,
        project_name: &str,
    ) -> Result<WorkspaceSpec, ForgeError> {
        if crystal.markers.is_empty() {
            return Err(ForgeError::EmptyMarkers);
        }

        let mut workspace = WorkspaceSpec::new(project_name, &self.output_dir);
        workspace.crystal_hash = crystal.crystal_hash.clone();

        for marker in &crystal.markers {
            self.apply_marker(marker, &mut workspace);
        }

        tracing::info!(
            "Forge compiled {} markers → workspace '{}' ({} files, {} deps)",
            crystal.markers.len(),
            project_name,
            workspace.files.len(),
            workspace.extra_dependencies.len(),
        );

        Ok(workspace)
    }

    /// Write the workspace to disk and return a tamper-evident ForgeManifest.
    ///
    /// Computes SHA-3-256 of every file's content at write time.  The returned
    /// `ForgeManifest.manifest_hash` covers all entries atomically — any
    /// post-write file modification is detectable via `manifest.verify()`.
    ///
    /// BSM-C Marker: forge.manifest.seal()
    pub fn write_with_manifest(&self, workspace: &WorkspaceSpec) -> Result<ForgeManifest, ForgeError> {
        use std::fs;

        let base = &workspace.root_path;
        fs::create_dir_all(base)?;

        let mut entries: Vec<ManifestEntry> = Vec::new();

        // Cargo.toml
        let cargo_content = workspace.generate_cargo_toml();
        fs::write(base.join("Cargo.toml"), &cargo_content)?;
        entries.push(ManifestEntry::from_content("Cargo.toml", &cargo_content));

        // Source files
        for file in &workspace.files {
            let path = base.join(&file.path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, &file.content)?;
            entries.push(ManifestEntry::from_content(&file.path, &file.content));
        }

        // spec.bs — BSM-C crystal provenance file
        if !workspace.files.iter().any(|f| f.path == "spec.bs") {
            let spec = generate_spec_bs(
                &workspace.project_name,
                &workspace.extra_dependencies,
                &workspace.crystal_hash,
            );
            fs::write(base.join("spec.bs"), &spec)?;
            entries.push(ManifestEntry::from_content("spec.bs", &spec));
        }

        tracing::info!(
            "Forge wrote {} files to {} — manifest sealed",
            entries.len(),
            base.display()
        );

        Ok(ForgeManifest::new(
            &workspace.project_name,
            base.to_string_lossy().as_ref(),
            &workspace.crystal_hash,
            entries,
        ))
    }

    /// Write the generated workspace to disk.
    ///
    /// Delegates to `write_with_manifest()`; discards the manifest.
    /// Prefer `write_with_manifest()` when provenance tracking is required.
    pub fn write(&self, workspace: &WorkspaceSpec) -> Result<(), ForgeError> {
        self.write_with_manifest(workspace).map(|_| ())
    }

    // ── Marker application ────────────────────────────────────────────────────

    fn apply_marker(&self, marker: &BsmMarker, workspace: &mut WorkspaceSpec) {
        match marker.domain.as_str() {
            "krypt" => self.apply_krypt(marker, workspace),
            "forge" => self.apply_forge(marker, workspace),
            "monitor" => self.apply_monitor(marker, workspace),
            "crucible" => self.apply_crucible(marker, workspace),
            "genesis" => self.apply_genesis(marker, workspace),
            "ramgenie" => self.apply_ramgenie(marker, workspace),
            "bsm_c" => self.apply_bsm_c(marker, workspace),
            "memory" => {
                workspace.add_note("RAMemory: code patterns stored in process RAM (Zero-Trace)");
                workspace.add_dependency("ramgenie", "{ path = \"../ramgenie\" }");
            }
            "sovereignty" => {
                workspace.add_feature("zero-trace");
                workspace.add_feature("no-telemetry");
                workspace.add_note(&format!(
                    "sovereignty.{}: Article I — sovereign identity asserted",
                    marker.action
                ));
            }
            _ => {
                tracing::debug!("Forge: unknown marker domain '{}' — skipped", marker.domain);
            }
        }
    }

    fn apply_krypt(&self, _marker: &BsmMarker, workspace: &mut WorkspaceSpec) {
        workspace.add_dependency("krypt-db", "{ path = \"../krypt-db\" }");
        workspace.add_import("krypt_db::{KryptDb, ZeroTraceSession}");
        workspace.add_note("krypt-db: AES-256-GCM encrypted storage, Argon2id KDF");
        // Inject krypt init snippet into lib.rs usage comment
        workspace.add_file(
            "src/storage.rs",
            generate_krypt_storage_stub(),
        );
    }

    fn apply_forge(&self, marker: &BsmMarker, workspace: &mut WorkspaceSpec) {
        let target = marker.params.get("target").map(|s| s.as_str()).unwrap_or("axum");
        match target {
            "tauri" => {
                workspace.add_crate(CrateSpec::tauri_frontend());
                workspace.add_dependency(
                    "origami-fe",
                    "{ path = \"../origami-fe/src-tauri\" }",
                );
                workspace.add_note("origami-fe: Tauri desktop shell, Rust-native UI");
            }
            "axum" => {
                workspace.add_crate(CrateSpec::axum_backend());
                workspace.add_dependency("accordion-be", "{ path = \"../accordion-be\" }");
                workspace.add_note("accordion-be: Axum 0.7 REST backend, Tower middleware");
            }
            _ => {}
        }
    }

    fn apply_monitor(&self, _marker: &BsmMarker, workspace: &mut WorkspaceSpec) {
        workspace.add_dependency("monitor", "{ path = \"../monitor\" }");
        workspace.add_feature("zero-trace");
        workspace.add_note("monitor: eBPF/userspace Zero-Trace runtime enforcement (Article II)");
    }

    fn apply_crucible(&self, _marker: &BsmMarker, workspace: &mut WorkspaceSpec) {
        workspace.add_note("crucible: Nine Gates validation — run before every release (Article IV)");
    }

    fn apply_genesis(&self, _marker: &BsmMarker, workspace: &mut WorkspaceSpec) {
        workspace.add_dependency("genesis", "{ path = \"../genesis\" }");
        workspace.add_note("genesis: ML-DSA-65 + SHA-3-256 signing + Merkle audit log (Article IX, NIST FIPS 204/202)");
    }

    fn apply_ramgenie(&self, _marker: &BsmMarker, workspace: &mut WorkspaceSpec) {
        workspace.add_dependency("ramgenie", "{ path = \"../ramgenie\" }");
        workspace.add_import("ramgenie::{IntentParser, RAMemory}");
    }

    fn apply_bsm_c(&self, _marker: &BsmMarker, workspace: &mut WorkspaceSpec) {
        workspace.add_dependency("autarch-core", "{ path = \"../autarch-core\" }");
        workspace.add_import("autarch_core::{BsmCCompiler, CrystalEngine}");
    }
}

// ── Template generators ───────────────────────────────────────────────────────

fn generate_krypt_storage_stub() -> String {
    r#"// storage.rs — Krypt.DB integration
// Generated by Forge (BSM-C v7.0.0)
// AES-256-GCM encrypted storage + Argon2id key derivation
// Zero-Trace: RAM-only session, auto-wipe on drop (Article II)

use krypt_db::{KryptDb, ZeroTraceSession};

/// Initialize encrypted storage with a master password.
pub async fn init_storage(password: &[u8]) -> anyhow::Result<KryptDb> {
    // None = in-memory SQLite (Zero-Trace mode)
    // Some("path.db") = persistent file (requires Article II review)
    KryptDb::init(password, None).await
}
"#
    .to_string()
}

fn generate_spec_bs(project_name: &str, deps: &[(String, String)], crystal_hash: &str) -> String {
    let ns = project_name.replace('-', "_");
    let mut src = format!(
        "// {project_name} — BSM-C Spec (Generated by Forge v7.0.0)\n\
         // Namespace: {project_name}\n\
         // Zero-Trace: true\n\
         // Crystal-Hash: {crystal_hash}\n\n"
    );
    src.push_str(&format!(
        "namespace {ns} {{\n  version: \"7.0.0\"\n  zero_trace: true\n  crystal_hash: \"{crystal_hash}\"\n}}\n\n"
    ));

    src.push_str(&format!(
        "intent forge_compile {{\n  raw: \"forge.compile() — generated workspace\"\n  namespace: \"{ns}\"\n  sovereign: \"zero-trace\"\n}}\n\n"
    ));

    for (dep, _) in deps {
        let intent_name = dep.replace('-', "_");
        src.push_str(&format!(
            "intent use_{intent_name} {{\n  raw: \"{dep} dependency integrated\"\n  namespace: \"{ns}\"\n  sovereign: \"zero-trace\"\n}}\n\n"
        ));
    }

    src.push_str(
        "intent validate_nine_gates {\n  raw: \"crucible.validate() — Nine Gates\"\n  namespace: \"nine-gates\"\n  sovereign: \"zero-trace\"\n}\n\n"
    );
    src.push_str(
        "intent sign_genesis {\n  raw: \"genesis.sign() — ML-DSA-65+SHA3 + Merkle\"\n  namespace: \"genesis\"\n  sovereign: \"zero-trace\"\n}\n"
    );

    src
}

#[cfg(test)]
mod tests {
    use super::*;
    use autarch_core::bsm_c::crystal::CrystalEngine;

    #[test]
    fn test_compile_full_stack() {
        let crystal = CrystalEngine::crystallize(
            "database: krypt.db\nbackend: axum\nfrontend: tauri\nllm: venice-ai"
        );
        let compiler = Compiler::new(std::env::temp_dir());
        let workspace = compiler.compile(&crystal, "test-sovereign-app").unwrap();

        assert!(!workspace.files.is_empty());
        assert!(workspace.extra_dependencies.iter().any(|(n, _)| n == "krypt-db"));
        assert!(workspace.extra_dependencies.iter().any(|(n, _)| n == "genesis"));
    }

    #[test]
    fn test_empty_markers_returns_error() {
        use autarch_core::bsm_c::crystal::CrystalOutput;
        let empty = CrystalOutput {
            markers: vec![],
            sovereignty_score: 0.0,
            zero_trace: false,
            bsm_source: String::new(),
            crystal_hash: String::new(),
        };
        let compiler = Compiler::new(std::env::temp_dir());
        assert!(matches!(compiler.compile(&empty, "test"), Err(ForgeError::EmptyMarkers)));
    }

    #[test]
    fn test_cargo_toml_has_sovereignty_features() {
        let crystal = CrystalEngine::crystallize("Create a sovereign app");
        let compiler = Compiler::new(std::env::temp_dir());
        let workspace = compiler.compile(&crystal, "my-sovereign-app").unwrap();
        let toml = workspace.generate_cargo_toml();
        assert!(toml.contains("zero-trace"));
        assert!(toml.contains("no-telemetry"));
        assert!(toml.contains("hardware-keys"));
    }
}
