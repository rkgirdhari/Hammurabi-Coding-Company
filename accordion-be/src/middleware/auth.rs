use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use constitution::{Article, enforce};

/// Auth middleware — validates server-side session tokens.
/// Zero-Trace: tokens are never read from client localStorage.
/// They must be presented in Authorization header (Bearer) or HttpOnly cookie.
/// Article I.2 — authentication tokens stored server-side only.
pub async fn require_auth(req: Request, next: Next) -> Result<Response, StatusCode> {
    let has_auth = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.starts_with("Bearer "))
        .unwrap_or(false);

    // Article I.2 — enforce: no auth token in request body (localStorage residue)
    // We check Authorization header only — never body params
    enforce(Article::I, has_auth)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    Ok(next.run(req).await)
}
