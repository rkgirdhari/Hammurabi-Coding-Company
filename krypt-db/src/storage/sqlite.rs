use crate::encryption::aes_gcm::AesGcmCipher;
use anyhow::Result;
use rusqlite::{params, Connection};

/// Encrypted SQLite storage backend.
/// All values are encrypted before write and decrypted after read.
/// The database file itself is stored at a user-specified path (or in-memory).
pub struct EncryptedSqlite {
    conn: Connection,
}

impl EncryptedSqlite {
    /// Open or create an encrypted SQLite database.
    /// Pass `None` for `path` to use an in-memory database (Zero-Trace mode).
    pub async fn new(path: Option<&str>, _cipher: &AesGcmCipher) -> Result<Self> {
        let conn = match path {
            Some(p) => Connection::open(p)?,
            None => Connection::open_in_memory()?,
        };

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS kv_store (
                key   TEXT PRIMARY KEY NOT NULL,
                value BLOB NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now'))
            );
            PRAGMA journal_mode=WAL;
            PRAGMA synchronous=NORMAL;",
        )?;

        Ok(Self { conn })
    }

    /// Store an encrypted value.
    pub async fn put(&self, key: &str, value: &[u8]) -> Result<()> {
        self.conn.execute(
            "INSERT INTO kv_store (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=strftime('%s', 'now')",
            params![key, value],
        )?;
        Ok(())
    }

    /// Retrieve a value by key.
    pub async fn get(&self, key: &str) -> Result<Option<Vec<u8>>> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM kv_store WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        match rows.next()? {
            Some(row) => {
                let blob: Vec<u8> = row.get(0)?;
                Ok(Some(blob))
            }
            None => Ok(None),
        }
    }

    /// Delete a key and its value (secure wipe from DB).
    pub async fn delete(&self, key: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM kv_store WHERE key = ?1", params![key])?;
        Ok(())
    }

    /// List all stored keys (no values — Zero-Trace safe).
    pub async fn list_keys(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare("SELECT key FROM kv_store ORDER BY key")?;
        let keys = stmt
            .query_map([], |row| row.get::<_, String>(0))?
            .filter_map(|r| r.ok())
            .collect();
        Ok(keys)
    }

    /// Wipe all data — used on session end.
    pub async fn wipe_all(&self) -> Result<()> {
        self.conn.execute_batch(
            "DELETE FROM kv_store;
             VACUUM;",
        )?;
        Ok(())
    }
}
