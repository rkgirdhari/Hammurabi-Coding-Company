// BSM-CODE: accordion.fold.init() — Gate 1: Structure
// Schema validation before route generation.
// MASON enforces structural integrity — no entity may proceed without passing Gate 1.
// Article VIII: returns ValidationReport, never panics.

use super::types::AutarchSchema;

#[derive(Debug, Default)]
pub struct ValidationReport {
    pub passed: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ValidationReport {
    fn error(&mut self, msg: impl Into<String>) {
        self.errors.push(msg.into());
        self.passed = false;
    }
    fn warn(&mut self, msg: impl Into<String>) {
        self.warnings.push(msg.into());
    }
}

/// Validate an AutarchSchema for structural correctness.
/// Returns a ValidationReport — passed = true only if no errors.
pub fn validate(schema: &AutarchSchema) -> ValidationReport {
    let mut report = ValidationReport { passed: true, ..Default::default() };

    // ── Namespace ────────────────────────────────────────────────────────────
    if schema.namespace.is_empty() {
        report.error("Schema missing 'namespace' field");
    } else if !is_valid_identifier(&schema.namespace) {
        report.error(format!(
            "Namespace '{}' contains invalid characters (use alphanumeric + underscores)",
            schema.namespace
        ));
    }

    // ── Entities ─────────────────────────────────────────────────────────────
    let mut seen_names = std::collections::HashSet::new();
    for entity in &schema.entities {
        if entity.name.is_empty() {
            report.error("Entity with empty name detected");
            continue;
        }
        if !is_valid_identifier(&entity.name) {
            report.error(format!(
                "Entity name '{}' is not a valid SQL identifier (alphanumeric + underscores only)",
                entity.name
            ));
        }
        if !seen_names.insert(entity.name.clone()) {
            report.error(format!("Duplicate entity name: '{}'", entity.name));
        }
        if entity.fields.is_empty() {
            report.warn(format!("Entity '{}' has no fields — will generate id/created_at/updated_at only", entity.name));
        }

        // ── Fields ────────────────────────────────────────────────────────
        let mut seen_fields = std::collections::HashSet::new();
        for field in &entity.fields {
            if field.name.is_empty() {
                report.error(format!("Entity '{}': field with empty name", entity.name));
                continue;
            }
            if !is_valid_identifier(&field.name) {
                report.error(format!(
                    "Entity '{}' field '{}': invalid identifier",
                    entity.name, field.name
                ));
            }
            // Reserved column names
            if matches!(field.name.as_str(), "id" | "created_at" | "updated_at" | "deleted_at") {
                report.error(format!(
                    "Entity '{}' field '{}': reserved column name",
                    entity.name, field.name
                ));
            }
            if !seen_fields.insert(field.name.clone()) {
                report.error(format!(
                    "Entity '{}': duplicate field name '{}'",
                    entity.name, field.name
                ));
            }

            // Enum must have values
            use super::types::FieldType;
            if field.field_type == FieldType::Enum && field.values.as_ref().map_or(true, |v| v.is_empty()) {
                report.error(format!(
                    "Entity '{}' field '{}' is Enum but has no 'values' list",
                    entity.name, field.name
                ));
            }
        }

        // ── Relations ─────────────────────────────────────────────────────
        for rel in &entity.relations {
            if rel.entity.is_empty() || rel.field.is_empty() {
                report.error(format!(
                    "Entity '{}': relation missing 'entity' or 'field'",
                    entity.name
                ));
            }
        }
    }

    // ── Zero-Trace check ─────────────────────────────────────────────────────
    if !schema.zero_trace.enabled {
        report.warn("zero_trace.enabled is false — sovereignty compliance risk (Article II)");
    }

    report
}

/// Check that a string is a valid SQL/Rust identifier (alphanumeric + underscore, no leading digit).
fn is_valid_identifier(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let mut chars = s.chars();
    // First char: letter or underscore
    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        _ => return false,
    }
    // Remaining: alphanumeric or underscore
    chars.all(|c| c.is_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::types::*;

    #[test]
    fn test_valid_schema_passes() {
        let schema = AutarchSchema {
            namespace: "test".into(),
            entities: vec![EntityDef {
                name: "task".into(),
                fields: vec![FieldDef {
                    name: "title".into(),
                    field_type: FieldType::String,
                    required: true,
                    searchable: true,
                    default: None,
                    values: None,
                    unique: false,
                }],
                ..EntityDef { name: "task".into(), fields: vec![], relations: vec![], audit: false, soft_delete: true, offline_capable: false, permissions: Default::default() }
            }],
            ..Default::default()
        };
        let report = validate(&schema);
        assert!(report.passed, "{:?}", report.errors);
    }

    #[test]
    fn test_invalid_identifier_rejected() {
        let schema = AutarchSchema {
            namespace: "test".into(),
            entities: vec![EntityDef {
                name: "my-entity".into(), // hyphen not allowed
                fields: vec![],
                relations: vec![],
                audit: false,
                soft_delete: true,
                offline_capable: false,
                permissions: Default::default(),
            }],
            ..Default::default()
        };
        let report = validate(&schema);
        assert!(!report.passed);
        assert!(report.errors.iter().any(|e| e.contains("my-entity")));
    }

    #[test]
    fn test_enum_without_values_rejected() {
        let schema = AutarchSchema {
            namespace: "test".into(),
            entities: vec![EntityDef {
                name: "task".into(),
                fields: vec![FieldDef {
                    name: "priority".into(),
                    field_type: FieldType::Enum,
                    required: true,
                    searchable: false,
                    default: None,
                    values: None, // missing!
                    unique: false,
                }],
                relations: vec![],
                audit: false,
                soft_delete: true,
                offline_capable: false,
                permissions: Default::default(),
            }],
            ..Default::default()
        };
        let report = validate(&schema);
        assert!(!report.passed);
    }
}
