// AUTARCH Accordion-BE — BSM-C v7.0.0
// "Accordion.BE is not a database. It is the full-stack bespoke backend engine."
//
// Sovereign entrypoint: schema parse → migrate → RBAC → route generation → serve.
// Zero-Trace: no telemetry, no cloud, no JS runtime (Article II).
// CORS origin: http://127.0.0.1:8000 (origami-fe WASM dev server).
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

use std::sync::Arc;

use axum::Router;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::EnvFilter;

use accordion_be::{
    api,
    auth::RBACMatrix,
    db::{connection, migrations},
    schema::parser,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── Tracing ───────────────────────────────────────────────────────────────
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::from_default_env()
                .add_directive("accordion_be=info".parse().expect("static directive is always valid"))
                .add_directive("tower_http=debug".parse().expect("static directive is always valid")),
        )
        .with_target(false)
        .init();

    tracing::info!(
        bsm_code   = "accordion.boot",
        version    = "7.0.0",
        zero_trace = true,
        "Accordion-BE starting — BSM-C v7.0.0 | Zero-Trace | Nine Gates"
    );

    // ── Schema: parse .autarch.yaml (entity definitions) ─────────────────────
    let schema = parser::find_and_parse(".")?;
    tracing::info!(
        bsm_code = "accordion.fold.init",
        entities = schema.entities.len(),
        "Schema loaded"
    );

    // ── Database: open SQLite pool + auto-migrate ─────────────────────────────
    let db_path = connection::db_path();
    let db = connection::open_pool(&db_path).await?;
    migrations::run(&db, &schema.entities).await?;
    tracing::info!(bsm_code = "accordion.persist.migrate", path = %db_path, "Migrations complete");

    // ── Auth: JWT secret + RBAC matrix ────────────────────────────────────────
    let jwt_secret = Arc::new(
        std::env::var("AUTARCH_JWT_SECRET")
            .unwrap_or_else(|_| "autarch-sovereign-dev-secret-change-in-production".to_string()),
    );
    let rbac = Arc::new(RBACMatrix::from_entities(&schema.entities));

    // ── CORS ──────────────────────────────────────────────────────────────────
    // Permits origami-fe WASM (served from http://127.0.0.1:8000) to reach this
    // backend. No wildcard credentials — sovereign origin only.
    let cors = CorsLayer::new()
        .allow_origin(
            "http://127.0.0.1:8000"
                .parse::<axum::http::HeaderValue>()
                .expect("static origin is always a valid header value"),
        )
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers(Any);

    // ── Router assembly ───────────────────────────────────────────────────────
    // Static sovereign API modules
    let static_routes = Router::new()
        .merge(api::health::router())
        .merge(api::auth::router())
        .merge(api::bsm_c::router())
        .merge(api::nine_gates::router())
        .merge(api::krypt_db::router())
        .merge(api::origami::router())
        // NLP → Code pipeline: POST /api/generator/build (WASM origami-fe target)
        .merge(api::nlp_build::router());

    // Dynamic entity routes generated from .autarch.yaml schema
    let entity_routes =
        api::generator::build_entity_routes(&schema, db.clone(), jwt_secret, rbac);

    let app = Router::new()
        .merge(static_routes)
        .merge(entity_routes)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    // ── Bind & serve ──────────────────────────────────────────────────────────
    let addr = std::env::var("AUTARCH_BE_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8080".to_string());

    tracing::info!(bsm_code = "accordion.listen", addr = %addr, "Accordion-BE listening");

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("Failed to bind {addr}: {e}"));

    axum::serve(listener, app)
        .await
        .expect("Accordion-BE serve error");

    Ok(())
}
