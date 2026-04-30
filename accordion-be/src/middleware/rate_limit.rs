// B07 — Rate Limiting Middleware
// Threshold: (2 * cpu_count) requests/sec per client, blocked with 429 Too Many Requests.
// Scales with CPU count so multi-core servers allow proportionally more throughput.
// Why in-process: zero external dependencies, RAM-only (Zero-Trace, Article II).

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use axum::{
    body::Body,
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};

const BASE_REQUESTS_PER_CORE: usize = 2;
const WINDOW_DURATION: Duration = Duration::from_secs(1);

fn max_requests_per_window() -> usize {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    BASE_REQUESTS_PER_CORE * cores
}

#[derive(Clone)]
pub struct RateLimiter {
    state: Arc<Mutex<RateLimiterState>>,
}

struct RateLimiterState {
    // client_key → (window_start, request_count)
    windows: HashMap<String, (Instant, usize)>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(RateLimiterState {
                windows: HashMap::new(),
            })),
        }
    }

    /// Check if the client key is within rate limits.
    /// Returns true if the request is allowed.
    pub fn check_and_record(&self, client_key: &str) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();

        let entry = state.windows.entry(client_key.to_string()).or_insert((now, 0));
        let (window_start, count) = entry;

        if now.duration_since(*window_start) >= WINDOW_DURATION {
            // New window
            *window_start = now;
            *count = 1;
            true
        } else if *count < max_requests_per_window() {
            *count += 1;
            true
        } else {
            false
        }
    }
}

impl Default for RateLimiter {
    fn default() -> Self { Self::new() }
}

/// Axum middleware for rate limiting.
/// Usage: `.layer(axum::middleware::from_fn_with_state(limiter, rate_limit_middleware))`
pub async fn rate_limit_middleware(
    axum::extract::State(limiter): axum::extract::State<Arc<RateLimiter>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    // Use X-Forwarded-For or fall back to a generic key
    // Note: in local-first mode, all clients are localhost
    let client_key = req.headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or("local").trim().to_string())
        .unwrap_or_else(|| "local".to_string());

    if limiter.check_and_record(&client_key) {
        next.run(req).await
    } else {
        let limit = max_requests_per_window();
        tracing::warn!("Rate limit exceeded for client: {client_key} (limit: {limit}/sec)");
        (
            StatusCode::TOO_MANY_REQUESTS,
            [("Retry-After", "1")],
            format!("Rate limit exceeded: maximum {limit} requests/second"),
        ).into_response()
    }
}
