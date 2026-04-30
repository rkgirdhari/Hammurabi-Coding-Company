// BSM-CODE: accordion.fold.init()
// Parse .autarch.yaml → AutarchSchema (L1 schema input)
// Zero-Trace: read-only file access, no writes.

use super::types::AutarchSchema;
use std::path::Path;

/// Parse a .autarch.yaml file into an AutarchSchema.
pub fn parse_file(path: impl AsRef<Path>) -> anyhow::Result<AutarchSchema> {
    let path = path.as_ref();
    let content = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("Failed to read '{}': {e}", path.display()))?;
    parse_str(&content)
}

/// Parse a .autarch.yaml string into an AutarchSchema.
pub fn parse_str(content: &str) -> anyhow::Result<AutarchSchema> {
    serde_yaml::from_str(content)
        .map_err(|e| anyhow::anyhow!("Failed to parse .autarch.yaml: {e}"))
}

/// Locate and parse .autarch.yaml, searching from the given directory upward.
/// Returns an empty schema with a warning if not found.
pub fn find_and_parse(start_dir: impl AsRef<Path>) -> anyhow::Result<AutarchSchema> {
    let start = start_dir.as_ref();
    let candidates = [
        start.join(".autarch.yaml"),
        start.join("..").join(".autarch.yaml"),
        start.join("../..").join(".autarch.yaml"),
    ];

    for path in &candidates {
        if path.exists() {
            tracing::info!("accordion.fold.init(): found schema at {}", path.display());
            return parse_file(path);
        }
    }

    tracing::warn!("accordion.fold.init(): .autarch.yaml not found — starting with empty schema");
    Ok(AutarchSchema::default())
}
