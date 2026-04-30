use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// Burst Engine — manages hyperfocus work sessions.
/// A burst is a focused work window of 15-90 minutes with
/// a defined task and automatic context preservation.
pub struct BurstEngine {
    current_burst: Option<Burst>,
    history: Vec<CompletedBurst>, // RAM-only
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Burst {
    pub task: String,
    pub namespace: String,
    pub duration_minutes: u32,
    #[serde(skip)]
    pub started_at: Option<Instant>,
}

#[derive(Debug)]
pub struct CompletedBurst {
    pub task: String,
    pub actual_duration: Duration,
    pub context_snapshot: String,
}

impl BurstEngine {
    pub fn new() -> Self {
        Self { current_burst: None, history: Vec::new() }
    }

    pub fn start_burst(&mut self, task: impl Into<String>, namespace: impl Into<String>, duration_minutes: u32) {
        self.current_burst = Some(Burst {
            task: task.into(),
            namespace: namespace.into(),
            duration_minutes,
            started_at: Some(Instant::now()),
        });
    }

    pub fn end_burst(&mut self, context_snapshot: impl Into<String>) {
        if let Some(burst) = self.current_burst.take() {
            let duration = burst.started_at
                .map(|s| s.elapsed())
                .unwrap_or(Duration::ZERO);

            self.history.push(CompletedBurst {
                task: burst.task,
                actual_duration: duration,
                context_snapshot: context_snapshot.into(),
            });
        }
    }

    pub fn current(&self) -> Option<&Burst> {
        self.current_burst.as_ref()
    }

    pub fn history_count(&self) -> usize {
        self.history.len()
    }
}

impl Default for BurstEngine {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LATENCY_BUDGET_MS: u128 = 340;

    #[test]
    fn burst_start_under_340ms() {
        let t = Instant::now();
        let mut engine = BurstEngine::new();
        engine.start_burst(
            "Compile BSM-C intent pipeline for sovereign workspace generation",
            "autarch.core.bsm-c",
            25,
        );
        let elapsed = t.elapsed().as_millis();
        assert!(
            elapsed < LATENCY_BUDGET_MS,
            "BurstEngine::start_burst took {elapsed}ms — must be < {LATENCY_BUDGET_MS}ms (BSM-C v7.0.0 latency budget)"
        );
    }

    #[test]
    fn burst_full_cycle_under_340ms() {
        let t = Instant::now();
        let mut engine = BurstEngine::new();
        engine.start_burst("Sovereign intent → workspace", "autarch.burst", 25);
        engine.end_burst("context: intent parsed → schema crystallised → forge compiled");
        let elapsed = t.elapsed().as_millis();
        assert!(
            elapsed < LATENCY_BUDGET_MS,
            "Full burst cycle (start + end) took {elapsed}ms — must be < {LATENCY_BUDGET_MS}ms"
        );
        assert_eq!(engine.history_count(), 1);
        assert!(engine.current().is_none());
    }

    #[test]
    fn burst_json_serialization_under_340ms() {
        let t = Instant::now();
        let mut engine = BurstEngine::new();
        engine.start_burst("Sovereign app build", "autarch.burst", 25);
        let json = serde_json::to_string(
            engine.current().expect("burst should be active after start_burst")
        ).expect("JSON serialisation");
        let elapsed = t.elapsed().as_millis();
        assert!(!json.is_empty());
        assert!(
            elapsed < LATENCY_BUDGET_MS,
            "Burst + JSON serialisation took {elapsed}ms — must be < {LATENCY_BUDGET_MS}ms"
        );
    }

    #[test]
    fn burst_engine_state_transitions() {
        let mut engine = BurstEngine::new();
        assert!(engine.current().is_none());
        assert_eq!(engine.history_count(), 0);

        engine.start_burst("task-a", "ns.a", 15);
        assert!(engine.current().is_some());
        assert_eq!(engine.current().expect("active").task, "task-a");

        engine.end_burst("ctx-a");
        assert!(engine.current().is_none());
        assert_eq!(engine.history_count(), 1);

        // Second burst
        engine.start_burst("task-b", "ns.b", 30);
        engine.end_burst("ctx-b");
        assert_eq!(engine.history_count(), 2);
    }

    #[test]
    fn burst_end_without_start_is_noop() {
        let mut engine = BurstEngine::new();
        engine.end_burst("no-op context");
        assert_eq!(engine.history_count(), 0);
    }

    #[test]
    fn burst_start_overwrites_existing() {
        let mut engine = BurstEngine::new();
        engine.start_burst("first", "ns", 10);
        engine.start_burst("second", "ns", 20);
        let current = engine.current().expect("burst active");
        assert_eq!(current.task, "second");
        assert_eq!(engine.history_count(), 0); // overwrite, not append
    }
}
