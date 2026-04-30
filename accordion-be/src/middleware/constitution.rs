// B04 — accordion-be/src/middleware/constitution.rs
// C13 — #[enforce_article] macro equivalent via Tower middleware
// Why middleware over proc-macro: proc-macros require a separate crate with
//   proc-macro = true; a Tower layer achieves the same runtime enforcement
//   without the compile-time complexity (Article VIII — no panics).

use axum::{
    body::Body,
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use constitution::{Article, SovereignError, enforce};

/// Constitutional enforcement middleware.
/// Wraps handlers and enforces Article-level checks on every request.
/// Article VIII.1 — violations return SovereignError, never panic.
#[derive(Clone)]
pub struct ConstitutionLayer {
    pub articles: Vec<Article>,
}

impl ConstitutionLayer {
    /// Enforce Article I (Data Sovereignty) on all requests.
    pub fn article_i() -> Self {
        Self { articles: vec![Article::I] }
    }

    /// Enforce Article II (Zero-Trace) — no tracking headers allowed in requests.
    pub fn article_ii() -> Self {
        Self { articles: vec![Article::II] }
    }

    /// Enforce multiple articles simultaneously.
    pub fn enforce(articles: Vec<Article>) -> Self {
        Self { articles }
    }
}

/// Axum middleware function — enforces constitutional rules per request.
/// Usage: `.layer(axum::middleware::from_fn(constitution_check))`
pub async fn constitution_check(req: Request<Body>, next: Next) -> Response {
    // Article I.2 — No tokens in query params (localStorage residue check)
    if let Some(query) = req.uri().query() {
        if query.contains("token=") || query.contains("access_token=") {
            let err = SovereignError::ArticleViolation {
                article: Article::I,
                message: "Auth token in query parameter violates Article I.2 — use Authorization header".to_string(),
            };
            tracing::warn!("Constitution violation: {err}");
            return (StatusCode::FORBIDDEN, err.to_string()).into_response();
        }
    }

    // Article II.1 — No tracking cookies in requests
    if let Some(cookie) = req.headers().get("cookie") {
        let cookie_str = cookie.to_str().unwrap_or("");
        let tracking_cookies = ["_ga", "_gid", "_fbp", "__utm", "ajs_"];
        for tracker in tracking_cookies {
            if cookie_str.contains(tracker) {
                let err = SovereignError::ZeroTraceViolation(
                    format!("Tracking cookie '{tracker}' detected — Article II violation")
                );
                tracing::warn!("Zero-Trace violation: {err}");
                return (StatusCode::FORBIDDEN, err.to_string()).into_response();
            }
        }
    }

    // Article VI.1 — Reject requests from non-sovereign origins
    if let Some(origin) = req.headers().get("origin") {
        let origin_str = origin.to_str().unwrap_or("");
        let allowed = ["localhost", "127.0.0.1", "tauri://localhost", "https://localhost"];
        let is_allowed = allowed.iter().any(|a| origin_str.contains(a));

        if let Err(e) = enforce(Article::VI, is_allowed || origin_str.is_empty()) {
            tracing::warn!("Constitution Article VI violation from origin '{origin_str}': {e}");
            return (StatusCode::FORBIDDEN, e.to_string()).into_response();
        }
    }

    next.run(req).await
}
