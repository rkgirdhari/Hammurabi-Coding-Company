// BSM-CODE: accordion.api.route()
// Schema-driven route generation — the core Accordion.BE innovation.
// Reads .autarch.yaml entities and auto-registers all CRUD + audit + schema endpoints.
// Developer writes 1 YAML file. Accordion.BE generates a complete, production backend.

use axum::{routing::{delete, get, post, put}, Router};
use sqlx::SqlitePool;
use std::sync::Arc;

use crate::auth::RBACMatrix;
use crate::schema::types::{AutarchSchema, EntityDef, SchemaResponse};

/// Per-entity state injected into every handler via axum::extract::State.
/// Each entity gets its own isolated state — fully independent fold.
#[derive(Clone)]
pub struct EntityState {
    /// Table name (matches entity.name from .autarch.yaml)
    pub name: String,
    /// Whether this entity uses soft deletes
    pub soft_delete: bool,
    /// Whether this entity has audit trail enabled
    pub audit: bool,
    /// Whether CRDT sync is active for this entity
    pub offline_capable: bool,
    /// Pre-computed schema response (served by /api/_schema/{entity})
    pub schema_resp: Arc<SchemaResponse>,
    /// Shared SQLite pool
    pub db: SqlitePool,
    /// JWT signing secret (mlock'd — loaded from env)
    pub jwt_secret: Arc<String>,
    /// RBAC matrix for permission checks
    pub rbac: Arc<RBACMatrix>,
}

/// BSM-CODE: accordion.api.route()
/// Build the top-level Router by iterating all entities and nesting their routers.
///
/// For each entity in the schema:
///   POST   /api/{entity}           → create
///   GET    /api/{entity}           → list
///   GET    /api/{entity}/:id       → read
///   PUT    /api/{entity}/:id       → update
///   DELETE /api/{entity}/:id       → delete
///   GET    /api/{entity}/_schema   → schema introspection (Origami.FE bridge)
///   GET    /api/{entity}/:id/audit → audit trail (if audit: true)
pub fn build_entity_routes(
    schema: &AutarchSchema,
    db: SqlitePool,
    jwt_secret: Arc<String>,
    rbac: Arc<RBACMatrix>,
) -> Router {
    let mut router = Router::new();

    for entity in &schema.entities {
        let base_path = format!("/api/{}", entity.name);
        let entity_router = build_single_entity_router(entity, &base_path, db.clone(), jwt_secret.clone(), rbac.clone());
        router = router.nest(&format!("/api/{}", entity.name), entity_router);
        tracing::info!(
            "accordion.api.route(): registered entity '{}' ({} fields, audit={}, offline={})",
            entity.name,
            entity.fields.len(),
            entity.audit,
            entity.offline_capable,
        );
    }

    router
}

/// Build the Router for a single entity fold.
fn build_single_entity_router(
    entity: &EntityDef,
    base_path: &str,
    db: SqlitePool,
    jwt_secret: Arc<String>,
    rbac: Arc<RBACMatrix>,
) -> Router {
    use super::{crud, schema_endpoint};

    let state = EntityState {
        name: entity.name.clone(),
        soft_delete: entity.soft_delete,
        audit: entity.audit,
        offline_capable: entity.offline_capable,
        schema_resp: Arc::new(SchemaResponse::from_entity(entity, base_path)),
        db,
        jwt_secret,
        rbac,
    };

    let mut router = Router::new()
        // CRUD endpoints — auto-generated for every entity
        .route("/", get(crud::list))
        .route("/", post(crud::create))
        .route("/:id", get(crud::read))
        .route("/:id", put(crud::update))
        .route("/:id", delete(crud::delete_record))
        // Schema introspection — Origami.FE reads this to render UI
        .route("/_schema", get(schema_endpoint::handler));

    // Audit trail — only expanded when audit: true
    if entity.audit {
        router = router.route("/:id/audit", get(crud::audit));
    }

    router.with_state(state)
}

/// Extract a Bearer token from request headers and verify it.
/// Returns the Claims on success, or an Axum rejection on failure.
pub fn extract_claims(
    headers: &axum::http::HeaderMap,
    jwt_secret: &str,
) -> Result<crate::auth::Claims, (axum::http::StatusCode, String)> {
    use crate::auth::jwt;
    use axum::http::StatusCode;

    let auth_header = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or((StatusCode::UNAUTHORIZED, "Missing Authorization header".to_string()))?;

    let token = jwt::extract_bearer(auth_header)
        .ok_or((StatusCode::UNAUTHORIZED, "Expected Bearer token".to_string()))?;

    jwt::verify(token, jwt_secret).map_err(|e| {
        (
            StatusCode::UNAUTHORIZED,
            format!("JWT error: {e}"),
        )
    })
}
