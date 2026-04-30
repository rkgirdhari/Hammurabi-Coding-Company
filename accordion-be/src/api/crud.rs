// BSM-CODE: accordion.api.create() / read() / update() / delete() / audit()
// Generic CRUD handlers — operate against any schema-driven entity.
// All handlers require valid JWT. RBAC checked per operation.
// Article VIII: returns Result types via IntoResponse, never panics.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::{json, Map, Value};

use crate::api::generator::{extract_claims, EntityState};
use crate::auth::rbac::Permission;
use crate::db::queries;

// ── Helpers ──────────────────────────────────────────────────────────────────

fn unauthorized(msg: &str) -> impl IntoResponse {
    (StatusCode::UNAUTHORIZED, Json(json!({"error": msg})))
}

fn not_found(entity: &str, id: &str) -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({"error": format!("{entity} '{id}' not found")})),
    )
}

fn internal_error(e: impl std::fmt::Display) -> impl IntoResponse {
    tracing::error!("accordion.api: {e}");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": "Internal server error"})),
    )
}

// ── List ─────────────────────────────────────────────────────────────────────

/// BSM-CODE: accordion.api.read() — GET /api/{entity}
/// List all non-deleted records. Requires Read permission.
pub async fn list(
    State(state): State<EntityState>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state.jwt_secret) {
        Ok(c) => c,
        Err((status, msg)) => return (status, Json(json!({"error": msg}))).into_response(),
    };
    if !state.rbac.check(&claims.role, &state.name, &Permission::Read) {
        return unauthorized("Insufficient permissions").into_response();
    }

    match queries::list(&state.db, &state.name, state.soft_delete).await {
        Ok(rows) => {
            let count = rows.len();
            Json(json!({"data": rows, "entity": state.name, "count": count})).into_response()
        }
        Err(e) => internal_error(e).into_response(),
    }
}

// ── Read ─────────────────────────────────────────────────────────────────────

/// BSM-CODE: accordion.api.read() — GET /api/{entity}/:id
pub async fn read(
    State(state): State<EntityState>,
    Path(id): Path<String>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state.jwt_secret) {
        Ok(c) => c,
        Err((status, msg)) => return (status, Json(json!({"error": msg}))).into_response(),
    };
    if !state.rbac.check(&claims.role, &state.name, &Permission::Read) {
        return unauthorized("Insufficient permissions").into_response();
    }

    match queries::get_by_id(&state.db, &state.name, &id, state.soft_delete).await {
        Ok(Some(row)) => Json(row).into_response(),
        Ok(None) => not_found(&state.name, &id).into_response(),
        Err(e) => internal_error(e).into_response(),
    }
}

// ── Create ───────────────────────────────────────────────────────────────────

/// BSM-CODE: accordion.api.create() — POST /api/{entity}
pub async fn create(
    State(state): State<EntityState>,
    headers: axum::http::HeaderMap,
    Json(body): Json<Map<String, Value>>,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state.jwt_secret) {
        Ok(c) => c,
        Err((status, msg)) => return (status, Json(json!({"error": msg}))).into_response(),
    };
    if !state.rbac.check(&claims.role, &state.name, &Permission::Create) {
        return unauthorized("Insufficient permissions").into_response();
    }

    match queries::create(&state.db, &state.name, body.clone()).await {
        Ok(id) => {
            if state.audit {
                let _ = queries::record_audit(
                    &state.db,
                    &state.name,
                    &id,
                    "create",
                    &claims.sub,
                    None,
                    Some(&Value::Object(body)),
                )
                .await;
            }
            (StatusCode::CREATED, Json(json!({"id": id, "entity": state.name}))).into_response()
        }
        Err(e) => internal_error(e).into_response(),
    }
}

// ── Update ───────────────────────────────────────────────────────────────────

/// BSM-CODE: accordion.api.update() — PUT /api/{entity}/:id
pub async fn update(
    State(state): State<EntityState>,
    Path(id): Path<String>,
    headers: axum::http::HeaderMap,
    Json(body): Json<Map<String, Value>>,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state.jwt_secret) {
        Ok(c) => c,
        Err((status, msg)) => return (status, Json(json!({"error": msg}))).into_response(),
    };
    if !state.rbac.check(&claims.role, &state.name, &Permission::Update) {
        return unauthorized("Insufficient permissions").into_response();
    }

    // Capture before state for audit
    let before = if state.audit {
        queries::get_by_id(&state.db, &state.name, &id, state.soft_delete)
            .await
            .ok()
            .flatten()
            .map(Value::Object)
    } else {
        None
    };

    match queries::update(&state.db, &state.name, &id, body.clone()).await {
        Ok(true) => {
            if state.audit {
                let _ = queries::record_audit(
                    &state.db,
                    &state.name,
                    &id,
                    "update",
                    &claims.sub,
                    before.as_ref(),
                    Some(&Value::Object(body)),
                )
                .await;
            }
            Json(json!({"id": id, "updated": true})).into_response()
        }
        Ok(false) => not_found(&state.name, &id).into_response(),
        Err(e) => internal_error(e).into_response(),
    }
}

// ── Delete ───────────────────────────────────────────────────────────────────

/// BSM-CODE: accordion.api.delete() — DELETE /api/{entity}/:id
/// Soft-deletes by default (sets deleted_at). Hard-deletes if soft_delete: false.
pub async fn delete_record(
    State(state): State<EntityState>,
    Path(id): Path<String>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state.jwt_secret) {
        Ok(c) => c,
        Err((status, msg)) => return (status, Json(json!({"error": msg}))).into_response(),
    };
    if !state.rbac.check(&claims.role, &state.name, &Permission::Delete) {
        return unauthorized("Insufficient permissions").into_response();
    }

    let before = if state.audit {
        queries::get_by_id(&state.db, &state.name, &id, state.soft_delete)
            .await
            .ok()
            .flatten()
            .map(Value::Object)
    } else {
        None
    };

    let result = if state.soft_delete {
        queries::soft_delete(&state.db, &state.name, &id).await
    } else {
        queries::hard_delete(&state.db, &state.name, &id).await
    };

    match result {
        Ok(true) => {
            if state.audit {
                let _ = queries::record_audit(
                    &state.db,
                    &state.name,
                    &id,
                    "delete",
                    &claims.sub,
                    before.as_ref(),
                    None,
                )
                .await;
            }
            Json(json!({"id": id, "deleted": true})).into_response()
        }
        Ok(false) => not_found(&state.name, &id).into_response(),
        Err(e) => internal_error(e).into_response(),
    }
}

// ── Audit ────────────────────────────────────────────────────────────────────

/// BSM-CODE: accordion.api.audit() — GET /api/{entity}/:id/audit
/// Returns the full audit trail for a record. Requires Audit permission.
pub async fn audit(
    State(state): State<EntityState>,
    Path(id): Path<String>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state.jwt_secret) {
        Ok(c) => c,
        Err((status, msg)) => return (status, Json(json!({"error": msg}))).into_response(),
    };
    if !state.rbac.check(&claims.role, &state.name, &Permission::Audit) {
        return unauthorized("Insufficient permissions").into_response();
    }

    match queries::audit_trail(&state.db, &state.name, &id).await {
        Ok(trail) => {
            let count = trail.len();
            Json(json!({
                "entity": state.name,
                "entity_id": id,
                "trail": trail,
                "count": count
            }))
            .into_response()
        }
        Err(e) => internal_error(e).into_response(),
    }
}
