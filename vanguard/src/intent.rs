// AUTARCH Sovereign — Vanguard Intent Layer
// BSM-C v7.0.0 · Bridges RAMemory recall patterns to agent goal-seeking logic.
//
// Flow: raw string ──► IntentResolver ──► IntentVector ──► IntentQueue
//       IntentQueue is a priority-ordered work list for the agent runtime.
//
// Each `IntentVector` aligns with the L1 Schema from autarch-ide:
//   goal       = L1.raw_intent enriched
//   context    = L1.context_tags
//   priority   = L1.priority_hint
//   trace_id   = carried from AgentContext
//
// Article IV.3 — intent is the sovereign unit of agent tasking.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use uuid::Uuid;

use crate::{AgentContext, VanguardError};

// ── IntentPriority ────────────────────────────────────────────────────────────

/// Priority level for sovereign intent vectors.
///
/// Higher variants are processed first — `Critical` before `Low`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum IntentPriority {
    Low      = 0,
    Normal   = 1,
    High     = 2,
    Critical = 3,
}

impl IntentPriority {
    fn from_score(score: u8) -> Self {
        match score {
            0..=24  => Self::Low,
            25..=49 => Self::Normal,
            50..=74 => Self::High,
            _       => Self::Critical,
        }
    }
}

impl std::fmt::Display for IntentPriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Low      => "Low",
            Self::Normal   => "Normal",
            Self::High     => "High",
            Self::Critical => "Critical",
        };
        write!(f, "{s}")
    }
}

// ── IntentVector ──────────────────────────────────────────────────────────────

/// A resolved, enriched, context-aware agent goal.
///
/// Produced by `IntentResolver::resolve()` — the output bridges the raw
/// developer string from `AgentContext.intent` to a structured goal
/// that the agent's execution engine can act on.
///
/// # L1 Schema alignment
///
/// | IntentVector field | autarch-ide L1 field  |
/// |--------------------|------------------------|
/// | `goal`             | `raw_intent` (trimmed) |
/// | `context_tags`     | `context_tags`         |
/// | `priority`         | `priority_hint`        |
/// | `origin_trace_id`  | `trace_id`             |
/// | `namespace`        | `namespace`            |
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntentVector {
    /// Unique ID for this intent vector.
    pub id: Uuid,
    /// The primary goal statement — trimmed, normalised.
    pub goal: String,
    /// Context tags extracted or inferred from the raw intent + namespace.
    pub context_tags: Vec<String>,
    /// Execution priority.
    pub priority: IntentPriority,
    /// Trace ID carried from the originating `AgentContext`.
    pub origin_trace_id: Uuid,
    /// Sovereign namespace (e.g. "autarch.forge").
    pub namespace: String,
    /// Wall-clock time when this vector was resolved.
    pub resolved_at: DateTime<Utc>,
    /// Copy of the original raw intent string (for audit purposes).
    pub raw_intent: String,
}

impl IntentVector {
    /// Construct directly (use `IntentResolver::resolve()` in production code).
    pub fn new(
        goal: impl Into<String>,
        context_tags: Vec<String>,
        priority: IntentPriority,
        origin_trace_id: Uuid,
        namespace: impl Into<String>,
        raw_intent: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            goal: goal.into(),
            context_tags,
            priority,
            origin_trace_id,
            namespace: namespace.into(),
            resolved_at: Utc::now(),
            raw_intent: raw_intent.into(),
        }
    }
}

// ── IntentResolver ────────────────────────────────────────────────────────────

/// Parses a raw string from `AgentContext.intent` into a structured `IntentVector`.
///
/// The resolver applies a lightweight keyword analysis to:
/// 1. Normalise and trim the goal statement.
/// 2. Extract context tags from delimiters (`#tag`, `[tag]`, `@ctx`).
/// 3. Score the intent for priority (keyword-based heuristic).
/// 4. Carry the trace_id and namespace through unchanged.
///
/// This is the bridge between the L0 raw string and the L1 structured schema.
pub struct IntentResolver;

impl IntentResolver {
    /// Resolve a raw intent string into a structured `IntentVector`.
    ///
    /// # Errors
    ///
    /// Returns `IntentUnresolvable` if the raw string is empty or consists
    /// only of whitespace after stripping tag annotations.
    pub fn resolve(ctx: &AgentContext) -> Result<IntentVector, VanguardError> {
        let raw = ctx.intent.trim();

        if raw.is_empty() {
            return Err(VanguardError::IntentUnresolvable {
                raw: ctx.intent.clone(),
                reason: "intent string is empty".into(),
            });
        }

        // Extract #tag, @ctx, [tag] annotations as context tags.
        let context_tags = Self::extract_tags(raw, &ctx.namespace);

        // Strip annotation tokens to form the clean goal statement.
        let goal = Self::strip_annotations(raw);

        if goal.is_empty() {
            return Err(VanguardError::IntentUnresolvable {
                raw: raw.to_string(),
                reason: "goal is empty after stripping annotations".into(),
            });
        }

        let priority = Self::score_priority(&goal, &context_tags);

        tracing::debug!(
            trace_id = %ctx.trace_id,
            goal = %goal,
            priority = %priority,
            tags = ?context_tags,
            "IntentResolver: resolved L1 IntentVector"
        );

        Ok(IntentVector::new(
            goal,
            context_tags,
            priority,
            ctx.trace_id,
            ctx.namespace.clone(),
            raw,
        ))
    }

    // ── Private helpers ───────────────────────────────────────────────────────

    fn extract_tags(raw: &str, namespace: &str) -> Vec<String> {
        let mut tags: Vec<String> = Vec::new();

        // Namespace always contributes a tag (e.g. "autarch.forge" → "forge").
        if let Some(last) = namespace.rsplit('.').next() {
            tags.push(last.to_string());
        }

        // Extract #word, @word, [word] patterns.
        for token in raw.split_whitespace() {
            if let Some(t) = token.strip_prefix('#') {
                let tag = t.trim_matches(|c: char| !c.is_alphanumeric());
                if !tag.is_empty() {
                    tags.push(tag.to_string());
                }
            } else if let Some(t) = token.strip_prefix('@') {
                let tag = t.trim_matches(|c: char| !c.is_alphanumeric());
                if !tag.is_empty() {
                    tags.push(format!("ctx:{tag}"));
                }
            } else if token.starts_with('[') && token.ends_with(']') {
                let tag = &token[1..token.len() - 1];
                if !tag.is_empty() {
                    tags.push(tag.to_string());
                }
            }
        }

        tags.dedup();
        tags
    }

    fn strip_annotations(raw: &str) -> String {
        raw.split_whitespace()
            .filter(|t| {
                !t.starts_with('#')
                    && !t.starts_with('@')
                    && !(t.starts_with('[') && t.ends_with(']'))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn score_priority(goal: &str, tags: &[String]) -> IntentPriority {
        let lower = goal.to_lowercase();
        let tag_str = tags.join(" ").to_lowercase();

        let mut score: u8 = 25; // Normal baseline

        // Critical escalators
        if lower.contains("critical") || lower.contains("emergency") ||
           lower.contains("breach") || lower.contains("zero-day") ||
           tag_str.contains("critical") {
            return IntentPriority::Critical;
        }

        // High escalators
        if lower.contains("urgent") || lower.contains("security") ||
           lower.contains("audit") || lower.contains("terminate") ||
           lower.contains("halt") {
            score = score.saturating_add(30);
        }

        // High tags
        if tag_str.contains("judges") || tag_str.contains("protection") {
            score = score.saturating_add(20);
        }

        // Low signals
        if lower.contains("background") || lower.contains("when idle") ||
           lower.contains("low priority") {
            score = score.saturating_sub(20);
        }

        IntentPriority::from_score(score)
    }
}

// ── IntentQueue ───────────────────────────────────────────────────────────────

/// Wrapper to make `IntentVector` orderable by priority for the `BinaryHeap`.
#[derive(Debug)]
struct QueueEntry {
    vector: IntentVector,
}

impl PartialEq for QueueEntry {
    fn eq(&self, other: &Self) -> bool {
        self.vector.priority == other.vector.priority
    }
}

impl Eq for QueueEntry {}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Higher priority → processed first (max-heap).
        self.vector.priority.cmp(&other.vector.priority)
    }
}

/// Priority-ordered work queue of `IntentVector` items.
///
/// Uses a `BinaryHeap` so `Critical` intents are always dequeued first.
/// Zero-Trace: entirely RAM-resident.
pub struct IntentQueue {
    heap: BinaryHeap<QueueEntry>,
}

impl IntentQueue {
    pub fn new() -> Self {
        Self { heap: BinaryHeap::new() }
    }

    /// Push an `IntentVector` into the queue.
    pub fn push(&mut self, vector: IntentVector) {
        self.heap.push(QueueEntry { vector });
    }

    /// Pop the highest-priority `IntentVector` from the queue.
    pub fn pop(&mut self) -> Option<IntentVector> {
        self.heap.pop().map(|e| e.vector)
    }

    /// Peek at the highest-priority vector without removing it.
    pub fn peek(&self) -> Option<&IntentVector> {
        self.heap.peek().map(|e| &e.vector)
    }

    /// Number of pending intent vectors.
    pub fn len(&self) -> usize {
        self.heap.len()
    }

    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }
}

impl Default for IntentQueue {
    fn default() -> Self {
        Self::new()
    }
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AgentContext;

    fn ctx(intent: &str) -> AgentContext {
        AgentContext::new("autarch.forge", intent, "test")
    }

    #[test]
    fn resolver_produces_valid_vector() {
        let c = ctx("build the sovereign workspace");
        let v = IntentResolver::resolve(&c).unwrap();
        assert_eq!(v.goal, "build the sovereign workspace");
        assert!(v.context_tags.contains(&"forge".to_string()));
        assert_eq!(v.priority, IntentPriority::Normal);
    }

    #[test]
    fn resolver_extracts_hash_tags() {
        let c = ctx("run audit #security #judges");
        let v = IntentResolver::resolve(&c).unwrap();
        assert!(v.context_tags.contains(&"security".to_string()));
        assert!(v.context_tags.contains(&"judges".to_string()));
    }

    #[test]
    fn resolver_scores_critical_intent() {
        let c = ctx("critical breach detected — halt all agents");
        let v = IntentResolver::resolve(&c).unwrap();
        assert_eq!(v.priority, IntentPriority::Critical);
    }

    #[test]
    fn resolver_scores_low_intent() {
        let c = ctx("run background cleanup low priority");
        let v = IntentResolver::resolve(&c).unwrap();
        assert_eq!(v.priority, IntentPriority::Low);
    }

    #[test]
    fn resolver_empty_intent_errors() {
        let c = ctx("  ");
        assert!(matches!(IntentResolver::resolve(&c), Err(VanguardError::IntentUnresolvable { .. })));
    }

    #[test]
    fn intent_queue_priority_order() {
        let mut q = IntentQueue::new();

        let low  = IntentResolver::resolve(&ctx("background task low priority")).unwrap();
        let high = IntentResolver::resolve(&ctx("urgent security audit")).unwrap();
        let crit = IntentResolver::resolve(&ctx("critical breach halt")).unwrap();

        q.push(low);
        q.push(crit);
        q.push(high);

        assert_eq!(q.pop().unwrap().priority, IntentPriority::Critical);
        assert_eq!(q.pop().unwrap().priority, IntentPriority::High);
        assert_eq!(q.pop().unwrap().priority, IntentPriority::Low);
        assert!(q.is_empty());
    }

    #[test]
    fn intent_vector_carries_trace_id() {
        let c = ctx("invoke oracle");
        let trace = c.trace_id;
        let v = IntentResolver::resolve(&c).unwrap();
        assert_eq!(v.origin_trace_id, trace);
    }
}
