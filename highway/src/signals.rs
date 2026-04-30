// AUTARCH Sovereign — Signal Bus
// Inter-lane / inter-component event system.
// Zero-Trace: signals are RAM-only; they are never persisted or logged externally.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};
use uuid::Uuid;

use crate::error::HighwayError;
use crate::levels::IntelligenceLevel;

// ─── SignalKind ───────────────────────────────────────────────────────────────

/// Categorises highway signals so subscribers can filter by interest.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SignalKind {
    /// A packet successfully traversed a level interchange.
    PacketElevated,
    /// A packet was rejected at a TollGate.
    PacketRejected,
    /// A lane reached its capacity watermark.
    LaneCapacityWarning,
    /// A lane drained to zero (all packets processed).
    LaneDrained,
    /// Load balancer redistributed load across nodes.
    LoadRebalanced,
    /// Highway-wide health check result.
    HealthCheck,
    /// A namespace triggered the rate limiter.
    RateLimitTriggered,
    /// Sovereignty violation detected.
    SovereigntyAlert,
    /// Custom / application-defined signal.
    Custom(String),
}

impl std::fmt::Display for SignalKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PacketElevated => write!(f, "PacketElevated"),
            Self::PacketRejected => write!(f, "PacketRejected"),
            Self::LaneCapacityWarning => write!(f, "LaneCapacityWarning"),
            Self::LaneDrained => write!(f, "LaneDrained"),
            Self::LoadRebalanced => write!(f, "LoadRebalanced"),
            Self::HealthCheck => write!(f, "HealthCheck"),
            Self::RateLimitTriggered => write!(f, "RateLimitTriggered"),
            Self::SovereigntyAlert => write!(f, "SovereigntyAlert"),
            Self::Custom(name) => write!(f, "Custom:{name}"),
        }
    }
}

// ─── Signal ──────────────────────────────────────────────────────────────────

/// A single event broadcast on the [`SignalBus`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    /// Unique signal identifier.
    pub id: Uuid,
    /// Event category.
    pub kind: SignalKind,
    /// Optional source namespace (which component or packet triggered this signal).
    pub source_namespace: Option<String>,
    /// Optional packet id this signal relates to.
    pub packet_id: Option<Uuid>,
    /// Optional intelligence level context.
    pub level: Option<IntelligenceLevel>,
    /// Arbitrary payload for the signal (JSON for flexibility).
    pub payload: serde_json::Value,
    /// Wall-clock time the signal was created.
    pub created_at: DateTime<Utc>,
}

impl Signal {
    /// Create a new signal with the given kind and an optional JSON payload.
    pub fn new(kind: SignalKind, payload: serde_json::Value) -> Self {
        Self {
            id: Uuid::new_v4(),
            kind,
            source_namespace: None,
            packet_id: None,
            level: None,
            payload,
            created_at: Utc::now(),
        }
    }

    /// Builder: attach a source namespace.
    pub fn with_namespace(mut self, ns: impl Into<String>) -> Self {
        self.source_namespace = Some(ns.into());
        self
    }

    /// Builder: attach a related packet id.
    pub fn with_packet(mut self, packet_id: Uuid) -> Self {
        self.packet_id = Some(packet_id);
        self
    }

    /// Builder: attach an intelligence level context.
    pub fn with_level(mut self, level: IntelligenceLevel) -> Self {
        self.level = Some(level);
        self
    }

    /// Convenience: create a `PacketElevated` signal.
    pub fn packet_elevated(
        packet_id: Uuid,
        from: &IntelligenceLevel,
        to: &IntelligenceLevel,
        namespace: &str,
    ) -> Self {
        Signal::new(
            SignalKind::PacketElevated,
            serde_json::json!({
                "from": from.label(),
                "to": to.label(),
            }),
        )
        .with_packet(packet_id)
        .with_namespace(namespace)
        .with_level(to.clone())
    }

    /// Convenience: create a `PacketRejected` signal.
    pub fn packet_rejected(packet_id: Uuid, reason: &str, namespace: &str) -> Self {
        Signal::new(
            SignalKind::PacketRejected,
            serde_json::json!({ "reason": reason }),
        )
        .with_packet(packet_id)
        .with_namespace(namespace)
    }

    /// Convenience: create a `SovereigntyAlert` signal.
    pub fn sovereignty_alert(packet_id: Uuid, score: u8, namespace: &str) -> Self {
        Signal::new(
            SignalKind::SovereigntyAlert,
            serde_json::json!({ "score": score, "threshold": crate::levels::MIN_SOVEREIGNTY_SCORE }),
        )
        .with_packet(packet_id)
        .with_namespace(namespace)
    }
}

// ─── Subscriber ──────────────────────────────────────────────────────────────

/// A function that receives a [`Signal`] reference.
///
/// Subscribers are stored as boxed closures and called synchronously on
/// [`SignalBus::broadcast`].  They must not block — any heavy work should be
/// dispatched to a separate task.
pub type SubscriberFn = Box<dyn Fn(&Signal) + Send + Sync + 'static>;

/// A registered subscriber with an optional kind filter.
struct Subscriber {
    id: Uuid,
    /// `None` means "receive all signals".
    filter: Option<SignalKind>,
    handler: SubscriberFn,
}

// ─── SignalBus ────────────────────────────────────────────────────────────────

/// The highway's inter-component event bus.
///
/// Components subscribe to specific signal kinds (or all signals), and any
/// part of the highway can broadcast a [`Signal`].  All delivery is
/// synchronous and in-process — no network, no disk, Zero-Trace.
pub struct SignalBus {
    subscribers: Arc<Mutex<Vec<Subscriber>>>,
    /// Keeps the last N signals in a RAM ring-buffer for diagnostics.
    history: Arc<Mutex<std::collections::VecDeque<Signal>>>,
    history_limit: usize,
    is_active: Arc<Mutex<bool>>,
}

impl SignalBus {
    const DEFAULT_HISTORY_LIMIT: usize = 256;

    /// Create a new, active signal bus.
    pub fn new() -> Self {
        Self {
            subscribers: Arc::new(Mutex::new(Vec::new())),
            history: Arc::new(Mutex::new(std::collections::VecDeque::new())),
            history_limit: Self::DEFAULT_HISTORY_LIMIT,
            is_active: Arc::new(Mutex::new(true)),
        }
    }

    /// Register a subscriber for all signal kinds.
    ///
    /// Returns the subscriber's id so it can be removed later.
    pub fn subscribe_all(&self, handler: SubscriberFn) -> Result<Uuid, HighwayError> {
        self.add_subscriber(None, handler)
    }

    /// Register a subscriber for a specific signal kind only.
    pub fn subscribe(&self, kind: SignalKind, handler: SubscriberFn) -> Result<Uuid, HighwayError> {
        self.add_subscriber(Some(kind), handler)
    }

    /// Remove a previously registered subscriber.
    pub fn unsubscribe(&self, subscriber_id: Uuid) -> Result<(), HighwayError> {
        let mut subs = self
            .subscribers
            .lock()
            .map_err(|e| HighwayError::Internal(format!("subscribers mutex poisoned: {e}")))?;
        subs.retain(|s| s.id != subscriber_id);
        Ok(())
    }

    /// Broadcast `signal` to all matching subscribers.
    ///
    /// Returns `Err(SignalBusShutdown)` if the bus has been shut down.
    /// Individual subscriber errors do not abort delivery — all matching
    /// subscribers receive the signal.
    pub fn broadcast(&self, signal: Signal) -> Result<(), HighwayError> {
        // Check bus is active.
        {
            let active = self
                .is_active
                .lock()
                .map_err(|e| HighwayError::Internal(format!("is_active mutex poisoned: {e}")))?;
            if !*active {
                return Err(HighwayError::SignalBusShutdown {
                    signal_kind: signal.kind.to_string(),
                });
            }
        }

        debug!(
            signal_id = %signal.id,
            kind = %signal.kind,
            "signal bus: broadcasting"
        );

        // Store in history ring-buffer.
        {
            let mut hist = self
                .history
                .lock()
                .map_err(|e| HighwayError::Internal(format!("history mutex poisoned: {e}")))?;
            if hist.len() >= self.history_limit {
                hist.pop_front();
            }
            hist.push_back(signal.clone());
        }

        // Deliver to subscribers.
        let subs = self
            .subscribers
            .lock()
            .map_err(|e| HighwayError::Internal(format!("subscribers mutex poisoned: {e}")))?;

        for sub in subs.iter() {
            let matches = match &sub.filter {
                None => true,
                Some(f) => f == &signal.kind,
            };
            if matches {
                (sub.handler)(&signal);
            }
        }

        Ok(())
    }

    /// Shut down the bus — subsequent `broadcast` calls will return an error.
    pub fn shutdown(&self) -> Result<(), HighwayError> {
        let mut active = self
            .is_active
            .lock()
            .map_err(|e| HighwayError::Internal(format!("is_active mutex poisoned: {e}")))?;
        *active = false;
        warn!("signal bus: shutdown");
        Ok(())
    }

    /// Returns whether the bus is currently active.
    pub fn is_active(&self) -> bool {
        self.is_active.lock().map(|a| *a).unwrap_or(false)
    }

    /// Snapshot of the recent signal history (latest first).
    pub fn recent_signals(&self, limit: usize) -> Vec<Signal> {
        self.history
            .lock()
            .map(|hist| hist.iter().rev().take(limit).cloned().collect())
            .unwrap_or_default()
    }

    /// Count signals in history by kind.
    pub fn count_by_kind(&self) -> HashMap<String, usize> {
        self.history
            .lock()
            .map(|hist| {
                let mut map: HashMap<String, usize> = HashMap::new();
                for sig in hist.iter() {
                    *map.entry(sig.kind.to_string()).or_insert(0) += 1;
                }
                map
            })
            .unwrap_or_default()
    }

    fn add_subscriber(
        &self,
        filter: Option<SignalKind>,
        handler: SubscriberFn,
    ) -> Result<Uuid, HighwayError> {
        let id = Uuid::new_v4();
        let mut subs = self
            .subscribers
            .lock()
            .map_err(|e| HighwayError::Internal(format!("subscribers mutex poisoned: {e}")))?;
        subs.push(Subscriber {
            id,
            filter,
            handler,
        });
        Ok(id)
    }
}

impl Default for SignalBus {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for SignalBus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sub_count = self.subscribers.lock().map(|s| s.len()).unwrap_or(0);
        let hist_len = self.history.lock().map(|h| h.len()).unwrap_or(0);
        f.debug_struct("SignalBus")
            .field("subscribers", &sub_count)
            .field("history_len", &hist_len)
            .field("is_active", &self.is_active())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn broadcast_reaches_all_subscribers() {
        let bus = SignalBus::new();
        let counter = Arc::new(AtomicUsize::new(0));

        let c1 = Arc::clone(&counter);
        bus.subscribe_all(Box::new(move |_| {
            c1.fetch_add(1, Ordering::Relaxed);
        }))
        .unwrap();

        let c2 = Arc::clone(&counter);
        bus.subscribe_all(Box::new(move |_| {
            c2.fetch_add(1, Ordering::Relaxed);
        }))
        .unwrap();

        bus.broadcast(Signal::new(SignalKind::HealthCheck, serde_json::json!({})))
            .unwrap();

        assert_eq!(counter.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn kind_filter_is_respected() {
        let bus = SignalBus::new();
        let counter = Arc::new(AtomicUsize::new(0));

        let c = Arc::clone(&counter);
        bus.subscribe(
            SignalKind::PacketElevated,
            Box::new(move |_| {
                c.fetch_add(1, Ordering::Relaxed);
            }),
        )
        .unwrap();

        // This should NOT reach the subscriber.
        bus.broadcast(Signal::new(SignalKind::HealthCheck, serde_json::json!({})))
            .unwrap();
        assert_eq!(counter.load(Ordering::Relaxed), 0);

        // This SHOULD reach the subscriber.
        bus.broadcast(Signal::new(
            SignalKind::PacketElevated,
            serde_json::json!({}),
        ))
        .unwrap();
        assert_eq!(counter.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn bus_shutdown_blocks_broadcast() {
        let bus = SignalBus::new();
        bus.shutdown().unwrap();
        let result = bus.broadcast(Signal::new(SignalKind::HealthCheck, serde_json::json!({})));
        assert!(matches!(
            result,
            Err(HighwayError::SignalBusShutdown { .. })
        ));
    }

    #[test]
    fn recent_signals_ordered_latest_first() {
        let bus = SignalBus::new();
        bus.broadcast(Signal::new(
            SignalKind::HealthCheck,
            serde_json::json!({ "n": 1 }),
        ))
        .unwrap();
        bus.broadcast(Signal::new(
            SignalKind::LoadRebalanced,
            serde_json::json!({ "n": 2 }),
        ))
        .unwrap();
        let recent = bus.recent_signals(2);
        assert_eq!(recent[0].kind, SignalKind::LoadRebalanced);
        assert_eq!(recent[1].kind, SignalKind::HealthCheck);
    }
}
