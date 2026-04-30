-- AUTARCH OS — Initial Schema Migration
-- Zero-Trace: no PII columns, no analytics tables.
-- Article II: no persistent session or token storage.

CREATE TABLE IF NOT EXISTS autarch_namespaces (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    version     TEXT NOT NULL DEFAULT '4.0.0',
    sovereignty_level INTEGER NOT NULL DEFAULT 1,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS bsmc_intents (
    id          TEXT PRIMARY KEY,
    namespace   TEXT NOT NULL REFERENCES autarch_namespaces(name),
    raw_input   TEXT NOT NULL,
    level       TEXT NOT NULL CHECK (level IN ('L0Intent','L1Structure','L2Logic','L3Implementation','L4Binary')),
    compiled_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS validation_results (
    id          TEXT PRIMARY KEY,
    intent_id   TEXT NOT NULL REFERENCES bsmc_intents(id),
    gate        INTEGER NOT NULL CHECK (gate BETWEEN 1 AND 9),
    passed      INTEGER NOT NULL CHECK (passed IN (0, 1)),
    score       REAL NOT NULL CHECK (score BETWEEN 0.0 AND 100.0),
    checked_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Index for sovereignty queries
CREATE INDEX IF NOT EXISTS idx_namespaces_sovereignty
    ON autarch_namespaces (sovereignty_level);

CREATE INDEX IF NOT EXISTS idx_validation_gate
    ON validation_results (gate, passed);
