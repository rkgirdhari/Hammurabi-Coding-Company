// AUTARCH Origami-FE — Project Store (RAM-only, Zero-Trace)
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectMetadata {
    pub id: String,
    pub name: String,
    pub namespace: String,
    pub version: String,
    pub domain: String,
    pub sovereignty_score: f64,
    pub zero_trace: bool,
    pub entity_count: usize,
    pub feature_count: usize,
    pub bsm_markers: Vec<String>,
}

impl ProjectMetadata {
    pub fn score_badge(&self) -> &'static str {
        if self.sovereignty_score >= 100.0 { "✓" }
        else if self.sovereignty_score >= 80.0 { "~" }
        else { "✗" }
    }
}

/// RAM-only project registry (never persisted, Article II).
#[derive(Default)]
pub struct ProjectStore {
    projects: Vec<ProjectMetadata>,
}

impl ProjectStore {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, p: ProjectMetadata) { self.projects.push(p); }
    pub fn all(&self) -> &[ProjectMetadata] { &self.projects }
    pub fn get(&self, id: &str) -> Option<&ProjectMetadata> {
        self.projects.iter().find(|p| p.id == id)
    }
    pub fn count(&self) -> usize { self.projects.len() }
    pub fn remove(&mut self, id: &str) {
        self.projects.retain(|p| p.id != id);
    }
}
