// BSM-CODE: accordion.persist.migrate()
// Auto-generate and execute CREATE TABLE migrations from schema entity definitions.
// Each entity in .autarch.yaml maps to a SQLite table.
// All migrations use CREATE TABLE IF NOT EXISTS — safe to re-run on restart.
// Zero-Trace: no migration state written to disk beyond SQLite itself.

use crate::schema::types::{EntityDef, RelationType};
use sqlx::SqlitePool;

/// Run auto-generated schema migrations for all entities.
/// Called on startup after the schema is parsed and validated.
pub async fn run(pool: &SqlitePool, entities: &[EntityDef]) -> anyhow::Result<()> {
    for entity in entities {
        let table_ddl = entity_table_ddl(entity);
        tracing::debug!("accordion.persist.migrate(): {}", table_ddl.lines().next().unwrap_or(""));
        sqlx::query(&table_ddl).execute(pool).await.map_err(|e| {
            anyhow::anyhow!("Migration failed for entity '{}': {e}", entity.name)
        })?;

        if entity.audit {
            let audit_ddl = audit_table_ddl(&entity.name);
            sqlx::query(&audit_ddl).execute(pool).await.map_err(|e| {
                anyhow::anyhow!("Audit migration failed for entity '{}': {e}", entity.name)
            })?;
            tracing::debug!(
                "accordion.persist.migrate(): audit table '{}_audit' ready",
                entity.name
            );
        }
    }

    tracing::info!(
        "accordion.persist.migrate(): {} entities migrated",
        entities.len()
    );
    Ok(())
}

/// Generate CREATE TABLE DDL for an entity.
fn entity_table_ddl(entity: &EntityDef) -> String {
    let mut cols: Vec<String> = vec![
        "  id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16))))".to_string(),
        "  created_at TEXT NOT NULL DEFAULT (datetime('now'))".to_string(),
        "  updated_at TEXT NOT NULL DEFAULT (datetime('now'))".to_string(),
    ];

    if entity.soft_delete {
        cols.push("  deleted_at TEXT".to_string());
    }

    for field in &entity.fields {
        let mut col = format!("  {} {}", field.name, field.field_type.sqlite_type());

        if field.required && field.default.is_none() {
            col.push_str(" NOT NULL");
        }
        if let Some(default) = &field.default {
            let default_val = match default {
                serde_json::Value::String(s) => format!(" DEFAULT '{s}'"),
                serde_json::Value::Bool(b) => format!(" DEFAULT {}", if *b { 1 } else { 0 }),
                serde_json::Value::Number(n) => format!(" DEFAULT {n}"),
                serde_json::Value::Null => String::new(),
                _ => String::new(),
            };
            col.push_str(&default_val);
        }
        if field.unique {
            col.push_str(" UNIQUE");
        }

        cols.push(col);
    }

    // Foreign key columns for BelongsTo relations
    for rel in &entity.relations {
        if matches!(rel.relation_type, RelationType::BelongsTo) {
            cols.push(format!(
                "  {} TEXT REFERENCES {}(id) ON DELETE SET NULL",
                rel.field, rel.entity
            ));
        }
    }

    format!(
        "CREATE TABLE IF NOT EXISTS {} (\n{}\n);",
        entity.name,
        cols.join(",\n")
    )
}

/// Generate CREATE TABLE DDL for an entity's audit trail.
fn audit_table_ddl(entity_name: &str) -> String {
    format!(
        r#"CREATE TABLE IF NOT EXISTS {entity_name}_audit (
  id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
  entity_id TEXT NOT NULL,
  action TEXT NOT NULL CHECK (action IN ('create', 'update', 'delete')),
  actor TEXT NOT NULL DEFAULT 'system',
  before_state TEXT,
  after_state TEXT,
  timestamp TEXT NOT NULL DEFAULT (datetime('now'))
);"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::types::*;

    #[test]
    fn test_table_ddl_contains_entity_name() {
        let entity = EntityDef {
            name: "task".into(),
            fields: vec![FieldDef {
                name: "title".into(),
                field_type: FieldType::String,
                required: true,
                searchable: false,
                default: None,
                values: None,
                unique: false,
            }],
            relations: vec![],
            audit: true,
            soft_delete: true,
            offline_capable: false,
            permissions: Default::default(),
        };
        let ddl = entity_table_ddl(&entity);
        assert!(ddl.contains("CREATE TABLE IF NOT EXISTS task"));
        assert!(ddl.contains("deleted_at"));
        assert!(ddl.contains("title TEXT NOT NULL"));
    }

    #[test]
    fn test_audit_table_ddl() {
        let ddl = audit_table_ddl("task");
        assert!(ddl.contains("task_audit"));
        assert!(ddl.contains("entity_id"));
        assert!(ddl.contains("before_state"));
    }
}
