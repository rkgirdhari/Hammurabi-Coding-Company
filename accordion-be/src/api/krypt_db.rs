use axum::{routing::get, Json, Router};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct StorageStatusResponse {
    pub backend: &'static str,
    pub encrypted: bool,
    pub zero_trace: bool,
    pub in_memory: bool,
}

pub fn router() -> Router {
    Router::new().route("/api/v1/storage", get(storage_status))
}

/// GET /api/v1/storage — Return Krypt.DB status.
/// Note: No actual data is returned through the API — Krypt.DB is accessed
/// directly from the Tauri process for Zero-Trace compliance.
async fn storage_status() -> Json<StorageStatusResponse> {
    Json(StorageStatusResponse {
        backend: "krypt-db/aes-256-gcm",
        encrypted: true,
        zero_trace: true,
        in_memory: true,
    })
}
