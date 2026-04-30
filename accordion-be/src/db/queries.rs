// BSM-CODE: accordion.persist.query()
// Dynamic CRUD query builder for schema-driven entities.
// Uses runtime queries (sqlx::query) since entity schemas are resolved at startup.
// All table names are validated as safe identifiers before use (SQL injection prevention).
// Zero-Trace: no data logged, no plaintext persisted beyond request scope.

use serde_json::{Map, Value};
use sqlx::{Column, Row, SqlitePool, TypeInfo};

// ── Safety ───────────────────────────────────────────────────────────────────

/// Validate that a table/column name is a safe SQL identifier.
/// Table names come from the schema parser (not user input), but defense in depth.
fn safe_ident(name: &str) -> anyhow::Result<&str> {
    if name.chars().all(|c| c.is_alphanumeric() || c == '_') && !name.is_empty() {
        Ok(name)
    } else {
        Err(anyhow::anyhow!("Invalid SQL identifier: '{name}'"))
    }
}

fn value_to_str(v: &Value) -> Option<String> {
    match v {
        Value::Null => None,
        Value::Bool(b) => Some(if *b { "1" } else { "0" }.to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

// ── CRUD operations ──────────────────────────────────────────────────────────

/// BSM-CODE: accordion.api.read() — list all records for an entity.
pub async fn list(
    pool: &SqlitePool,
    table: &str,
    soft_delete: bool,
) -> anyhow::Result<Vec<Map<String, Value>>> {
    let table = safe_ident(table)?;
    let sql = if soft_delete {
        format!("SELECT * FROM {table} WHERE deleted_at IS NULL ORDER BY created_at DESC")
    } else {
        format!("SELECT * FROM {table} ORDER BY created_at DESC")
    };
    let rows = sqlx::query(&sql).fetch_all(pool).await?;
    Ok(rows.into_iter().map(row_to_json).collect())
}

/// BSM-CODE: accordion.api.read() — get single record by ID.
pub async fn get_by_id(
    pool: &SqlitePool,
    table: &str,
    id: &str,
    soft_delete: bool,
) -> anyhow::Result<Option<Map<String, Value>>> {
    let table = safe_ident(table)?;
    let sql = if soft_delete {
        format!("SELECT * FROM {table} WHERE id = ?1 AND deleted_at IS NULL")
    } else {
        format!("SELECT * FROM {table} WHERE id = ?1")
    };
    let rows = sqlx::query(&sql).bind(id).fetch_all(pool).await?;
    Ok(rows.into_iter().map(row_to_json).next())
}

/// BSM-CODE: accordion.api.create() — insert a new record.
/// Returns the generated ID.
pub async fn create(
    pool: &SqlitePool,
    table: &str,
    data: Map<String, Value>,
) -> anyhow::Result<String> {
    let table = safe_ident(table)?;

    // Strip reserved columns — DB generates these
    let entries: Vec<(String, Option<String>)> = data
        .into_iter()
        .filter(|(k, _)| !matches!(k.as_str(), "id" | "created_at" | "updated_at" | "deleted_at"))
        .map(|(k, v)| (k, value_to_str(&v)))
        .collect();

    if entries.is_empty() {
        let sql = format!("INSERT INTO {table} DEFAULT VALUES RETURNING id");
        let query = sqlx::query_scalar::<_, String>(&sql);
        return query.fetch_one(pool).await.map_err(Into::into);
    }

    let cols: Vec<&str> = entries.iter().map(|(k, _)| k.as_str()).collect();
    let placeholders: Vec<String> = (1..=cols.len()).map(|i| format!("?{i}")).collect();
    let sql = format!(
        "INSERT INTO {table} ({}) VALUES ({}) RETURNING id",
        cols.join(", "),
        placeholders.join(", ")
    );

    let values: Vec<Option<String>> = entries.into_iter().map(|(_, v)| v).collect();
    let mut query = sqlx::query_scalar::<_, String>(&sql);
    for v in values {
        query = query.bind(v);
    }
    query.fetch_one(pool).await.map_err(Into::into)
}

/// BSM-CODE: accordion.api.update() — update an existing record by ID.
/// Returns true if a row was affected.
pub async fn update(
    pool: &SqlitePool,
    table: &str,
    id: &str,
    data: Map<String, Value>,
) -> anyhow::Result<bool> {
    let table = safe_ident(table)?;

    let entries: Vec<(String, Option<String>)> = data
        .into_iter()
        .filter(|(k, _)| !matches!(k.as_str(), "id" | "created_at" | "updated_at" | "deleted_at"))
        .map(|(k, v)| (k, value_to_str(&v)))
        .collect();

    if entries.is_empty() {
        return Ok(false);
    }

    let set_clauses: Vec<String> = entries
        .iter()
        .enumerate()
        .map(|(i, (col, _))| format!("{col} = ?{}", i + 1))
        .collect();
    let id_pos = entries.len() + 1;
    let sql = format!(
        "UPDATE {table} SET {}, updated_at = datetime('now') WHERE id = ?{id_pos} AND deleted_at IS NULL",
        set_clauses.join(", ")
    );

    let values: Vec<Option<String>> = entries.into_iter().map(|(_, v)| v).collect();
    let mut query = sqlx::query(&sql);
    for v in values {
        query = query.bind(v);
    }
    let result = query.bind(id).execute(pool).await?;
    Ok(result.rows_affected() > 0)
}

/// BSM-CODE: accordion.api.delete() — soft delete by setting deleted_at.
pub async fn soft_delete(pool: &SqlitePool, table: &str, id: &str) -> anyhow::Result<bool> {
    let table = safe_ident(table)?;
    let sql = format!(
        "UPDATE {table} SET deleted_at = datetime('now'), updated_at = datetime('now') \
         WHERE id = ?1 AND deleted_at IS NULL"
    );
    let result = sqlx::query(&sql).bind(id).execute(pool).await?;
    Ok(result.rows_affected() > 0)
}

/// Hard delete — used when soft_delete: false on entity.
pub async fn hard_delete(pool: &SqlitePool, table: &str, id: &str) -> anyhow::Result<bool> {
    let table = safe_ident(table)?;
    let sql = format!("DELETE FROM {table} WHERE id = ?1");
    let result = sqlx::query(&sql).bind(id).execute(pool).await?;
    Ok(result.rows_affected() > 0)
}

// ── Audit operations ─────────────────────────────────────────────────────────

/// BSM-CODE: accordion.api.audit() — retrieve audit trail for a record.
pub async fn audit_trail(
    pool: &SqlitePool,
    entity: &str,
    entity_id: &str,
) -> anyhow::Result<Vec<Map<String, Value>>> {
    let entity = safe_ident(entity)?;
    let audit_table = format!("{entity}_audit");
    let sql = format!(
        "SELECT * FROM {audit_table} WHERE entity_id = ?1 ORDER BY timestamp DESC"
    );
    let rows = sqlx::query(&sql).bind(entity_id).fetch_all(pool).await?;
    Ok(rows.into_iter().map(row_to_json).collect())
}

/// Record an audit event (called by create/update/delete handlers when audit: true).
pub async fn record_audit(
    pool: &SqlitePool,
    entity: &str,
    entity_id: &str,
    action: &str,
    actor: &str,
    before: Option<&Value>,
    after: Option<&Value>,
) -> anyhow::Result<()> {
    let entity = safe_ident(entity)?;
    let audit_table = format!("{entity}_audit");
    let sql = format!(
        "INSERT INTO {audit_table} (entity_id, action, actor, before_state, after_state) \
         VALUES (?1, ?2, ?3, ?4, ?5)"
    );
    sqlx::query(&sql)
        .bind(entity_id)
        .bind(action)
        .bind(actor)
        .bind(before.map(|v| v.to_string()))
        .bind(after.map(|v| v.to_string()))
        .execute(pool)
        .await?;
    Ok(())
}

// ── Row → JSON conversion ────────────────────────────────────────────────────

fn row_to_json(row: sqlx::sqlite::SqliteRow) -> Map<String, Value> {
    let mut map = Map::new();
    for col in row.columns() {
        let name = col.name().to_string();
        let ordinal = col.ordinal();
        let type_name = col.type_info().name();

        let value: Value = match type_name {
            "INTEGER" => row
                .try_get::<i64, _>(ordinal)
                .map(|v| Value::Number(v.into()))
                .unwrap_or(Value::Null),
            "REAL" => row
                .try_get::<f64, _>(ordinal)
                .ok()
                .and_then(serde_json::Number::from_f64)
                .map(Value::Number)
                .unwrap_or(Value::Null),
            _ => row
                .try_get::<Option<String>, _>(ordinal)
                .ok()
                .flatten()
                .map(Value::String)
                .unwrap_or(Value::Null),
        };
        map.insert(name, value);
    }
    map
}
