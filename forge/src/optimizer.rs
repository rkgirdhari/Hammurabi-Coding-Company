// forge/src/optimizer.rs
// BSM-C Marker: forge.optimizer
// Namespace: forge  |  Stage: L2→L3 IR refinement
// AUTARCH Sovereign — Forge IR Optimizer (BSM-C v7.0.0)
//
// Runs five deterministic passes over an in-RAM WorkspaceSpec before write():
//
//   Pass 1 — Feature Normalization      : dedup + assert sovereignty flags
//   Pass 2 — Dead Import Elimination    : remove imports with no backing dep
//   Pass 3 — File Deduplication         : last-write-wins on path collision
//   Pass 4 — Note Deduplication         : remove exact-duplicate forge notes
//   Pass 5 — Constant Folding           : normalize dep specs + fold duplicate
//                                         `use` lines in generated .rs files
//
// Article VIII — no panics; Optimizer never mutates outside WorkspaceSpec.
// Zero-Trace   — WorkspaceSpec stays RAM-resident; no disk access here.

use crate::workspace::{FileSpec, WorkspaceSpec};

// ── Optimization report ───────────────────────────────────────────────────────

/// Summary of items removed or folded across all optimization passes.
#[derive(Debug, Default, Clone)]
pub struct OptimizeReport {
    /// Dead imports removed (no backing dependency — Pass 2).
    pub dead_imports_removed: usize,
    /// File entries removed due to duplicate path (Pass 3).
    pub duplicate_files_removed: usize,
    /// Duplicate forge notes removed (Pass 4).
    pub duplicate_notes_removed: usize,
    /// Duplicate feature flags removed (Pass 1).
    pub duplicate_features_removed: usize,
    /// Dep-spec whitespace normalizations + duplicate `use` line folds (Pass 5).
    pub constant_folds_applied: usize,
}

impl OptimizeReport {
    /// `true` when at least one optimization was applied.
    pub fn any_change(&self) -> bool {
        self.dead_imports_removed        > 0
        || self.duplicate_files_removed  > 0
        || self.duplicate_notes_removed  > 0
        || self.duplicate_features_removed > 0
        || self.constant_folds_applied   > 0
    }

    /// Total optimizations across all passes.
    pub fn total(&self) -> usize {
        self.dead_imports_removed
            + self.duplicate_files_removed
            + self.duplicate_notes_removed
            + self.duplicate_features_removed
            + self.constant_folds_applied
    }
}

impl std::fmt::Display for OptimizeReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Forge optimizer: {} total ({} dead imports, {} dup files, \
             {} dup notes, {} dup features, {} folds)",
            self.total(),
            self.dead_imports_removed,
            self.duplicate_files_removed,
            self.duplicate_notes_removed,
            self.duplicate_features_removed,
            self.constant_folds_applied,
        )
    }
}

// ── Optimizer ─────────────────────────────────────────────────────────────────

/// Forge IR optimizer — runs deterministic passes over an in-RAM [`WorkspaceSpec`].
///
/// Call [`Optimizer::optimize()`] after all BSM-C markers have been applied
/// and before [`Compiler::write()`] serialises the workspace to disk.
///
/// All passes are idempotent — running the optimizer twice produces the same
/// result as running it once.
pub struct Optimizer;

impl Optimizer {
    pub fn new() -> Self { Self }

    /// Run all five optimization passes over `workspace`.
    ///
    /// Returns an [`OptimizeReport`] summarising every change made.
    pub fn optimize(&self, workspace: &mut WorkspaceSpec) -> OptimizeReport {
        let mut report = OptimizeReport::default();

        // Order matters: feature normalization first (Pass 1) ensures the
        // dependency set is canonical before import DCE (Pass 2) runs.
        report.duplicate_features_removed  += self.pass1_normalize_features(workspace);
        report.dead_imports_removed        += self.pass2_eliminate_dead_imports(workspace);
        report.duplicate_files_removed     += self.pass3_deduplicate_files(workspace);
        report.duplicate_notes_removed     += self.pass4_deduplicate_notes(workspace);
        report.constant_folds_applied      += self.pass5_fold_constants(workspace);

        if report.any_change() {
            tracing::debug!(
                bsm_code  = "forge.optimizer.complete",
                workspace = %workspace.project_name,
                total     = report.total(),
                "{report}"
            );
        }

        report
    }
}

// ── Pass 1 — Feature Normalization ────────────────────────────────────────────

impl Optimizer {
    /// Deduplicate feature flags and assert sovereignty requirements.
    ///
    /// BSM-C v7.0.0 mandates `zero-trace` and `no-telemetry` on every
    /// sovereign workspace.  Missing flags are silently restored.
    fn pass1_normalize_features(&self, ws: &mut WorkspaceSpec) -> usize {
        let before = ws.features.len();

        // Dedup while preserving insertion order.
        let mut seen  = std::collections::HashSet::new();
        ws.features.retain(|f| seen.insert(f.clone()));

        // Assert mandatory sovereignty flags.
        for required in &["zero-trace", "no-telemetry"] {
            if !ws.features.iter().any(|f| f == required) {
                ws.features.push(required.to_string());
            }
        }

        before.saturating_sub(ws.features.len())
    }
}

// ── Pass 2 — Dead Import Elimination (DCE) ────────────────────────────────────

/// Crate name in `extra_dependencies` that backs a given Rust module prefix.
///
/// Returns `None` for imports whose crate is always available as a sovereign
/// default (tokio, serde, anyhow, etc.) — those are never dead.
fn backing_dep(module_prefix: &str) -> Option<&'static str> {
    match module_prefix {
        "krypt_db"     => Some("krypt-db"),
        "ramgenie"     => Some("ramgenie"),
        "autarch_core" => Some("autarch-core"),
        "accordion_be" => Some("accordion-be"),
        "genesis_lib"  => Some("genesis"),
        "genesis"      => Some("genesis"),
        "monitor"      => Some("monitor"),
        "crucible"     => Some("crucible"),
        "autarch_ide"  => Some("autarch-ide"),
        "forge"        => Some("forge"),
        "highway"      => Some("highway"),
        "sdbp"         => Some("sdbp"),
        "eduba_library"=> Some("eduba-library"),
        "soul_garden"  => Some("soul-garden"),
        // Standard sovereign defaults — never dead.
        "tokio" | "serde" | "serde_json" | "anyhow" | "thiserror"
        | "tracing" | "tracing_subscriber" | "std" | "core" | "alloc" => None,
        _ => None, // Unknown — conservative: keep it.
    }
}

impl Optimizer {
    /// Remove imports whose declared crate has no corresponding entry in
    /// `extra_dependencies`.
    ///
    /// An import is "live" when its crate prefix either:
    /// - Is a sovereign default (tokio, serde, …), **or**
    /// - Has a matching entry in `extra_dependencies`.
    ///
    /// Imports whose prefix is unknown to `backing_dep()` are kept to avoid
    /// false positives (conservative DCE).
    fn pass2_eliminate_dead_imports(&self, ws: &mut WorkspaceSpec) -> usize {
        let dep_names: std::collections::HashSet<&str> =
            ws.extra_dependencies.iter().map(|(n, _)| n.as_str()).collect();

        let before = ws.imports.len();
        ws.imports.retain(|import| {
            let prefix = import.split("::").next().unwrap_or("").trim();
            match backing_dep(prefix) {
                None        => true,               // sovereign default or unknown — keep
                Some(dep)   => dep_names.contains(dep), // live only if dep is present
            }
        });
        before.saturating_sub(ws.imports.len())
    }
}

// ── Pass 3 — File Deduplication ───────────────────────────────────────────────

impl Optimizer {
    /// When two [`FileSpec`] entries share the same path, retain only the last
    /// one (last-write-wins — matches Forge's progressive-override semantics).
    fn pass3_deduplicate_files(&self, ws: &mut WorkspaceSpec) -> usize {
        let before = ws.files.len();

        // Walk in reverse; keep the first occurrence of each path from the end.
        let mut seen = std::collections::HashSet::new();
        let mut deduped: Vec<FileSpec> = Vec::with_capacity(ws.files.len());

        for file in ws.files.drain(..).rev() {
            if seen.insert(file.path.clone()) {
                deduped.push(file);
            }
        }

        // Restore original order (we collected in reverse).
        deduped.reverse();
        ws.files = deduped;

        before.saturating_sub(ws.files.len())
    }
}

// ── Pass 4 — Note Deduplication ───────────────────────────────────────────────

impl Optimizer {
    /// Remove exact-duplicate forge notes while preserving insertion order.
    fn pass4_deduplicate_notes(&self, ws: &mut WorkspaceSpec) -> usize {
        let before = ws.notes.len();
        let mut seen = std::collections::HashSet::new();
        ws.notes.retain(|n| seen.insert(n.clone()));
        before.saturating_sub(ws.notes.len())
    }
}

// ── Pass 5 — Constant Folding ─────────────────────────────────────────────────

impl Optimizer {
    /// Two constant-folding sub-passes:
    ///
    /// **5a — Dep-spec normalization:** Canonicalise whitespace in
    /// `extra_dependencies` spec strings (`{path=` → `{ path = `).
    ///
    /// **5b — `use`-line deduplication in generated `.rs` files:** Emitted
    /// Rust source may contain identical `use` lines from multiple marker
    /// applications.  Duplicate lines are folded into a single occurrence
    /// while preserving order and non-`use` content.
    fn pass5_fold_constants(&self, ws: &mut WorkspaceSpec) -> usize {
        let mut folds = 0;

        // 5a: Dep-spec whitespace normalization.
        for (_, spec) in &mut ws.extra_dependencies {
            let normalised = normalise_dep_spec(spec);
            if *spec != normalised {
                *spec = normalised;
                folds += 1;
            }
        }

        // 5b: Duplicate `use` folding in .rs files.
        for file in &mut ws.files {
            if !file.path.ends_with(".rs") {
                continue;
            }
            let folded = fold_use_lines(&file.content);
            if folded != file.content {
                let removed = file.content.lines().count()
                    .saturating_sub(folded.lines().count());
                folds += removed;
                file.content = folded;
            }
        }

        folds
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Normalise common dep-spec whitespace variants to the canonical form.
///
/// `{path="../krypt-db"}` → `{ path = "../krypt-db" }`
fn normalise_dep_spec(spec: &str) -> String {
    // Already canonical?
    if spec.starts_with("{ path = ") || spec.starts_with("\"") {
        return spec.to_string();
    }
    // Compact form without spaces.
    if let Some(stripped) = spec
        .trim()
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
    {
        let inner = stripped.trim();
        if let Some(path_val) = inner.strip_prefix("path=") {
            return format!("{{ path = {path_val} }}");
        }
        if let Some(path_val) = inner.strip_prefix("path =") {
            return format!("{{ path = {} }}", path_val.trim());
        }
    }
    spec.to_string()
}

/// Deduplicate top-level `use` lines within a Rust source string.
///
/// Non-`use` lines are left in place. The first occurrence of each `use`
/// statement is kept; subsequent identical lines are removed.
fn fold_use_lines(source: &str) -> String {
    let mut seen_uses: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(source.lines().count());

    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("use ") {
            if seen_uses.insert(trimmed) {
                out.push(line); // first occurrence — keep
            }
            // duplicate — silently fold
        } else {
            out.push(line); // non-use — always keep
        }
    }

    let mut result = out.join("\n");
    // Preserve trailing newline if the original had one.
    if source.ends_with('\n') {
        result.push('\n');
    }
    result
}

// ── Default ───────────────────────────────────────────────────────────────────

impl Default for Optimizer {
    fn default() -> Self { Self::new() }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn base_workspace() -> WorkspaceSpec {
        WorkspaceSpec::new("sovereign-app", &PathBuf::from("/tmp"))
    }

    // ── Pass 1: Feature normalization ─────────────────────────────────────────

    #[test]
    fn pass1_removes_duplicate_features() {
        let mut ws = base_workspace();
        ws.features.push("zero-trace".to_string());  // duplicate
        ws.features.push("custom-feat".to_string());
        ws.features.push("custom-feat".to_string()); // duplicate
        let opt = Optimizer::new();
        let rep = opt.optimize(&mut ws);
        assert!(rep.duplicate_features_removed >= 2);
        assert!(ws.features.iter().filter(|f| f.as_str() == "zero-trace").count() == 1);
        assert!(ws.features.iter().filter(|f| f.as_str() == "custom-feat").count() == 1);
    }

    #[test]
    fn pass1_restores_mandatory_sovereignty_flags() {
        let mut ws = base_workspace();
        ws.features.retain(|f| f != "zero-trace");
        Optimizer::new().optimize(&mut ws);
        assert!(ws.features.contains(&"zero-trace".to_string()));
        assert!(ws.features.contains(&"no-telemetry".to_string()));
    }

    // ── Pass 2: Dead import elimination ───────────────────────────────────────

    #[test]
    fn pass2_keeps_live_import() {
        let mut ws = base_workspace();
        ws.extra_dependencies.push(("krypt-db".to_string(), "{ path = \"../krypt-db\" }".to_string()));
        ws.imports.push("krypt_db::KryptDb".to_string());
        let rep = Optimizer::new().optimize(&mut ws);
        assert_eq!(rep.dead_imports_removed, 0);
        assert!(ws.imports.contains(&"krypt_db::KryptDb".to_string()));
    }

    #[test]
    fn pass2_removes_dead_import() {
        let mut ws = base_workspace();
        // Add import but NOT the backing dep.
        ws.imports.push("krypt_db::KryptDb".to_string());
        let rep = Optimizer::new().optimize(&mut ws);
        assert_eq!(rep.dead_imports_removed, 1);
        assert!(ws.imports.is_empty());
    }

    #[test]
    fn pass2_keeps_sovereign_default_imports() {
        let mut ws = base_workspace();
        ws.imports.push("tokio::sync::Mutex".to_string());
        ws.imports.push("serde::Serialize".to_string());
        Optimizer::new().optimize(&mut ws);
        assert_eq!(ws.imports.len(), 2);
    }

    // ── Pass 3: File deduplication ────────────────────────────────────────────

    #[test]
    fn pass3_deduplicates_files_keeps_last() {
        let mut ws = base_workspace();
        ws.files.push(FileSpec { path: "src/lib.rs".to_string(), content: "// first".to_string() });
        ws.files.push(FileSpec { path: "src/lib.rs".to_string(), content: "// second".to_string() });
        let rep = Optimizer::new().optimize(&mut ws);
        assert!(rep.duplicate_files_removed >= 1);
        let lib = ws.files.iter().find(|f| f.path == "src/lib.rs").unwrap();
        assert_eq!(lib.content, "// second");
    }

    // ── Pass 4: Note deduplication ────────────────────────────────────────────

    #[test]
    fn pass4_removes_duplicate_notes() {
        let mut ws = base_workspace();
        ws.notes.push("krypt-db: AES-256-GCM".to_string());
        ws.notes.push("krypt-db: AES-256-GCM".to_string());
        let rep = Optimizer::new().optimize(&mut ws);
        assert_eq!(rep.duplicate_notes_removed, 1);
        assert_eq!(ws.notes.iter().filter(|n| n.contains("krypt-db")).count(), 1);
    }

    // ── Pass 5: Constant folding ───────────────────────────────────────────────

    #[test]
    fn pass5_normalises_compact_dep_spec() {
        let spec = r#"{path="../krypt-db"}"#;
        let norm = normalise_dep_spec(spec);
        assert_eq!(norm, r#"{ path = "../krypt-db" }"#);
    }

    #[test]
    fn pass5_leaves_canonical_dep_spec_unchanged() {
        let spec = r#"{ path = "../krypt-db" }"#;
        assert_eq!(normalise_dep_spec(spec), spec);
    }

    #[test]
    fn pass5_folds_duplicate_use_lines() {
        let src = "use krypt_db::KryptDb;\nuse krypt_db::KryptDb;\nfn main() {}\n";
        let folded = fold_use_lines(src);
        let use_count = folded.lines().filter(|l| l.trim().starts_with("use ")).count();
        assert_eq!(use_count, 1);
        assert!(folded.contains("fn main()"));
    }

    #[test]
    fn pass5_preserves_distinct_use_lines() {
        let src = "use krypt_db::KryptDb;\nuse tokio::sync::Mutex;\nfn main() {}\n";
        let folded = fold_use_lines(src);
        assert_eq!(folded.lines().filter(|l| l.trim().starts_with("use ")).count(), 2);
    }

    #[test]
    fn optimizer_is_idempotent() {
        let mut ws = base_workspace();
        ws.notes.push("duplicate note".to_string());
        ws.notes.push("duplicate note".to_string());
        ws.features.push("zero-trace".to_string());

        let opt = Optimizer::new();
        let rep1 = opt.optimize(&mut ws);
        let rep2 = opt.optimize(&mut ws);

        // Second pass must find nothing left to optimize.
        assert_eq!(rep2.total(), 0, "optimizer must be idempotent: {rep2}");
        let _ = rep1; // first pass removed items
    }

    #[test]
    fn optimize_report_display() {
        let rep = OptimizeReport {
            dead_imports_removed:       2,
            duplicate_files_removed:    1,
            duplicate_notes_removed:    3,
            duplicate_features_removed: 1,
            constant_folds_applied:     4,
        };
        let s = rep.to_string();
        assert!(s.contains("11 total"));
        assert!(s.contains("2 dead imports"));
    }
}
