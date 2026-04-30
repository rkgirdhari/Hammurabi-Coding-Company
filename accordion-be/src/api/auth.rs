use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{
    http::{header::SET_COOKIE, HeaderMap, HeaderValue, StatusCode},
    routing::post,
    Json, Router,
};
use constitution::secret_loader::SecretLoader;
use serde::{Deserialize, Serialize};

use crate::auth::jwt;

#[derive(Debug, Deserialize)]
pub struct AuthRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    /// Server-side session token (never sent to client localStorage).
    /// Returned as HttpOnly cookie only.
    pub authenticated: bool,
    pub message: String,
}

pub fn router() -> Router {
    Router::new().route("/api/v1/auth", post(auth_handler))
}

/// POST /api/v1/auth — Authenticate and issue a server-side session token.
///
/// Zero-Trace: the JWT is NEVER included in the JSON response body.
/// It is set exclusively as an HttpOnly, SameSite=Strict cookie (Article I.2).
///
/// Secrets required in OS keyring (or env in dev mode):
///   AUTARCH_JWT_SECRET   — signing key for JWT generation
///   AUTARCH_ADMIN_HASH   — Argon2id hash of the admin password
async fn auth_handler(
    Json(req): Json<AuthRequest>,
) -> (StatusCode, HeaderMap, Json<AuthResponse>) {
    let loader = SecretLoader::new();

    // Load JWT signing secret from OS keyring.
    let jwt_secret = match loader.get("AUTARCH_JWT_SECRET") {
        Ok(s) => s.as_str().unwrap_or("").to_string(),
        Err(_) => {
            return auth_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "JWT secret not configured. Store it with: \
                 keyring set autarch-os AUTARCH_JWT_SECRET <secret>",
            );
        }
    };

    // Load Argon2id password hash from OS keyring.
    let stored_hash = match loader.get("AUTARCH_ADMIN_HASH") {
        Ok(h) => h.as_str().unwrap_or("").to_string(),
        Err(_) => {
            return auth_error(
                StatusCode::UNAUTHORIZED,
                "Admin credentials not configured. \
                 Run: autarch-cli setup-admin to initialise.",
            );
        }
    };

    // Verify password against Argon2id hash.
    let parsed_hash = match PasswordHash::new(&stored_hash) {
        Ok(h) => h,
        Err(_) => {
            return auth_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Stored password hash is malformed. Re-run setup-admin.",
            );
        }
    };

    if Argon2::default()
        .verify_password(req.password.as_bytes(), &parsed_hash)
        .is_err()
    {
        return auth_error(StatusCode::UNAUTHORIZED, "Invalid credentials.");
    }

    // Derive a deterministic user ID from email without storing PII (Zero-Trace).
    // SHA-3-256 — NIST FIPS 202 (BSM-C v7.0.0: blake3 purged).
    use sha3::{Sha3_256, Digest};
    let user_id = hex::encode(Sha3_256::digest(req.email.as_bytes()));

    // Generate a signed JWT (8-hour window, see auth/jwt.rs).
    let token = match jwt::generate(&user_id, "admin", "autarch", &jwt_secret) {
        Ok(t) => t,
        Err(e) => {
            return auth_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                &format!("Token generation failed: {e}"),
            );
        }
    };

    // Deliver token as HttpOnly, SameSite=Strict, Secure cookie — never in body.
    let cookie = format!(
        "autarch_session={token}; HttpOnly; SameSite=Strict; Secure; Path=/; Max-Age=28800"
    );
    let mut headers = HeaderMap::new();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        headers.insert(SET_COOKIE, val);
    }

    tracing::info!(user_id = %user_id, "Authenticated — session token issued as HttpOnly cookie");

    (
        StatusCode::OK,
        headers,
        Json(AuthResponse {
            authenticated: true,
            message: "Authenticated. Session token stored server-side (Zero-Trace).".to_string(),
        }),
    )
}

/// Helper: return an unauthenticated error response with an empty HeaderMap.
fn auth_error(status: StatusCode, msg: &str) -> (StatusCode, HeaderMap, Json<AuthResponse>) {
    (
        status,
        HeaderMap::new(),
        Json(AuthResponse {
            authenticated: false,
            message: msg.to_string(),
        }),
    )
}
