// A06 — ADHDAI Rate Limiting / Throttler
// Why: burst engine must not overwhelm Venice AI or the system.
//      2 bursts/sec/core prevents runaway processing loops.
// Zero-Trace: throttle state is RAM-only (Article II).

use std::time::{Duration, Instant};

const MAX_BURSTS_PER_SECOND_PER_CORE: usize = 2;

/// Per-core burst throttler.
/// Enforces a maximum of 2 burst operations per second per logical core.
pub struct BurstThrottler {
    window_start: Instant,
    count: usize,
    limit: usize,
}

impl BurstThrottler {
    pub fn new() -> Self {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        Self {
            window_start: Instant::now(),
            count: 0,
            limit: MAX_BURSTS_PER_SECOND_PER_CORE * cores,
        }
    }

    /// Attempt to acquire a burst slot. Returns true if allowed.
    pub fn try_acquire(&mut self) -> bool {
        let now = Instant::now();
        if now.duration_since(self.window_start) >= Duration::from_secs(1) {
            self.window_start = now;
            self.count = 0;
        }
        if self.count < self.limit {
            self.count += 1;
            true
        } else {
            false
        }
    }

    /// Block until a slot is available (cooperative).
    pub async fn acquire(&mut self) {
        while !self.try_acquire() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    pub fn limit(&self) -> usize { self.limit }

    pub fn remaining(&self) -> usize {
        self.limit.saturating_sub(self.count)
    }
}

impl Default for BurstThrottler {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_throttler_allows_up_to_limit() {
        let mut t = BurstThrottler { window_start: Instant::now(), count: 0, limit: 2 };
        assert!(t.try_acquire());
        assert!(t.try_acquire());
        assert!(!t.try_acquire()); // Third denied
    }

    #[test]
    fn test_throttler_resets_after_window() {
        let mut t = BurstThrottler {
            window_start: Instant::now() - Duration::from_secs(2),
            count: 10,
            limit: 2,
        };
        // Window has expired, should reset
        assert!(t.try_acquire());
        assert_eq!(t.count, 1);
    }
}
