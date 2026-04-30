// AUTARCH Sovereign — Highway Metrics
// RAM-only throughput, latency, and sovereignty score tracking.
// Zero-Trace: no telemetry, no external reporting.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::levels::IntelligenceLevel;

// ─── LatencySample ───────────────────────────────────────────────────────────

/// A single end-to-end routing latency measurement (microseconds).
#[derive(Debug, Clone, Copy)]
struct LatencySample {
    value_us: u64,
}

// ─── LatencyHistogram ─────────────────────────────────────────────────────────

/// A sliding-window latency histogram keeping the last N samples.
#[derive(Debug)]
struct LatencyHistogram {
    samples: VecDeque<LatencySample>,
    limit: usize,
}

impl LatencyHistogram {
    fn new(limit: usize) -> Self {
        Self {
            samples: VecDeque::new(),
            limit,
        }
    }

    fn push(&mut self, value_us: u64) {
        if self.samples.len() >= self.limit {
            self.samples.pop_front();
        }
        self.samples.push_back(LatencySample { value_us });
    }

    fn p50(&self) -> Option<u64> {
        self.percentile(50)
    }

    fn p95(&self) -> Option<u64> {
        self.percentile(95)
    }

    fn p99(&self) -> Option<u64> {
        self.percentile(99)
    }

    fn mean(&self) -> Option<u64> {
        if self.samples.is_empty() {
            return None;
        }
        let sum: u64 = self.samples.iter().map(|s| s.value_us).sum();
        Some(sum / self.samples.len() as u64)
    }

    fn percentile(&self, p: usize) -> Option<u64> {
        if self.samples.is_empty() {
            return None;
        }
        let mut sorted: Vec<u64> = self.samples.iter().map(|s| s.value_us).collect();
        sorted.sort_unstable();
        let idx = ((p as f64 / 100.0) * (sorted.len() - 1) as f64).round() as usize;
        Some(sorted[idx.min(sorted.len() - 1)])
    }

    fn count(&self) -> usize {
        self.samples.len()
    }
}

// ─── SovereigntyTracker ───────────────────────────────────────────────────────

/// Tracks a rolling average sovereignty score across the last N packets.
#[derive(Debug)]
struct SovereigntyTracker {
    scores: VecDeque<u8>,
    limit: usize,
}

impl SovereigntyTracker {
    fn new(limit: usize) -> Self {
        Self {
            scores: VecDeque::new(),
            limit,
        }
    }

    fn push(&mut self, score: u8) {
        if self.scores.len() >= self.limit {
            self.scores.pop_front();
        }
        self.scores.push_back(score);
    }

    fn average(&self) -> f64 {
        if self.scores.is_empty() {
            return 100.0;
        }
        let sum: u64 = self.scores.iter().map(|&s| s as u64).sum();
        sum as f64 / self.scores.len() as f64
    }
}

// ─── LevelThroughput ─────────────────────────────────────────────────────────

/// Per-level packet counters.
#[derive(Debug, Default)]
struct LevelCounters {
    l0: AtomicU64,
    l1: AtomicU64,
    l2: AtomicU64,
    l3: AtomicU64,
    l4: AtomicU64,
}

impl LevelCounters {
    fn increment(&self, level: &IntelligenceLevel) {
        match level {
            IntelligenceLevel::L0RawIntent => {
                self.l0.fetch_add(1, Ordering::Relaxed);
            }
            IntelligenceLevel::L1StructuredIntent => {
                self.l1.fetch_add(1, Ordering::Relaxed);
            }
            IntelligenceLevel::L2BsmCTokens => {
                self.l2.fetch_add(1, Ordering::Relaxed);
            }
            IntelligenceLevel::L3SemanticAst => {
                self.l3.fetch_add(1, Ordering::Relaxed);
            }
            IntelligenceLevel::L4BinaryArtifact => {
                self.l4.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    fn snapshot(&self) -> [u64; 5] {
        [
            self.l0.load(Ordering::Relaxed),
            self.l1.load(Ordering::Relaxed),
            self.l2.load(Ordering::Relaxed),
            self.l3.load(Ordering::Relaxed),
            self.l4.load(Ordering::Relaxed),
        ]
    }
}

// ─── HighwayMetrics ───────────────────────────────────────────────────────────

/// Thread-safe, RAM-only metrics collector for the A.I. Highway.
///
/// All counters and histograms live in RAM and are **never** flushed to disk
/// or sent to any external service (Zero-Trace, No-Telemetry).
#[derive(Debug)]
pub struct HighwayMetrics {
    started_at: Instant,
    started_at_utc: DateTime<Utc>,

    // Counters.
    packets_routed: AtomicU64,
    packets_elevated: AtomicU64,
    packets_rejected: AtomicU64,
    signals_broadcast: AtomicU64,
    interchange_transitions: AtomicU64,
    toll_gate_rejections: AtomicU64,

    // Per-level throughput.
    level_counters: Arc<LevelCounters>,

    // Latency.
    route_latency: Arc<Mutex<LatencyHistogram>>,
    elevate_latency: Arc<Mutex<LatencyHistogram>>,

    // Sovereignty score tracker.
    sovereignty: Arc<Mutex<SovereigntyTracker>>,
}

impl HighwayMetrics {
    const HISTOGRAM_LIMIT: usize = 1024;
    const SOVEREIGNTY_WINDOW: usize = 500;

    pub fn new() -> Self {
        Self {
            started_at: Instant::now(),
            started_at_utc: Utc::now(),
            packets_routed: AtomicU64::new(0),
            packets_elevated: AtomicU64::new(0),
            packets_rejected: AtomicU64::new(0),
            signals_broadcast: AtomicU64::new(0),
            interchange_transitions: AtomicU64::new(0),
            toll_gate_rejections: AtomicU64::new(0),
            level_counters: Arc::new(LevelCounters::default()),
            route_latency: Arc::new(Mutex::new(LatencyHistogram::new(Self::HISTOGRAM_LIMIT))),
            elevate_latency: Arc::new(Mutex::new(LatencyHistogram::new(Self::HISTOGRAM_LIMIT))),
            sovereignty: Arc::new(Mutex::new(SovereigntyTracker::new(
                Self::SOVEREIGNTY_WINDOW,
            ))),
        }
    }

    // ── Record methods ───────────────────────────────────────────────────────

    pub fn record_route(&self, latency_us: u64, level: &IntelligenceLevel, sovereignty_score: u8) {
        self.packets_routed.fetch_add(1, Ordering::Relaxed);
        self.level_counters.increment(level);
        if let Ok(mut h) = self.route_latency.lock() {
            h.push(latency_us);
        }
        if let Ok(mut s) = self.sovereignty.lock() {
            s.push(sovereignty_score);
        }
    }

    pub fn record_elevation(&self, latency_us: u64) {
        self.packets_elevated.fetch_add(1, Ordering::Relaxed);
        self.interchange_transitions.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut h) = self.elevate_latency.lock() {
            h.push(latency_us);
        }
    }

    pub fn record_rejection(&self, toll_gate: bool) {
        self.packets_rejected.fetch_add(1, Ordering::Relaxed);
        if toll_gate {
            self.toll_gate_rejections.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn record_signal(&self) {
        self.signals_broadcast.fetch_add(1, Ordering::Relaxed);
    }

    // ── Snapshot ─────────────────────────────────────────────────────────────

    /// Take a full immutable snapshot of the current metrics.
    pub fn snapshot(&self) -> HighwayMetricsSnapshot {
        let route_lat = self.route_latency.lock().ok();
        let elev_lat = self.elevate_latency.lock().ok();
        let sov = self.sovereignty.lock().ok();

        HighwayMetricsSnapshot {
            uptime_secs: self.started_at.elapsed().as_secs(),
            started_at: self.started_at_utc,
            packets_routed: self.packets_routed.load(Ordering::Relaxed),
            packets_elevated: self.packets_elevated.load(Ordering::Relaxed),
            packets_rejected: self.packets_rejected.load(Ordering::Relaxed),
            signals_broadcast: self.signals_broadcast.load(Ordering::Relaxed),
            interchange_transitions: self.interchange_transitions.load(Ordering::Relaxed),
            toll_gate_rejections: self.toll_gate_rejections.load(Ordering::Relaxed),
            level_throughput: self.level_counters.snapshot(),
            route_latency_mean_us: route_lat.as_ref().and_then(|h| h.mean()),
            route_latency_p50_us: route_lat.as_ref().and_then(|h| h.p50()),
            route_latency_p95_us: route_lat.as_ref().and_then(|h| h.p95()),
            route_latency_p99_us: route_lat.as_ref().and_then(|h| h.p99()),
            elevate_latency_mean_us: elev_lat.as_ref().and_then(|h| h.mean()),
            elevate_latency_p95_us: elev_lat.as_ref().and_then(|h| h.p95()),
            sovereignty_score_avg: sov.as_ref().map(|s| s.average()).unwrap_or(100.0),
            route_sample_count: route_lat.as_ref().map(|h| h.count()).unwrap_or(0),
        }
    }

    /// Convenience: return the current average sovereignty score.
    pub fn sovereignty_score(&self) -> f64 {
        self.sovereignty
            .lock()
            .map(|s| s.average())
            .unwrap_or(100.0)
    }

    /// Packets routed since startup.
    pub fn packets_routed(&self) -> u64 {
        self.packets_routed.load(Ordering::Relaxed)
    }

    /// Packets rejected since startup.
    pub fn packets_rejected(&self) -> u64 {
        self.packets_rejected.load(Ordering::Relaxed)
    }

    /// Highway uptime.
    pub fn uptime(&self) -> Duration {
        self.started_at.elapsed()
    }
}

impl Default for HighwayMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// An immutable point-in-time snapshot of [`HighwayMetrics`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighwayMetricsSnapshot {
    pub uptime_secs: u64,
    pub started_at: DateTime<Utc>,

    pub packets_routed: u64,
    pub packets_elevated: u64,
    pub packets_rejected: u64,
    pub signals_broadcast: u64,
    pub interchange_transitions: u64,
    pub toll_gate_rejections: u64,

    /// Throughput per level: [L0, L1, L2, L3, L4].
    pub level_throughput: [u64; 5],

    pub route_latency_mean_us: Option<u64>,
    pub route_latency_p50_us: Option<u64>,
    pub route_latency_p95_us: Option<u64>,
    pub route_latency_p99_us: Option<u64>,

    pub elevate_latency_mean_us: Option<u64>,
    pub elevate_latency_p95_us: Option<u64>,

    /// Rolling average sovereignty score (higher = better, max 100).
    pub sovereignty_score_avg: f64,
    /// Number of latency samples in the route histogram.
    pub route_sample_count: usize,
}

impl HighwayMetricsSnapshot {
    /// `true` if the highway is operating within sovereign parameters.
    pub fn is_sovereign(&self) -> bool {
        self.sovereignty_score_avg >= 80.0 && self.toll_gate_rejections == 0
    }

    /// Rejection rate as a fraction (0.0–1.0).
    pub fn rejection_rate(&self) -> f64 {
        let total = self.packets_routed + self.packets_rejected;
        if total == 0 {
            return 0.0;
        }
        self.packets_rejected as f64 / total as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_and_snapshot() {
        let m = HighwayMetrics::new();
        m.record_route(250, &IntelligenceLevel::L0RawIntent, 95);
        m.record_route(300, &IntelligenceLevel::L0RawIntent, 90);
        m.record_elevation(150);
        m.record_rejection(true);

        let snap = m.snapshot();
        assert_eq!(snap.packets_routed, 2);
        assert_eq!(snap.packets_elevated, 1);
        assert_eq!(snap.packets_rejected, 1);
        assert_eq!(snap.toll_gate_rejections, 1);
        assert_eq!(snap.level_throughput[0], 2); // L0
        assert!(snap.route_latency_mean_us.is_some());
        assert!(snap.sovereignty_score_avg > 80.0);
    }

    #[test]
    fn rejection_rate_calculation() {
        let m = HighwayMetrics::new();
        m.record_route(100, &IntelligenceLevel::L1StructuredIntent, 100);
        m.record_rejection(false);

        let snap = m.snapshot();
        assert!((snap.rejection_rate() - 0.5).abs() < 0.01);
    }

    #[test]
    fn latency_percentiles() {
        let m = HighwayMetrics::new();
        for i in 0..100u64 {
            m.record_route(i * 10, &IntelligenceLevel::L2BsmCTokens, 100);
        }
        let snap = m.snapshot();
        assert!(snap.route_latency_p50_us.is_some());
        assert!(snap.route_latency_p99_us > snap.route_latency_p50_us);
    }
}
