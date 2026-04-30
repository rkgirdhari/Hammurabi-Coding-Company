// RAMemory — Rapid Code Recollection System
// BSM-C Marker: memory.recall()
//
// Stores AUTARCH sovereign code patterns in process RAM.
// Sub-millisecond recall via inverted tag index.
//
// Zero-Trace: all data is RAM-resident, never written to disk (Article II).
// Why no vector DB: eliminates external dependency (Article III sovereignty).
// Patterns are seeded from built-in sovereign templates at startup.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodePattern {
    pub id: String,
    pub namespace: String,
    pub description: String,
    pub template: String,
    pub tags: Vec<String>,
    pub usage_count: usize,
}

/// RAM-resident code pattern library.
/// All AUTARCH sovereign idioms are pre-seeded at construction.
pub struct RAMemory {
    patterns: HashMap<String, CodePattern>,
    /// Inverted index: tag → [pattern_id, ...] for O(1) tag lookup
    tag_index: HashMap<String, Vec<String>>,
}

impl RAMemory {
    pub fn new() -> Self {
        let mut mem = Self {
            patterns: HashMap::new(),
            tag_index: HashMap::new(),
        };
        mem.seed_sovereign_patterns();
        mem
    }

    /// Store a new code pattern in RAM.
    pub fn remember(&mut self, pattern: CodePattern) {
        for tag in &pattern.tags {
            self.tag_index
                .entry(tag.clone())
                .or_default()
                .push(pattern.id.clone());
        }
        self.patterns.insert(pattern.id.clone(), pattern);
    }

    /// Recall patterns matching a query string.
    /// Matches against namespace, description, and tags.
    /// Returns results sorted by usage_count descending.
    /// BSM-C Marker: memory.recall()
    pub fn recall(&self, query: &str) -> Vec<&CodePattern> {
        let q = query.to_lowercase();
        let mut results: Vec<&CodePattern> = self
            .patterns
            .values()
            .filter(|p| {
                p.namespace.to_lowercase().contains(&q)
                    || p.description.to_lowercase().contains(&q)
                    || p.tags.iter().any(|t| t.to_lowercase().contains(&q))
            })
            .collect();
        results.sort_by(|a, b| b.usage_count.cmp(&a.usage_count));
        results
    }

    /// Recall patterns by exact tag.
    pub fn recall_by_tag(&self, tag: &str) -> Vec<&CodePattern> {
        self.tag_index
            .get(tag)
            .map(|ids| ids.iter().filter_map(|id| self.patterns.get(id)).collect())
            .unwrap_or_default()
    }

    /// Record that a pattern was used (increases recall priority).
    pub fn record_usage(&mut self, pattern_id: &str) {
        if let Some(p) = self.patterns.get_mut(pattern_id) {
            p.usage_count += 1;
        }
    }

    pub fn pattern_count(&self) -> usize {
        self.patterns.len()
    }

    // ── Sovereign pattern seed data ──────────────────────────────────────────

    fn seed_sovereign_patterns(&mut self) {
        let patterns = vec![
            CodePattern {
                id: "axum-zero-trace-handler".to_string(),
                namespace: "accordion-be".to_string(),
                description: "Axum handler with Zero-Trace enforcement via ConstitutionLayer"
                    .to_string(),
                template: r#"
async fn sovereign_handler(Json(req): Json<Request>) -> Json<Response> {
    constitution::enforce(Article::II, true)?;
    // handler logic here — no localStorage, no tracking
    Json(Response { success: true })
}"#
                .to_string(),
                tags: vec![
                    "axum".to_string(),
                    "handler".to_string(),
                    "zero-trace".to_string(),
                    "constitution".to_string(),
                ],
                usage_count: 0,
            },
            CodePattern {
                id: "krypt-db-init".to_string(),
                namespace: "krypt-db".to_string(),
                description: "Initialize KryptDB with Argon2id key derivation, RAM-only session"
                    .to_string(),
                template: r#"
let db = KryptDb::init(password.as_bytes(), None).await?;
// db.session is ZeroTraceSession — auto-wipes on drop
"#
                .to_string(),
                tags: vec![
                    "krypt-db".to_string(),
                    "encryption".to_string(),
                    "init".to_string(),
                    "argon2id".to_string(),
                ],
                usage_count: 0,
            },
            CodePattern {
                id: "bsm-c-compile".to_string(),
                namespace: "bsm-c".to_string(),
                description: "Full BSM-C L0→L4 compile pipeline in Rust".to_string(),
                template: r#"
let mut compiler = BsmCCompiler::new_rust();
let output = compiler.compile(source)?;
println!("// {}", output.bsm_code_marker);
"#
                .to_string(),
                tags: vec![
                    "bsm-c".to_string(),
                    "compile".to_string(),
                    "pipeline".to_string(),
                    "l0-l4".to_string(),
                ],
                usage_count: 0,
            },
            CodePattern {
                id: "zero-trace-session".to_string(),
                namespace: "krypt-db".to_string(),
                description: "ZeroTraceSession — auto-wipes auth token from RAM on drop"
                    .to_string(),
                template: r#"
let mut session = ZeroTraceSession::new();
session.set_auth_token(token);
// token is auto-wiped when session is dropped (zeroize)
"#
                .to_string(),
                tags: vec![
                    "session".to_string(),
                    "zero-trace".to_string(),
                    "ram-only".to_string(),
                    "zeroize".to_string(),
                ],
                usage_count: 0,
            },
            CodePattern {
                id: "constitution-enforce".to_string(),
                namespace: "constitution".to_string(),
                description:
                    "Enforce a Constitution Article — returns SovereignError, never panics"
                        .to_string(),
                template: r#"
// Article VIII: violations return Result<_, SovereignError>, never panic!
constitution::enforce(Article::II, !uses_tracking)?;
"#
                .to_string(),
                tags: vec![
                    "constitution".to_string(),
                    "enforce".to_string(),
                    "sovereignty".to_string(),
                    "article".to_string(),
                ],
                usage_count: 0,
            },
            CodePattern {
                id: "nine-gates-validate".to_string(),
                namespace: "crucible".to_string(),
                description: "Run all Nine Gates validation on a project directory".to_string(),
                template: r#"
let runner = GateRunner::new("./", false);
let report = runner.run_all().await?;
if !report.all_passed() {
    eprintln!("Sovereignty score: {:.0}%", report.sovereignty_score);
    std::process::exit(1);
}
"#
                .to_string(),
                tags: vec![
                    "crucible".to_string(),
                    "validate".to_string(),
                    "nine-gates".to_string(),
                    "sovereignty".to_string(),
                ],
                usage_count: 0,
            },
            CodePattern {
                id: "genesis-sign".to_string(),
                namespace: "genesis".to_string(),
                description:
                    "Sign an artifact with ML-DSA-65 and append to Merkle audit log (NIST FIPS 204)"
                        .to_string(),
                template: r#"
let signer = Signer::new("hcc@hammurabicodingcompany.com");
let sig = signer.sign_artifact(artifact_path)?;
let mut log = MerkleLog::open(Path::new("genesis-log.json"))?;
log.append(&sig.artifact_path, &sig.sha256, "4.0.0")?;
println!("Merkle root: {:?}", log.root());
"#
                .to_string(),
                tags: vec![
                    "genesis".to_string(),
                    "sign".to_string(),
                    "merkle".to_string(),
                    "ml-dsa-65".to_string(),
                ],
                usage_count: 0,
            },
            CodePattern {
                id: "tauri-command-sovereign".to_string(),
                namespace: "origami-fe".to_string(),
                description: "Tauri command with Zero-Trace enforcement — no localStorage"
                    .to_string(),
                template: r#"
#[tauri::command]
pub async fn sovereign_command(input: String) -> Result<String, String> {
    // Zero-Trace: data stays in Tauri process, never in browser storage
    tracing::info!("sovereign_command called");
    Ok(format!("Processed: {input}"))
}
"#
                .to_string(),
                tags: vec![
                    "tauri".to_string(),
                    "command".to_string(),
                    "zero-trace".to_string(),
                    "origami-fe".to_string(),
                ],
                usage_count: 0,
            },
            CodePattern {
                id: "ramgenie-parse".to_string(),
                namespace: "ramgenie".to_string(),
                description: "Parse L0 intent into L1 schema with RAMGenie".to_string(),
                template: r#"
let mut parser = IntentParser::new();
let schema = parser.parse("Create a sovereign encrypted storage backend")?;
println!("Project: {}, Domain: {}", schema.project_name, schema.domain);
// Recall similar past intents from RAM
let similar = parser.recall("encrypted");
"#
                .to_string(),
                tags: vec![
                    "ramgenie".to_string(),
                    "intent".to_string(),
                    "l0-l1".to_string(),
                    "parse".to_string(),
                ],
                usage_count: 0,
            },
            CodePattern {
                id: "crystal-engine".to_string(),
                namespace: "bsm-c".to_string(),
                description: "Crystallize L1 schema YAML into L2 BSM markers".to_string(),
                template: r#"
let crystal = CrystalEngine::crystallize(schema_yaml);
println!("Sovereignty score: {:.0}%", crystal.sovereignty_score);
for marker in &crystal.markers {
    println!("  {}", marker.notation());
}
"#
                .to_string(),
                tags: vec![
                    "crystal".to_string(),
                    "bsm-c".to_string(),
                    "l1-l2".to_string(),
                    "markers".to_string(),
                ],
                usage_count: 0,
            },
        ];

        for pattern in patterns {
            self.remember(pattern);
        }

        tracing::debug!(
            "RAMemory seeded with {} sovereign patterns",
            self.patterns.len()
        );
    }
}

impl Default for RAMemory {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seeded_patterns_loaded() {
        let mem = RAMemory::new();
        assert!(
            mem.pattern_count() >= 8,
            "Expected at least 8 seeded patterns"
        );
    }

    #[test]
    fn test_recall_by_namespace() {
        let mem = RAMemory::new();
        let results = mem.recall("krypt-db");
        assert!(!results.is_empty());
        assert!(results.iter().any(|p| p.id == "krypt-db-init"));
    }

    #[test]
    fn test_recall_by_tag() {
        let mem = RAMemory::new();
        let results = mem.recall_by_tag("zero-trace");
        assert!(!results.is_empty());
    }

    #[test]
    fn test_usage_count_sorting() {
        let mut mem = RAMemory::new();
        mem.record_usage("genesis-sign");
        mem.record_usage("genesis-sign");
        let results = mem.recall("genesis");
        assert!(!results.is_empty());
        assert_eq!(results[0].id, "genesis-sign");
        assert_eq!(results[0].usage_count, 2);
    }

    #[test]
    fn test_remember_custom_pattern() {
        let mut mem = RAMemory::new();
        mem.remember(CodePattern {
            id: "custom-test".to_string(),
            namespace: "test".to_string(),
            description: "Test pattern".to_string(),
            template: "// test".to_string(),
            tags: vec!["test".to_string()],
            usage_count: 0,
        });
        assert!(mem.recall("test").iter().any(|p| p.id == "custom-test"));
    }
}
