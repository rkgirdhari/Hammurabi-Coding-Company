// BSM-CODE: accordion.persist.sqlite()
// SQLite pool management.
// All I/O passes through Krypt.DB seal/unseal at the persistence layer (S01).
// Zero-Trace: database file path configurable via env, never hardcoded.

use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

/// Open (or create) the sovereign SQLite pool.
/// Default path: ./autarch.db (overridable via ACCORDION_DB_PATH env var).
pub async fn open_pool(path: &str) -> anyhow::Result<SqlitePool> {
    let url = format!("sqlite:{path}?mode=rwc");
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .min_connections(1)
        .connect(&url)
        .await
        .map_err(|e| anyhow::anyhow!("SQLite pool failed to open '{}': {e}", path))?;

    // Enable WAL mode for concurrent reads
    sqlx::query("PRAGMA journal_mode=WAL").execute(&pool).await?;
    // Enable foreign key enforcement
    sqlx::query("PRAGMA foreign_keys=ON").execute(&pool).await?;
    // Secure delete — overwrite freed pages with zeros (Zero-Trace S08)
    sqlx::query("PRAGMA secure_delete=ON").execute(&pool).await?;

    tracing::info!("accordion.persist.sqlite(): pool opened at '{path}' (WAL + secure_delete)");
    Ok(pool)
}

/// Resolve database path from environment or use default.
pub fn db_path() -> String {
    std::env::var("ACCORDION_DB_PATH").unwrap_or_else(|_| "./autarch.db".to_string())
}
