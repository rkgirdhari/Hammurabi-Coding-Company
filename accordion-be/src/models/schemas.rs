use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutarchNamespace {
    pub id: String,
    pub name: String,
    pub version: String,
    pub sovereignty_level: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BsmCIntent {
    pub raw: String,
    pub namespace: String,
    pub level: IntentLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IntentLevel {
    L0Intent,
    L1Structure,
    L2Logic,
    L3Implementation,
    L4Binary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub gate: u8,
    pub passed: bool,
    pub score: f64,
}
