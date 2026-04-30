// BSM-CODE: accordion.api.schema()
// Schema introspection endpoint — the Origami.FE bridge.
// GET /api/{entity}/_schema returns the full field/relation/endpoint map.
// Origami.FE calls this to know what UI to render — no hardcoded components.
// Zero-Trace: read-only, no disk writes.

use axum::{extract::State, response::IntoResponse, Json};

use crate::api::generator::EntityState;

/// BSM-CODE: accordion.api.schema()
/// GET /api/{entity}/_schema
///
/// Returns the pre-computed SchemaResponse for this entity.
/// No JWT required — schema is not sensitive data.
/// Origami.FE uses this to dynamically render forms, tables, and relations.
pub async fn handler(State(state): State<EntityState>) -> impl IntoResponse {
    Json(state.schema_resp.as_ref().clone())
}
