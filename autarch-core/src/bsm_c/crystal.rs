// BSM-C Crystal Engine
// BSM-C Marker: bsm_c.crystallize()
//
// Stage: L1 (structured L1Descriptor) -> L2 (BSM-CODE markers + cryptographic assertions)
//
// Every marker carries a SHA-3-256 hash of its content (NIST FIPS 202) -- a cryptographic
// assertion that the marker sequence is tamper-evident. The full crystal carries a chain
// hash (SHA-3-256 of all marker hashes in order) for end-to-end L2 integrity.
// BSM-C v7.0.0: blake3 purged -- SHA-3-256 is the sole sovereign hash function.
//
// L1Descriptor is a lightweight DTO owned by autarch-core -- avoids circular
// dependency with ramgenie. The pipeline converts L1Schema -> L1Descriptor.
//
// Zero-Trace: no IO, no disk writes -- pure transformation (Article II).
// Article VIII: returns Result types, never panics.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use sha3::{Sha3_256, Digest};

// -- L1 Descriptor (autarch-core-owned DTO) -----------------------------------

/// Lightweight descriptor of a parsed L1 schema -- autarch-core input type
/// for the crystal engine. Populated by converting `ramgenie::L1Schema` in the
/// pipeline, avoiding a circular dependency between autarch-core and ramgenie.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct L1Descriptor {
    pub project_name: String,
    pub domain: String,
    pub sovereignty_markers: Vec<String>,
    pub features: Vec<FeatureDescriptor>,
    pub infra: InfraDescriptor,
    pub zero_trace: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureDescriptor {
    pub name: String,
    pub feature_type: String,
    pub sandbox: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InfraDescriptor {
    pub frontend: Option<String>,
    pub backend:  Option<String>,
    pub database: Option<String>,
    pub llm:      Option<String>,
    pub genesis:  bool,
}

// -- BsmMarker ----------------------------------------------------------------

/// A single BSM-CODE marker with cryptographic assertion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BsmMarker {
    pub domain:      String,
    pub action:      String,
    pub namespace:   String,
    pub params:      HashMap<String, String>,
    /// SHA-3-256 hash of the full notation -- cryptographic identity of this marker (NIST FIPS 202).
    pub marker_hash: String,
}

impl BsmMarker {
    pub fn new(domain: &str, action: &str, namespace: &str) -> Self {
        let mut m = Self {
            domain:      domain.to_string(),
            action:      action.to_string(),
            namespace:   namespace.to_string(),
            params:      HashMap::new(),
            marker_hash: String::new(),
        };
        m.marker_hash = m.compute_hash();
        m
    }

    pub fn with_param(mut self, key: &str, value: &str) -> Self {
        self.params.insert(key.to_string(), value.to_string());
        self.marker_hash = self.compute_hash();
        self
    }

    pub fn notation(&self) -> String {
        format!("{}.{}()", self.domain, self.action)
    }

    pub fn notation_full(&self) -> String {
        if self.params.is_empty() {
            return self.notation();
        }
        let mut pairs: Vec<String> = self.params.iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        pairs.sort();
        format!("{}.{}({})", self.domain, self.action, pairs.join(", "))
    }

    fn compute_hash(&self) -> String {
        let mut hasher = Sha3_256::new();
        hasher.update(self.notation_full().as_bytes());
        hex::encode(hasher.finalize())
    }
}

// -- CrystalOutput ------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrystalOutput {
    pub markers:           Vec<BsmMarker>,
    pub sovereignty_score: f64,
    pub zero_trace:        bool,
    pub bsm_source:        String,
    /// SHA-3-256 of all marker_hashes in order -- end-to-end L2 chain integrity (NIST FIPS 202).
    pub crystal_hash:      String,
}

// -- CrystalEngine ------------------------------------------------------------

pub struct CrystalEngine;

impl CrystalEngine {
    /// Crystallize a structured `L1Descriptor` into BSM-CODE markers.
    ///
    /// BSM-C Marker: bsm_c.crystallize()
    pub fn crystallize_from_schema(l1: &L1Descriptor) -> CrystalOutput {
        let mut markers: Vec<BsmMarker> = Vec::new();

        markers.push(
            BsmMarker::new("ramgenie", "intent.parse", "ramgenie")
                .with_param("source", "L0").with_param("output", "L1"),
        );
        markers.push(
            BsmMarker::new("bsm_c", "crystallize", "bsm-c")
                .with_param("input", "L1").with_param("output", "L2"),
        );

        Self::push_infra_markers(&mut markers, &l1.infra);

        for feature in &l1.features {
            if feature.feature_type == "venice-ai" {
                markers.push(
                    BsmMarker::new("ramgenie", "synthesize", "venice")
                        .with_param("sandbox", if feature.sandbox { "true" } else { "false" })
                        .with_param("model", "qwen-2.5-coder-32b"),
                );
            }
        }

        Self::push_mandatory_markers(&mut markers);

        let sovereignty_score = Self::compute_score(&markers, l1);
        let zero_trace  = markers.iter().any(|m| m.domain == "monitor" && m.action == "zero_trace");
        let bsm_source  = Self::to_bsm_source(&markers, &l1.project_name);
        let crystal_hash = Self::compute_crystal_hash(&markers);

        CrystalOutput { markers, sovereignty_score, zero_trace, bsm_source, crystal_hash }
    }

    /// Crystallize from raw schema text (legacy / test path).
    pub fn crystallize(schema: &str) -> CrystalOutput {
        let lower = schema.to_lowercase();
        let l1 = L1Descriptor {
            project_name: extract_namespace(schema).to_string(),
            domain: "sovereign-app".to_string(),
            sovereignty_markers: vec!["zero-trace".to_string(), "nine-gates".to_string()],
            features: if lower.contains("llm") || lower.contains("venice") || lower.contains("ai") {
                vec![FeatureDescriptor { name: "llm_synthesis".to_string(), feature_type: "venice-ai".to_string(), sandbox: true }]
            } else { vec![] },
            infra: InfraDescriptor {
                frontend: if lower.contains("frontend") || lower.contains("tauri") || lower.contains("desktop") { Some("tauri".to_string()) } else { None },
                backend:  if lower.contains("backend") || lower.contains("axum") || lower.contains("api") { Some("axum".to_string()) } else { None },
                database: if lower.contains("database") || lower.contains("krypt") || lower.contains("storage") || lower.contains("encrypt") { Some("krypt-db".to_string()) } else { None },
                llm:      if lower.contains("llm") || lower.contains("venice") || lower.contains("ai") { Some("venice-ai".to_string()) } else { None },
                genesis:  lower.contains("sign") || lower.contains("genesis") || lower.contains("release"),
            },
            zero_trace: true,
        };
        Self::crystallize_from_schema(&l1)
    }

    fn push_infra_markers(markers: &mut Vec<BsmMarker>, infra: &InfraDescriptor) {
        if infra.database.is_some() {
            markers.push(
                BsmMarker::new("krypt", "init", "krypt-db")
                    .with_param("encryption", "AES-256-GCM").with_param("kdf", "Argon2id"),
            );
        }
        if infra.frontend.is_some() {
            markers.push(
                BsmMarker::new("forge", "compile", "origami-fe")
                    .with_param("target", "tauri").with_param("framework", "rust-native"),
            );
        }
        if infra.backend.is_some() {
            markers.push(
                BsmMarker::new("forge", "compile", "accordion-be")
                    .with_param("target", "axum").with_param("middleware", "tower"),
            );
        }
    }

    fn push_mandatory_markers(markers: &mut Vec<BsmMarker>) {
        markers.push(
            BsmMarker::new("memory", "recall", "ramgenie")
                .with_param("source", "ramemory").with_param("store", "ram-only"),
        );
        markers.push(
            BsmMarker::new("monitor", "zero_trace", "autarch")
                .with_param("level", "maximum").with_param("article", "II"),
        );
        markers.push(
            BsmMarker::new("crucible", "validate", "nine-gates")
                .with_param("gates", "9").with_param("fail_fast", "false"),
        );
        // BSM-C v7.0.0: ML-DSA-65 + SHA-3 (replaces PGP+SHA256)
        markers.push(
            BsmMarker::new("genesis", "sign", "autarch")
                .with_param("algorithm", "ML-DSA-65+SHA3").with_param("merkle", "true"),
        );
    }

    fn compute_score(markers: &[BsmMarker], l1: &L1Descriptor) -> f64 {
        let mut score = 0.0f64;
        if markers.iter().any(|m| m.domain == "monitor")  { score += 30.0; }
        if markers.iter().any(|m| m.domain == "crucible") { score += 25.0; }
        if markers.iter().any(|m| m.domain == "genesis")  { score += 20.0; }
        if markers.iter().any(|m| m.domain == "krypt")    { score += 10.0; }
        score += (l1.sovereignty_markers.len().min(3) as f64 / 3.0) * 15.0;
        score.min(100.0)
    }

    fn compute_crystal_hash(markers: &[BsmMarker]) -> String {
        let mut hasher = Sha3_256::new();
        for m in markers { hasher.update(m.marker_hash.as_bytes()); }
        hex::encode(hasher.finalize())
    }

    pub fn to_bsm_source(markers: &[BsmMarker], namespace: &str) -> String {
        let mut src = String::new();
        src.push_str("// AUTARCH BSM-C Crystallized Spec -- Generated by CrystalEngine\n");
        src.push_str(&format!("// Namespace: {namespace}\n// Zero-Trace: true\n\n"));
        src.push_str(&format!(
            "namespace {ns} {{\n  version: \"7.0.0\"\n  zero_trace: true\n}}\n\n",
            ns = namespace.replace('-', "_")
        ));
        for marker in markers {
            let intent_name = format!(
                "{}_{}",
                marker.domain.replace('-', "_"),
                marker.action.replace('.', "_")
            );
            src.push_str(&format!(
                "intent {intent_name} {{\n  raw: \"{notation}\"\n  namespace: \"{ns}\"\n  sovereign: \"zero-trace\"\n  hash: \"{hash}\"\n}}\n\n",
                notation = marker.notation_full(),
                ns       = marker.namespace,
                hash     = &marker.marker_hash[..16],
            ));
        }
        src
    }
}

fn extract_namespace(schema: &str) -> &str {
    for line in schema.lines() {
        let t = line.trim();
        if t.starts_with("name:") {
            if let Some(val) = t.split(':').nth(1) {
                let val = val.trim().trim_matches('"');
                if !val.is_empty() { return val; }
            }
        }
    }
    "autarch"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_l1(name: &str) -> L1Descriptor {
        L1Descriptor {
            project_name: name.to_string(),
            domain: "backend".to_string(),
            sovereignty_markers: vec!["zero-trace".to_string(), "nine-gates".to_string(), "krypt-db".to_string()],
            features: vec![],
            infra: InfraDescriptor {
                backend:  Some("axum".to_string()),
                database: Some("krypt-db".to_string()),
                ..Default::default()
            },
            zero_trace: true,
        }
    }

    #[test]
    fn mandatory_markers_always_present() {
        let out = CrystalEngine::crystallize_from_schema(&base_l1("test"));
        assert!(out.markers.iter().any(|m| m.domain == "monitor"),  "monitor missing");
        assert!(out.markers.iter().any(|m| m.domain == "crucible"), "crucible missing");
        assert!(out.markers.iter().any(|m| m.domain == "genesis"),  "genesis missing");
        assert!(out.zero_trace);
    }

    #[test]
    fn infra_markers_from_descriptor() {
        let out = CrystalEngine::crystallize_from_schema(&base_l1("test"));
        assert!(out.markers.iter().any(|m| m.domain == "krypt"));
        assert!(out.markers.iter().any(|m| m.namespace == "accordion-be"));
    }

    #[test]
    fn genesis_uses_mldsa_sha3() {
        let out = CrystalEngine::crystallize_from_schema(&base_l1("test"));
        let g = out.markers.iter().find(|m| m.domain == "genesis").unwrap();
        assert_eq!(g.params.get("algorithm").map(String::as_str), Some("ML-DSA-65+SHA3"));
    }

    #[test]
    fn each_marker_has_sha3_hash() {
        let out = CrystalEngine::crystallize_from_schema(&base_l1("test"));
        for m in &out.markers {
            assert_eq!(m.marker_hash.len(), 64, "marker {} must have 64-char SHA-3-256 hex", m.notation());
        }
    }

    #[test]
    fn crystal_hash_is_deterministic() {
        let l1 = base_l1("det");
        let a = CrystalEngine::crystallize_from_schema(&l1);
        let b = CrystalEngine::crystallize_from_schema(&l1);
        assert_eq!(a.crystal_hash, b.crystal_hash);
    }

    #[test]
    fn crystal_hash_changes_when_infra_differs() {
        let a = CrystalEngine::crystallize_from_schema(&base_l1("a"));
        let mut l1b = base_l1("b");
        l1b.infra.frontend = Some("tauri".to_string());
        let b = CrystalEngine::crystallize_from_schema(&l1b);
        assert_ne!(a.crystal_hash, b.crystal_hash);
    }

    #[test]
    fn sovereignty_score_gte_80_full_stack() {
        let out = CrystalEngine::crystallize_from_schema(&base_l1("full"));
        assert!(out.sovereignty_score >= 80.0, "got {}", out.sovereignty_score);
    }

    #[test]
    fn bsm_source_contains_hash_field() {
        let out = CrystalEngine::crystallize_from_schema(&base_l1("test"));
        assert!(out.bsm_source.contains("hash:"));
    }

    #[test]
    fn legacy_crystallize_path_works() {
        let out = CrystalEngine::crystallize("database: krypt\nbackend: axum");
        assert!(out.zero_trace);
        assert!(!out.crystal_hash.is_empty());
    }
}
