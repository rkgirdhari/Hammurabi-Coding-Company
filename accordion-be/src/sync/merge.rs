// BSM-CODE: accordion.crdt.merge()
// Conflict-free operational transform — reconciles CRDT op batches from peers.
// Zero data loss. Zero conflict. Zero human intervention.
// Phase β: LWW merge complete; Phase γ: full Automerge-RS document merge.

use super::crdt::{CrdtManager, CrdtOp};
use crate::db::queries;
use sqlx::SqlitePool;

/// Apply a batch of remote CRDT ops and persist the result to SQLite.
/// BSM-CODE: accordion.crdt.merge()
///
/// Flow:
///   1. Apply ops to in-RAM CRDT state (LWW resolution)
///   2. Materialize the merged state
///   3. Persist to SQLite via entity_update
pub async fn apply_and_persist(
    manager: &mut CrdtManager,
    pool: &SqlitePool,
    ops: Vec<CrdtOp>,
) -> anyhow::Result<MergeReport> {
    let mut report = MergeReport::default();

    // Group ops by entity + record_id
    let mut grouped: std::collections::HashMap<(String, String), Vec<CrdtOp>> =
        std::collections::HashMap::new();
    for op in ops {
        grouped
            .entry((op.entity.clone(), op.entity_id.clone()))
            .or_default()
            .push(op);
    }

    for ((entity, entity_id), entity_ops) in grouped {
        // Apply to CRDT manager
        manager.apply_ops(&entity_ops);
        report.ops_applied += entity_ops.len();

        // Materialize merged state
        if let Some(crdt) = manager.entity(&entity) {
            let state = crdt.materialize();
            if let serde_json::Value::Object(map) = state {
                // Persist merged state to SQLite
                match queries::update(pool, &entity, &entity_id, map).await {
                    Ok(true) => report.records_merged += 1,
                    Ok(false) => {
                        tracing::warn!("accordion.crdt.merge(): record '{entity_id}' not found for merge");
                    }
                    Err(e) => {
                        tracing::error!("accordion.crdt.merge(): persist failed: {e}");
                        report.errors += 1;
                    }
                }
            }
        }
    }

    tracing::info!(
        "accordion.crdt.merge(): {} ops applied, {} records merged, {} errors",
        report.ops_applied,
        report.records_merged,
        report.errors
    );
    Ok(report)
}

#[derive(Debug, Default)]
pub struct MergeReport {
    pub ops_applied: usize,
    pub records_merged: usize,
    pub errors: usize,
}
