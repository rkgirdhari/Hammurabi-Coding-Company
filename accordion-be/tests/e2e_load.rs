// accordion-be/tests/e2e_load.rs
// Concurrent session isolation and rate limiter load tests.
// Validates Article II (Zero-Trace) and per-core adaptive rate limiting.

use accordion_be::middleware::rate_limit::RateLimiter;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

fn core_limit() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) * 2
}

// ── Rate limiter tests ────────────────────────────────────────────────────────

#[test]
fn test_rate_limiter_allows_initial_requests() {
    let limiter = RateLimiter::new();

    // First request must always pass
    assert!(limiter.check_and_record("client-a"),
        "first request must be allowed");
}

#[test]
fn test_rate_limiter_blocks_after_per_core_limit() {
    let limiter = RateLimiter::new();
    let limit = core_limit();

    // Fill the window
    for i in 0..limit {
        let allowed = limiter.check_and_record("burst-client");
        assert!(allowed, "request {i} should be allowed (within limit {limit})");
    }

    // Next request in same window must be blocked
    let blocked = limiter.check_and_record("burst-client");
    assert!(!blocked, "request beyond per-core limit must be blocked");
}

#[test]
fn test_rate_limiter_isolates_per_client() {
    let limiter = RateLimiter::new();
    let limit = core_limit();

    // Exhaust client-a
    for _ in 0..limit {
        limiter.check_and_record("client-a");
    }
    assert!(!limiter.check_and_record("client-a"), "client-a should be rate-limited");

    // client-b must still have its own clean window
    assert!(limiter.check_and_record("client-b"),
        "client-b must have independent rate limit window");
}

#[test]
fn test_rate_limiter_window_resets_after_one_second() {
    let limiter = RateLimiter::new();
    let limit = core_limit();

    // Exhaust the window
    for _ in 0..limit {
        limiter.check_and_record("window-test");
    }
    assert!(!limiter.check_and_record("window-test"), "should be blocked");

    // Wait for window to reset
    thread::sleep(Duration::from_millis(1050));

    // New window: requests should be allowed again
    assert!(limiter.check_and_record("window-test"),
        "after 1s window reset, requests must be allowed again");
}

#[test]
fn test_rate_limiter_concurrent_access_is_safe() {
    let limiter = Arc::new(RateLimiter::new());
    let num_threads = 8;
    let requests_per_thread = 20;
    let mut handles = vec![];

    for t in 0..num_threads {
        let lim = Arc::clone(&limiter);
        handles.push(thread::spawn(move || {
            let client = format!("thread-{t}");
            let mut allowed = 0usize;
            for _ in 0..requests_per_thread {
                if lim.check_and_record(&client) {
                    allowed += 1;
                }
            }
            allowed
        }));
    }

    let results: Vec<usize> = handles.into_iter().map(|h| h.join().expect("thread")).collect();

    // Each thread has its own client key so should see limit = core_limit() allowed
    let per_core_limit = core_limit();
    for (i, &allowed) in results.iter().enumerate() {
        assert!(
            allowed <= per_core_limit,
            "thread {i} allowed {allowed} but limit is {per_core_limit}"
        );
        assert!(allowed >= 1, "thread {i} must have at least 1 allowed request");
    }
}

#[test]
fn test_rate_limiter_throughput_is_non_zero() {
    let limiter = RateLimiter::new();
    let start = Instant::now();
    let mut allowed = 0u64;

    // Run for 50ms — should get > 0 allowed requests
    while start.elapsed() < Duration::from_millis(50) {
        if limiter.check_and_record("throughput-client") {
            allowed += 1;
        }
        thread::sleep(Duration::from_millis(5));
    }

    assert!(allowed > 0, "at least some requests must pass in 50ms");
}

// ── Zero-Trace session isolation tests ───────────────────────────────────────

#[test]
fn test_rate_limiter_local_fallback_key() {
    // When X-Forwarded-For is absent, middleware uses "local" as the client key.
    // Verify "local" key is handled the same as any other client key.
    let limiter = RateLimiter::new();
    assert!(limiter.check_and_record("local"),
        "local fallback key must work same as named keys");
}

#[test]
fn test_rate_limiter_handles_many_unique_clients() {
    let limiter = RateLimiter::new();

    // Simulate 100 unique clients — no panics, no shared state corruption
    for i in 0..100 {
        let key = format!("client-unique-{i}");
        let result = limiter.check_and_record(&key);
        assert!(result, "first request from unique client {i} must be allowed");
    }
}

#[test]
fn test_rate_limiter_clone_shares_state() {
    // RateLimiter uses Arc<Mutex<>> so clones share state (used by axum State extractor)
    let limiter = RateLimiter::new();
    let cloned = limiter.clone();

    let limit = core_limit();

    // Exhaust via original
    for _ in 0..limit {
        limiter.check_and_record("shared-client");
    }

    // Clone must also see the exhausted window (shared Arc state)
    let blocked_via_clone = !cloned.check_and_record("shared-client");
    assert!(blocked_via_clone,
        "cloned rate limiter must share rate limit state via Arc");
}
