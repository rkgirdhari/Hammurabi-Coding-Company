// BSM-CODE: accordion.fold.init()
// Schema types — the internal representation of .autarch.yaml entities.
// These types drive all code generation in Accordion.BE.
// Zero-Trace: pure data structures, no IO.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Root schema parsed from .autarch.yaml
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutarchSchema {
    #[serde(default)]
    pub namespace: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_sovereignty")]
    pub sovereignty: String,
    #[serde(default)]
    pub entities: Vec<EntityDef>,
    #[serde(default)]
    pub features: Vec<String>,
    #[serde(default)]
    pub compliance: Vec<String>,
    #[serde(default)]
    pub zero_trace: ZeroTraceConfig,
    #[serde(default)]
    pub build: BuildConfig,
    #[serde(default)]
    pub venice_ai: VeniceAiConfig,
}

fn default_version() -> String { "4.0.0".to_string() }
fn default_sovereignty() -> String { "maximum".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ZeroTraceConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub ram_only_sessions: bool,
    #[serde(default = "default_true")]
    pub no_persistent_logs: bool,
    #[serde(default = "default_true")]
    pub no_telemetry: bool,
    #[serde(default = "default_true")]
    pub no_third_party_analytics: bool,
    #[serde(default = "default_true")]
    pub auth_server_side_only: bool,
}

fn default_true() -> bool { true }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BuildConfig {
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub workspace: String,
    #[serde(default)]
    pub members: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VeniceAiConfig {
    #[serde(default)]
    pub code_model: String,
    #[serde(default)]
    pub intent_model: String,
    #[serde(default)]
    pub key_source: String,
}

/// Single entity definition — maps to a SQLite table + generated routes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityDef {
    pub name: String,
    #[serde(default)]
    pub fields: Vec<FieldDef>,
    #[serde(default)]
    pub relations: Vec<RelationDef>,
    /// Expand audit trail fold — adds _audit table + GET /:id/audit endpoint
    #[serde(default)]
    pub audit: bool,
    /// Use soft deletes — adds deleted_at column, DELETE sets deleted_at
    #[serde(default = "default_true")]
    pub soft_delete: bool,
    /// Expand CRDT sync fold — activates automerge-rs for this entity
    #[serde(default)]
    pub offline_capable: bool,
    /// Role → [permissions] overrides (default: admin=all, user=read+create, guest=read)
    #[serde(default)]
    pub permissions: HashMap<String, Vec<String>>,
}

/// Field definition within an entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDef {
    pub name: String,
    #[serde(rename = "type")]
    pub field_type: FieldType,
    #[serde(default = "default_true")]
    pub required: bool,
    #[serde(default)]
    pub searchable: bool,
    #[serde(default)]
    pub default: Option<serde_json::Value>,
    /// Enum variant values — only used when field_type = Enum
    #[serde(default)]
    pub values: Option<Vec<String>>,
    #[serde(default)]
    pub unique: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Text,
    Integer,
    Float,
    Boolean,
    #[serde(rename = "datetime")]
    DateTime,
    Enum,
    Json,
    Uuid,
}

impl FieldType {
    /// SQLite column type for this field.
    pub fn sqlite_type(&self) -> &'static str {
        match self {
            FieldType::String | FieldType::Text | FieldType::Uuid
            | FieldType::DateTime | FieldType::Enum | FieldType::Json => "TEXT",
            FieldType::Integer => "INTEGER",
            FieldType::Float => "REAL",
            FieldType::Boolean => "INTEGER",
        }
    }

    /// TypeScript type for rspc bridge codegen.
    pub fn ts_type(&self, values: Option<&Vec<String>>) -> String {
        match self {
            FieldType::Enum => {
                if let Some(vals) = values {
                    vals.iter().map(|v| format!("\"{v}\"")).collect::<Vec<_>>().join(" | ")
                } else {
                    "string".to_string()
                }
            }
            FieldType::String | FieldType::Text | FieldType::Uuid | FieldType::DateTime => {
                "string".to_string()
            }
            FieldType::Integer | FieldType::Float => "number".to_string(),
            FieldType::Boolean => "boolean".to_string(),
            FieldType::Json => "unknown".to_string(),
        }
    }
}

impl std::fmt::Display for FieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            FieldType::String => "string",
            FieldType::Text => "text",
            FieldType::Integer => "integer",
            FieldType::Float => "float",
            FieldType::Boolean => "boolean",
            FieldType::DateTime => "datetime",
            FieldType::Enum => "enum",
            FieldType::Json => "json",
            FieldType::Uuid => "uuid",
        };
        write!(f, "{s}")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationDef {
    #[serde(rename = "type")]
    pub relation_type: RelationType,
    pub entity: String,
    pub field: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationType {
    BelongsTo,
    HasMany,
    HasOne,
}

// ── Schema endpoint response ─────────────────────────────────────────────────
// What GET /api/_schema/{entity} returns to Origami.FE

/// Full schema description for one entity — Origami.FE reads this to render UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaResponse {
    pub entity: String,
    pub fields: Vec<FieldDescriptor>,
    pub relations: Vec<RelationDef>,
    pub audit: bool,
    pub soft_delete: bool,
    pub offline_capable: bool,
    pub endpoints: Vec<EndpointDescriptor>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDescriptor {
    pub name: String,
    #[serde(rename = "type")]
    pub field_type: String,
    pub required: bool,
    pub searchable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    pub unique: bool,
    pub ts_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndpointDescriptor {
    pub method: String,
    pub path: String,
    pub description: String,
}

impl SchemaResponse {
    pub fn from_entity(entity: &EntityDef, base_path: &str) -> Self {
        let fields = entity
            .fields
            .iter()
            .map(|f| FieldDescriptor {
                name: f.name.clone(),
                field_type: f.field_type.to_string(),
                required: f.required,
                searchable: f.searchable,
                default: f.default.clone(),
                values: f.values.clone(),
                unique: f.unique,
                ts_type: f.field_type.ts_type(f.values.as_ref()),
            })
            .collect();

        let mut endpoints = vec![
            EndpointDescriptor { method: "GET".into(), path: base_path.into(), description: "List all records".into() },
            EndpointDescriptor { method: "POST".into(), path: base_path.into(), description: "Create record".into() },
            EndpointDescriptor { method: "GET".into(), path: format!("{base_path}/:id"), description: "Get record by ID".into() },
            EndpointDescriptor { method: "PUT".into(), path: format!("{base_path}/:id"), description: "Update record".into() },
            EndpointDescriptor { method: "DELETE".into(), path: format!("{base_path}/:id"), description: "Delete record".into() },
            EndpointDescriptor { method: "GET".into(), path: format!("{base_path}/_schema"), description: "Schema introspection".into() },
        ];

        if entity.audit {
            endpoints.push(EndpointDescriptor {
                method: "GET".into(),
                path: format!("{base_path}/:id/audit"),
                description: "Audit trail for record".into(),
            });
        }

        Self {
            entity: entity.name.clone(),
            fields,
            relations: entity.relations.clone(),
            audit: entity.audit,
            soft_delete: entity.soft_delete,
            offline_capable: entity.offline_capable,
            endpoints,
        }
    }
}
