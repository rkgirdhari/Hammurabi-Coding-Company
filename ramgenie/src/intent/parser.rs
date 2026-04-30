// RAMGenie Intent Parser
// BSM-C Marker: ramgenie.intent.parse()
//
// Stage: L0 (raw developer intent text) -> L1 (structured schema)
//
// Two modes:
//   parse()         -> deterministic heuristic parse (offline, no AI)
//   parse_with_ai() -> Venice AI-assisted parse (requires VENICE_API_KEY)
//
// Zero-Trace: parse_history is RAM-only. Nothing written to disk.
// Article VIII: no unwrap/panic in production paths.

use crate::diem_gate::{BurnCommitment, DiemGate, DiemGateError, DIEM_PER_INFERENCE};
use crate::memory::recall::CodePattern;
use highway::toll_gate::VeniceHighwayClient;
use serde::{Deserialize, Serialize};
use thiserror::Error;

const RUST_ONLY_SYSTEM_PROMPT: &str =
    "You are the AUTARCH Sovereign inference bridge. Return only raw Rust code. \
     Do not include markdown fences, prose, telemetry fields, user identifiers, or explanations.";

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Intent too short to classify (minimum 10 characters, got {0})")]
    TooShort(usize),
    #[error("Intent exceeds maximum length (10,000 chars)")]
    TooLong,
    #[error("Venice AI unavailable: {0} — heuristic parse active (offline mode)")]
    VeniceUnavailable(String),
    #[error("Schema generation failed: {0}")]
    SchemaError(String),
    #[error("Economic gate blocked inference: {0}")]
    EconomicGate(String),
}

/// L1 structured schema - output of RAMGenie intent parsing.
/// Maps to the `.autarch.yaml` schema format.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct L1Schema {
    pub project_name: String,
    pub description: String,
    /// Compilation level classification (L0-L4)
    pub intent_level: String,
    /// Inferred application domain
    pub domain: String,
    /// Sovereignty enforcement markers
    pub sovereignty_markers: Vec<String>,
    pub entities: Vec<EntityDef>,
    pub features: Vec<FeatureDef>,
    pub infrastructure: InfraSpec,
    pub zero_trace: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityDef {
    pub name: String,
    pub fields: Vec<FieldDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDef {
    pub name: String,
    pub field_type: String,
    pub unique: bool,
    pub auto: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureDef {
    pub name: String,
    pub feature_type: String,
    pub sovereign: bool,
    pub sandbox: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfraSpec {
    pub frontend: Option<String>,
    pub backend: Option<String>,
    pub database: Option<String>,
    pub llm: Option<String>,
    pub monitor: bool,
    pub genesis: bool,
}

/// RAMGenie intent parser.
/// Maintains parse history in RAM for recall (Zero-Trace: no disk writes).
pub struct IntentParser {
    /// RAM-only history for rapid recollection (Article II)
    parse_history: Vec<(String, L1Schema)>,
}

impl IntentParser {
    pub fn new() -> Self {
        Self {
            parse_history: Vec::new(),
        }
    }

    /// Wrap raw user intent in a Rust-only synthesis prompt and dispatch it
    /// through the Venice Highway bridge.
    pub async fn process_user_intent(
        client: &VeniceHighwayClient,
        raw_input: &str,
    ) -> Result<String, String> {
        let prompt = Self::build_rust_only_prompt(raw_input)?;
        client.request_inference(&prompt).await
    }

    /// Parse raw L0 intent text into an L1 schema.
    /// Fully deterministic — no external dependencies.
    /// BSM-C Marker: ramgenie.intent.parse()
    pub fn parse(&mut self, intent: &str) -> Result<L1Schema, ParseError> {
        self.parse_with_context(intent, &[])
    }

    /// Parse with recalled pattern context for schema enrichment.
    ///
    /// Called by the pipeline after `memory.recall()` — the recalled
    /// `CodePattern` slice seeds additional sovereignty markers, infra
    /// components, and features that keyword heuristics alone might miss.
    ///
    /// BSM-C Marker: ramgenie.intent.parse() + memory.recall()
    pub fn parse_with_context(
        &mut self,
        intent: &str,
        recalled: &[&CodePattern],
    ) -> Result<L1Schema, ParseError> {
        let len = intent.len();
        if len < 10 {
            return Err(ParseError::TooShort(len));
        }
        if len > 10_000 {
            return Err(ParseError::TooLong);
        }

        let mut schema = self.derive_schema(intent)?;

        // ── Enrich schema from recalled patterns ─────────────────────────────
        // Each recalled pattern may surface infra/marker signals that the
        // keyword heuristics missed.
        for pattern in recalled {
            // Namespace → sovereignty marker
            let ns_marker: Option<&str> = match pattern.namespace.as_str() {
                "krypt-db" => Some("krypt-db"),
                "genesis" => Some("genesis"),
                "crucible" => Some("nine-gates"),
                "constitution" => Some("constitution"),
                "accordion-be" => Some("axum"),
                _ => None,
            };
            if let Some(m) = ns_marker {
                let m = m.to_string();
                if !schema.sovereignty_markers.contains(&m) {
                    schema.sovereignty_markers.push(m);
                }
            }

            // Tags → infra + feature signals
            for tag in &pattern.tags {
                match tag.as_str() {
                    "axum" => {
                        schema
                            .infrastructure
                            .backend
                            .get_or_insert_with(|| "axum".to_string());
                    }
                    "origami-fe" | "egui" | "wasm" | "gui" => {
                        schema
                            .infrastructure
                            .frontend
                            .get_or_insert_with(|| "origami-fe".to_string());
                    }
                    "krypt-db" | "encryption" | "argon2id" => {
                        schema
                            .infrastructure
                            .database
                            .get_or_insert_with(|| "krypt-db".to_string());
                    }
                    "venice-ai" | "venice" => {
                        schema
                            .infrastructure
                            .llm
                            .get_or_insert_with(|| "venice-ai".to_string());
                    }
                    "nine-gates" | "crucible" => {
                        if !schema.features.iter().any(|f| f.feature_type == "crucible") {
                            schema.features.push(FeatureDef {
                                name: "nine_gates_validation".to_string(),
                                feature_type: "crucible".to_string(),
                                sovereign: true,
                                sandbox: false,
                            });
                        }
                    }
                    "genesis" | "merkle" => {
                        schema.infrastructure.genesis = true;
                    }
                    _ => {}
                }
            }
        }

        // Store in RAM for future recall — Zero-Trace (no disk write)
        self.parse_history
            .push((intent.to_string(), schema.clone()));

        tracing::info!(
            "RAMGenie parsed intent ({} chars) → project: '{}', domain: '{}' \
             [recalled: {} pattern(s)]",
            len,
            schema.project_name,
            schema.domain,
            recalled.len()
        );

        Ok(schema)
    }

    /// Parse with Venice AI assistance, gated by the DIEM Economic Gate.
    ///
    /// `gate` — optional tuple of `(&DiemGate, participant_id)`.
    ///   - `None` → dev mode, no balance check.
    ///   - `Some((gate, pid))` → gate enforces DIEM balance >= `DIEM_PER_INFERENCE`
    ///     before the Venice call fires. On success, DIEM is burned and a
    ///     `BurnCommitment` (SHA-3-256 tamper-evident record) is returned.
    ///
    /// BSM-C Tokenomic Law v7.0.0:
    ///   Inference is PURCHASED work, not earned work.
    ///   DIEM is the compute credit — stake VVV in SDBP to mint DIEM.
    ///
    /// Falls back to deterministic parse if VENICE_API_KEY is absent or
    /// the request fails — no panics, no blocking errors (Article VIII).
    pub async fn parse_with_ai(
        &mut self,
        intent: &str,
        gate: Option<(&DiemGate, &str)>,
    ) -> Result<(L1Schema, Option<BurnCommitment>), ParseError> {
        let len = intent.len();
        if len < 10 {
            return Err(ParseError::TooShort(len));
        }
        if len > 10_000 {
            return Err(ParseError::TooLong);
        }

        // DIEM Economic Gate (pre-flight balance check).
        // Must happen BEFORE any HTTP call to Venice AI.
        let reservation = if let Some((g, pid)) = gate {
            match g.check_and_reserve(pid, DIEM_PER_INFERENCE) {
                Ok(r) => Some(r),
                Err(DiemGateError::InsufficientComputeFunds {
                    available,
                    required,
                }) => {
                    return Err(ParseError::EconomicGate(format!(
                        "InsufficientComputeFunds: need {required} DIEM, have {available}. \
                         Stake VVV in SDBP to mint compute credits."
                    )));
                }
                Err(e) => {
                    return Err(ParseError::EconomicGate(e.to_string()));
                }
            }
        } else {
            None
        };

        match autarch_core::venice::VeniceClient::from_env() {
            Ok(client) => {
                let ai_level = client
                    .classify_intent(intent)
                    .await
                    .map(compilation_level_label)
                    .unwrap_or("L1");

                let mut schema = self.derive_schema(intent)?;
                schema.intent_level = ai_level.to_string();

                // Capture synthesis response for burn commitment hash.
                let synthesis_response = if len > 100 {
                    match client
                        .synthesize_code(
                            intent,
                            "Summarise in one sentence for AUTARCH schema description",
                        )
                        .await
                    {
                        Ok(s) => {
                            schema.description = s.chars().take(200).collect();
                            s
                        }
                        Err(_) => String::new(),
                    }
                } else {
                    String::new()
                };

                // Combine both responses for the burn hash (Zero-Trace — neither stored).
                let combined_response = format!("{ai_level}\n{synthesis_response}");

                self.parse_history
                    .push((intent.to_string(), schema.clone()));
                tracing::info!(
                    "RAMGenie AI-assisted parse ({} chars) -> level: '{}', project: '{}'",
                    len,
                    schema.intent_level,
                    schema.project_name
                );

                // DIEM Burn (post-inference, only on success).
                let commitment = if let Some((g, _)) = gate {
                    if let Some(res) = reservation {
                        match g.burn(res, &combined_response) {
                            Ok(c) => {
                                tracing::info!(
                                    bsm_code = "diem.gate.burn",
                                    commitment = %c.commitment_hash,
                                    cost = c.cost_diem,
                                    remaining = c.diem_remaining,
                                    "DIEM burned for Venice AI inference"
                                );
                                Some(c)
                            }
                            Err(e) => {
                                tracing::error!(
                                    bsm_code = "diem.gate.burn_failed",
                                    error = %e,
                                    "DIEM burn failed after successful inference — ledger divergence"
                                );
                                None
                            }
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };

                Ok((schema, commitment))
            }
            Err(e) => {
                // Venice AI unavailable — abandon reservation (no burn).
                tracing::warn!(
                    "Venice AI unavailable ({}), falling back to deterministic parse. \
                     Store VENICE_API_KEY in OS keyring or set VENICE_BRIDGE_OPT_IN=1.",
                    e
                );
                let schema = self.parse_with_context(intent, &[])?;
                Ok((schema, None))
            }
        }
    }

    /// Venice AI-assisted parse using an **explicitly provided** API key.
    ///
    /// Uses `VeniceClient::with_bridge_opt_in(api_key)` — no env-var or keyring
    /// read. Bridge Tier opt-in is implied by the sovereign architect supplying
    /// the key directly (GUI settings / `--venice-key` flag).
    ///
    /// No DIEM gate check — intended for the GUI/CLI dev path where economic
    /// metering is handled at a higher layer.
    ///
    /// Falls back gracefully to heuristic `parse_with_context()` on any Venice
    /// failure — never blocks or panics (Article VIII).
    ///
    /// BSM-C Markers: ramgenie.intent.parse() + venice.classify() + venice.synthesize()
    pub async fn parse_with_venice_key(
        &mut self,
        intent: &str,
        api_key: &str,
        recalled: &[&CodePattern],
    ) -> Result<L1Schema, ParseError> {
        let len = intent.len();
        if len < 10 {
            return Err(ParseError::TooShort(len));
        }
        if len > 10_000 {
            return Err(ParseError::TooLong);
        }

        // Explicit opt-in: architect supplied the key → Bridge Tier approved.
        let client = autarch_core::venice::VeniceClient::with_bridge_opt_in(api_key);

        // ── Venice classify_intent() → L0–L4 level ───────────────────────────
        let ai_level = client
            .classify_intent(intent)
            .await
            .map(compilation_level_label)
            .unwrap_or("L1");

        // Seed schema from heuristics first, then overwrite AI-derived fields.
        let mut schema = self.parse_with_context(intent, recalled)?;
        schema.intent_level = ai_level.to_string();

        // ── Venice synthesize_code() → richer description ─────────────────────
        if len > 100 {
            if let Ok(desc) = client
                .synthesize_code(
                    intent,
                    "Summarise this developer intent in one concise sentence \
                     for an AUTARCH schema description. Return plain text only.",
                )
                .await
            {
                if !desc.trim().is_empty() {
                    schema.description = desc.trim().chars().take(200).collect();
                }
            }
        }

        self.parse_history.push((intent.to_string(), schema.clone()));
        tracing::info!(
            bsm_code = "venice.parse.ok",
            level = %schema.intent_level,
            project = %schema.project_name,
            chars = len,
            "RAMGenie Venice-keyed parse complete"
        );

        Ok(schema)
    }

    /// Recall L1 schemas similar to a query from RAM history.
    /// BSM-C Marker: memory.recall()
    pub fn recall(&self, query: &str) -> Vec<&L1Schema> {
        let q = query.to_lowercase();
        self.parse_history
            .iter()
            .filter(|(input, schema)| {
                input.to_lowercase().contains(&q)
                    || schema.project_name.to_lowercase().contains(&q)
                    || schema.domain.to_lowercase().contains(&q)
            })
            .map(|(_, schema)| schema)
            .collect()
    }

    pub fn history_count(&self) -> usize {
        self.parse_history.len()
    }

    // ── Private heuristic derivation ──────────────────────────────────────

    fn build_rust_only_prompt(raw_input: &str) -> Result<String, String> {
        let trimmed = raw_input.trim();
        if trimmed.is_empty() {
            return Err("raw intent must not be empty".to_string());
        }

        Ok(format!(
            "{RUST_ONLY_SYSTEM_PROMPT}\n\n\
             User intent:\n{trimmed}\n\n\
             Emit compilable Rust only."
        ))
    }

    fn derive_schema(&self, intent: &str) -> Result<L1Schema, ParseError> {
        let lower = intent.to_lowercase();

        let project_name = derive_project_name(intent);
        let domain = derive_domain(&lower);
        let sovereignty_markers = derive_sovereignty_markers(&lower);
        let entities = derive_entities(&lower);
        let features = derive_features(&lower);
        let infrastructure = derive_infra(&lower);

        Ok(L1Schema {
            project_name,
            description: intent.chars().take(200).collect(),
            intent_level: "L1".to_string(),
            domain,
            sovereignty_markers,
            entities,
            features,
            infrastructure,
            zero_trace: true,
        })
    }
}

impl Default for IntentParser {
    fn default() -> Self {
        Self::new()
    }
}

// ── Heuristic helpers ────────────────────────────────────────────────────────

/// Convert a CompilationLevel enum to its canonical short label ("L0"–"L4").
///
/// intent_level in L1Schema is a String; this bridges the enum → wire format.
fn compilation_level_label(level: autarch_core::bsm_c::ast::CompilationLevel) -> &'static str {
    use autarch_core::bsm_c::ast::CompilationLevel;
    match level {
        CompilationLevel::L0Intent => "L0",
        CompilationLevel::L1Structure => "L1",
        CompilationLevel::L2Logic => "L2",
        CompilationLevel::L3Implementation => "L3",
        CompilationLevel::L4Binary => "L4",
    }
}

fn derive_project_name(intent: &str) -> String {
    // Common English stop words and filler verbs to skip when naming projects.
    // Tech terms (axum, krypt, tauri, etc.) are never in this list.
    const STOP_WORDS: &[&str] = &[
        "a", "an", "the", "with", "and", "or", "for", "in", "of", "to", "into", "from", "that",
        "this", "is", "are", "be", "it", "its", "build", "create", "make", "write", "using", "use",
        "add", "get", "run", "full", "new", "my", "our", "all", "some", "one", "two",
    ];

    intent
        .split_whitespace()
        .map(|w| {
            // Strip leading/trailing punctuation for clean comparison
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|w| w.len() > 2 && !STOP_WORDS.contains(&w.as_str()))
        .take(4)
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-')
        .collect()
}

fn derive_domain(lower: &str) -> String {
    if lower.contains("ide") || lower.contains("editor") || lower.contains("dev tool") {
        "dev-tools"
    } else if lower.contains("api") || lower.contains("backend") || lower.contains("server") {
        "backend"
    } else if lower.contains("ui") || lower.contains("frontend") || lower.contains("dashboard") {
        "frontend"
    } else if lower.contains("cli") || lower.contains("command") || lower.contains("terminal") {
        "cli-tool"
    } else if lower.contains("compiler") || lower.contains("transpiler") || lower.contains("bsm") {
        "compiler"
    } else {
        "sovereign-app"
    }
    .to_string()
}

fn derive_sovereignty_markers(lower: &str) -> Vec<String> {
    let mut markers = vec!["zero-trace".to_string(), "nine-gates".to_string()];
    if lower.contains("encrypt") || lower.contains("krypt") || lower.contains("secure") {
        markers.push("krypt-db".to_string());
    }
    if lower.contains("sign") || lower.contains("genesis") || lower.contains("merkle") {
        markers.push("genesis".to_string());
    }
    if lower.contains("sovereign-key")
        || lower.contains("krypt-seal")
        || lower.contains("key-vault")
    {
        markers.push("krypt-db".to_string());
    }
    markers
}

type EntityFieldBlueprint = (&'static str, &'static str, bool, bool);
type EntityBlueprint = (&'static str, &'static [EntityFieldBlueprint]);

fn derive_entities(lower: &str) -> Vec<EntityDef> {
    let entity_blueprints: &[EntityBlueprint] = &[
        (
            "user",
            &[
                ("id", "string", true, false),
                ("name", "string", false, false),
                ("role", "string", false, false),
            ],
        ),
        (
            "project",
            &[
                ("id", "string", true, false),
                ("name", "string", true, false),
                ("schema", "text", false, false),
                ("created_at", "datetime", false, true),
            ],
        ),
        (
            "artifact",
            &[
                ("id", "string", true, false),
                ("project_id", "string", false, false),
                ("sha256", "string", false, false),
                ("created_at", "datetime", false, true),
            ],
        ),
        (
            "session",
            &[
                ("id", "string", true, false),
                ("expires_at", "datetime", false, false),
            ],
        ),
    ];

    let mut entities: Vec<EntityDef> = entity_blueprints
        .iter()
        .filter(|(name, _)| lower.contains(name))
        .map(|(name, fields)| EntityDef {
            name: name.to_string(),
            fields: fields
                .iter()
                .map(|(n, t, u, a)| FieldDef {
                    name: n.to_string(),
                    field_type: t.to_string(),
                    unique: *u,
                    auto: *a,
                })
                .collect(),
        })
        .collect();

    if entities.is_empty() {
        entities.push(EntityDef {
            name: "sovereign_record".to_string(),
            fields: vec![
                FieldDef {
                    name: "id".to_string(),
                    field_type: "string".to_string(),
                    unique: true,
                    auto: false,
                },
                FieldDef {
                    name: "data".to_string(),
                    field_type: "text".to_string(),
                    unique: false,
                    auto: false,
                },
                FieldDef {
                    name: "created_at".to_string(),
                    field_type: "datetime".to_string(),
                    unique: false,
                    auto: true,
                },
            ],
        });
    }

    entities
}

fn derive_features(lower: &str) -> Vec<FeatureDef> {
    let mut features = Vec::new();

    if lower.contains("auth") || lower.contains("login") || lower.contains("credential") {
        features.push(FeatureDef {
            name: "authentication".to_string(),
            feature_type: "auth".to_string(),
            sovereign: true,
            sandbox: false,
        });
    }
    if lower.contains("encrypt") || lower.contains("krypt") {
        features.push(FeatureDef {
            name: "encrypted_storage".to_string(),
            feature_type: "krypt-db".to_string(),
            sovereign: true,
            sandbox: false,
        });
    }
    if lower.contains("compile") || lower.contains("build") || lower.contains("bsm") {
        features.push(FeatureDef {
            name: "bsm_c_compilation".to_string(),
            feature_type: "bsm-c".to_string(),
            sovereign: true,
            sandbox: false,
        });
    }
    if lower.contains("ai")
        || lower.contains("llm")
        || lower.contains("venice")
        || lower.contains("intent")
    {
        features.push(FeatureDef {
            name: "llm_synthesis".to_string(),
            feature_type: "venice-ai".to_string(),
            sovereign: true,
            sandbox: true,
        });
    }
    if lower.contains("validate") || lower.contains("gate") || lower.contains("crucible") {
        features.push(FeatureDef {
            name: "nine_gates_validation".to_string(),
            feature_type: "crucible".to_string(),
            sovereign: true,
            sandbox: false,
        });
    }
    if lower.contains("sign") || lower.contains("genesis") {
        features.push(FeatureDef {
            name: "genesis_signing".to_string(),
            feature_type: "genesis".to_string(),
            sovereign: true,
            sandbox: false,
        });
    }

    // Zero-trace is mandatory on every schema
    features.push(FeatureDef {
        name: "zero_trace".to_string(),
        feature_type: "monitor".to_string(),
        sovereign: true,
        sandbox: false,
    });

    features
}

fn derive_infra(lower: &str) -> InfraSpec {
    InfraSpec {
        frontend: if lower.contains("origami")
            || lower.contains("egui")
            || lower.contains("wasm")
            || lower.contains("gui")
            || lower.contains("desktop")
            || lower.contains("ui")
        {
            Some("origami-fe".to_string())
        } else {
            None
        },
        backend: if lower.contains("axum") || lower.contains("backend") || lower.contains("api") {
            Some("axum".to_string())
        } else {
            None
        },
        database: if lower.contains("krypt") || lower.contains("db") || lower.contains("storage") {
            Some("krypt-db".to_string())
        } else {
            None
        },
        llm: if lower.contains("venice") || lower.contains("ai") || lower.contains("llm") {
            Some("venice-ai".to_string())
        } else {
            None
        },
        monitor: true,
        genesis: lower.contains("sign") || lower.contains("genesis") || lower.contains("release"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic_intent() {
        let mut parser = IntentParser::new();
        let schema = parser
            .parse("Create a sovereign IDE that builds sovereign apps")
            .unwrap();
        assert_eq!(schema.intent_level, "L1");
        assert!(schema.zero_trace);
        assert!(schema
            .sovereignty_markers
            .contains(&"zero-trace".to_string()));
    }

    #[test]
    fn test_parse_too_short() {
        let mut parser = IntentParser::new();
        assert!(matches!(
            parser.parse("short"),
            Err(ParseError::TooShort(_))
        ));
    }

    #[test]
    fn test_recall_from_history() {
        let mut parser = IntentParser::new();
        parser
            .parse("Create an encrypted storage backend with krypt-db")
            .unwrap();
        parser
            .parse("Build a Tauri desktop app with Nine Gates validation")
            .unwrap();

        let results = parser.recall("encrypted");
        assert_eq!(results.len(), 1);
        assert!(results[0]
            .sovereignty_markers
            .contains(&"krypt-db".to_string()));
    }

    #[test]
    fn test_derive_domain_ide() {
        let mut parser = IntentParser::new();
        let schema = parser
            .parse("Build a sovereign IDE editor for Rust development")
            .unwrap();
        assert_eq!(schema.domain, "dev-tools");
    }

    #[test]
    fn test_no_panic_on_max_length() {
        let mut parser = IntentParser::new();
        let long = "a".repeat(10_001);
        assert!(matches!(parser.parse(&long), Err(ParseError::TooLong)));
    }

    #[test]
    fn rust_only_prompt_wraps_raw_input() {
        let prompt = IntentParser::build_rust_only_prompt("Build a sovereign parser").unwrap();
        assert!(prompt.contains("Return only raw Rust code"));
        assert!(prompt.contains("Build a sovereign parser"));
        assert!(prompt.contains("Emit compilable Rust only."));
    }

    #[test]
    fn rust_only_prompt_rejects_empty_input() {
        let err = IntentParser::build_rust_only_prompt("   ").unwrap_err();
        assert_eq!(err, "raw intent must not be empty");
    }
}
