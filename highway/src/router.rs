// AUTARCH Sovereign — Highway Router
// Main routing engine: TollGate → LanePool → LoadBalancer → Interchange → Signal.

use std::sync::Arc;
use std::time::Instant;

use tracing::{debug, info, warn};

use crate::error::HighwayError;
use crate::interchange::Interchange;
use crate::lanes::LanePool;
use crate::levels::{IntelligenceLevel, Packet};
use crate::load_balancer::LoadBalancer;
use crate::metrics::HighwayMetrics;
use crate::signals::{Signal, SignalBus};
use crate::toll_gate::TollGate;

// ─── RouterConfig ─────────────────────────────────────────────────────────────

/// Configuration for the [`HighwayRouter`].
#[derive(Debug, Clone)]
pub struct RouterConfig {
    /// Maximum packets/second per namespace (passed to TollGate).
    pub rate_limit: u64,
    /// Whether to emit a signal for every successful level elevation.
    pub signal_on_elevation: bool,
    /// Whether to emit a signal for every TollGate rejection.
    pub signal_on_rejection: bool,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            rate_limit: 100,
            signal_on_elevation: true,
            signal_on_rejection: true,
        }
    }
}

// ─── HighwayRouter ────────────────────────────────────────────────────────────

/// The central routing engine of the A.I. Highway.
///
/// Wires together [`TollGate`], [`LanePool`], [`LoadBalancer`], [`Interchange`],
/// [`SignalBus`], and [`HighwayMetrics`] into a single coherent routing pipeline.
///
/// All routing is synchronous and RAM-only (Zero-Trace Protocol).
pub struct HighwayRouter {
    config: RouterConfig,
    toll_gate: Arc<TollGate>,
    lane_pool: Arc<LanePool>,
    load_balancer: Arc<LoadBalancer>,
    signal_bus: Arc<SignalBus>,
    metrics: Arc<HighwayMetrics>,
}

impl HighwayRouter {
    /// Create a router with default configuration and default components.
    pub fn new(signal_bus: Arc<SignalBus>, metrics: Arc<HighwayMetrics>) -> Self {
        let config = RouterConfig::default();
        Self::with_config(config, signal_bus, metrics)
    }

    /// Create a router with explicit configuration.
    pub fn with_config(
        config: RouterConfig,
        signal_bus: Arc<SignalBus>,
        metrics: Arc<HighwayMetrics>,
    ) -> Self {
        let toll_gate = Arc::new(TollGate::with_rate_limit(config.rate_limit));
        let lane_pool = Arc::new(LanePool::default_pool());
        let load_balancer = Arc::new(LoadBalancer::new());

        Self {
            config,
            toll_gate,
            lane_pool,
            load_balancer,
            signal_bus,
            metrics,
        }
    }

    // ── Public routing API ───────────────────────────────────────────────────

    /// Route a packet at its current level through the highway pipeline:
    ///
    /// 1. TollGate: sovereignty + namespace + rate-limit checks.
    /// 2. LanePool: enqueue into the appropriate lane.
    /// 3. LoadBalancer: dispatch to an available processing node.
    /// 4. Dequeue from lane (simulates processing completion).
    ///
    /// Returns the packet unchanged (routing does not elevate the level; use
    /// [`HighwayRouter::elevate`] for level transitions).
    pub fn route(&self, packet: Packet) -> Result<Packet, HighwayError> {
        let start = Instant::now();

        debug!(
            packet_id = %packet.id,
            level = %packet.level,
            namespace = %packet.namespace,
            "router: route start"
        );

        // 1 — TollGate.
        if let Err(e) = self.toll_gate.check(&packet) {
            self.handle_rejection(&packet, &e);
            return Err(e);
        }

        // 2 — Enqueue into appropriate lane.
        let lane = self.lane_pool.acquire_for_level(&packet.level)?;
        lane.enqueue(packet.clone())?;

        // 3 — Dispatch to load balancer.
        let decision = match self.load_balancer.dispatch(&packet) {
            Ok(d) => d,
            Err(e) => {
                // Remove from lane if dispatch failed.
                let _ = lane.dequeue();
                self.handle_rejection(&packet, &e);
                return Err(e);
            }
        };

        // 4 — Dequeue (processing completed).
        let processed = lane.dequeue()?.ok_or_else(|| {
            HighwayError::Internal(format!(
                "lane was empty after enqueue for packet {}",
                packet.id
            ))
        })?;

        // Release node load counter.
        self.load_balancer.complete(decision.node_id);

        let latency_us = start.elapsed().as_micros() as u64;
        self.metrics
            .record_route(latency_us, &processed.level, processed.sovereignty_score);

        debug!(
            packet_id = %processed.id,
            level = %processed.level,
            latency_us,
            node = %decision.node_label,
            "router: route complete"
        );

        Ok(processed)
    }

    /// Elevate a packet from its current level to `target_level`, traversing
    /// every intermediate interchange in sequence.
    ///
    /// The packet is routed at each intermediate level, then elevated through
    /// the interchange before being routed again at the new level.
    ///
    /// Returns the fully elevated packet.
    pub fn elevate(
        &self,
        packet: Packet,
        target_level: IntelligenceLevel,
    ) -> Result<Packet, HighwayError> {
        let start = Instant::now();

        // Validate basic packet quality (sovereignty, namespace, rate) only.
        // The level-jump legality is checked step-by-step in the route() calls below.
        self.toll_gate.check(&packet)?;

        // Build the ordered path of levels to traverse.
        let path = packet.level.transition_path(&target_level).map_err(|_e| {
            HighwayError::IllegalLevelJump {
                from: packet.level.clone(),
                to: target_level.clone(),
            }
        })?;

        let mut current = packet;

        for _next_level in &path {
            // Route at the current level first.
            current = self.route(current)?;

            // Step up through the interchange.
            let (elevated, transition) = Interchange::step_up(&current)?;

            debug!(
                packet_id = %elevated.id,
                from = %transition.from,
                to = %transition.to,
                duration_us = transition.duration_us,
                "router: interchange transition"
            );

            self.metrics.record_elevation(transition.duration_us);

            // Emit elevation signal if configured.
            if self.config.signal_on_elevation {
                let sig = Signal::packet_elevated(
                    elevated.id,
                    &transition.from,
                    &transition.to,
                    &elevated.namespace,
                );
                // Non-fatal: signal delivery failure does not abort routing.
                if let Err(e) = self.signal_bus.broadcast(sig) {
                    warn!(error = %e, "router: elevation signal delivery failed");
                } else {
                    self.metrics.record_signal();
                }
            }

            current = elevated;
        }

        let total_us = start.elapsed().as_micros() as u64;
        info!(
            packet_id = %current.id,
            target = %target_level,
            total_us,
            "router: elevation complete"
        );

        Ok(current)
    }

    /// Broadcast an arbitrary signal on the highway's signal bus.
    pub fn broadcast_signal(&self, signal: Signal) -> Result<(), HighwayError> {
        self.signal_bus.broadcast(signal)?;
        self.metrics.record_signal();
        Ok(())
    }

    // ── Accessors ────────────────────────────────────────────────────────────

    /// Access the underlying [`TollGate`] (for tests / diagnostics).
    pub fn toll_gate(&self) -> &TollGate {
        &self.toll_gate
    }

    /// Access the underlying [`LanePool`] (for diagnostics).
    pub fn lane_pool(&self) -> &LanePool {
        &self.lane_pool
    }

    /// Access the load balancer stats.
    pub fn load_balancer(&self) -> &LoadBalancer {
        &self.load_balancer
    }

    // ── Private helpers ──────────────────────────────────────────────────────

    fn handle_rejection(&self, packet: &Packet, error: &HighwayError) {
        let is_toll = matches!(
            error,
            HighwayError::SovereigntyViolation { .. }
                | HighwayError::InvalidNamespace { .. }
                | HighwayError::RateLimitExceeded { .. }
        );

        self.metrics.record_rejection(is_toll);

        if self.config.signal_on_rejection {
            let sig = if matches!(error, HighwayError::SovereigntyViolation { .. }) {
                Signal::sovereignty_alert(packet.id, packet.sovereignty_score, &packet.namespace)
            } else {
                Signal::packet_rejected(packet.id, &error.to_string(), &packet.namespace)
            };
            if let Err(e) = self.signal_bus.broadcast(sig) {
                warn!(error = %e, "router: rejection signal delivery failed");
            } else {
                self.metrics.record_signal();
            }
        }
    }
}

impl std::fmt::Debug for HighwayRouter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HighwayRouter")
            .field("config", &self.config)
            .field("lane_pool_depth", &self.lane_pool.total_depth())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::Packet;
    use crate::SignalKind;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn make_router() -> HighwayRouter {
        let bus = Arc::new(SignalBus::new());
        let metrics = Arc::new(HighwayMetrics::new());
        HighwayRouter::new(bus, metrics)
    }

    #[test]
    fn route_valid_l0_packet() {
        let router = make_router();
        let p = Packet::new_l0("autarch.test", "compile sovereign module");
        let result = router.route(p);
        assert!(result.is_ok());
    }

    #[test]
    fn route_rejects_low_sovereignty() {
        let router = make_router();
        let mut p = Packet::new_l0("autarch.test", "hello");
        p.sovereignty_score = 10;
        let err = router.route(p).unwrap_err();
        assert!(matches!(err, HighwayError::SovereigntyViolation { .. }));
    }

    #[test]
    fn route_rejects_banned_namespace() {
        let router = make_router();
        let p = Packet::new_l0("firebase.myapp", "hello");
        let err = router.route(p).unwrap_err();
        assert!(matches!(err, HighwayError::InvalidNamespace { .. }));
    }

    #[test]
    fn elevate_l0_to_l2() {
        let router = make_router();
        let p = Packet::new_l0("autarch.compiler", "compile module");
        let elevated = router.elevate(p, IntelligenceLevel::L2BsmCTokens).unwrap();
        assert_eq!(elevated.level, IntelligenceLevel::L2BsmCTokens);
        assert!(elevated.payload.is_array());
    }

    #[test]
    fn elevate_l0_to_l4_full_pipeline() {
        let router = make_router();
        let p = Packet::new_l0("autarch.pipeline", "build artifact");
        let elevated = router
            .elevate(p, IntelligenceLevel::L4BinaryArtifact)
            .unwrap();
        assert_eq!(elevated.level, IntelligenceLevel::L4BinaryArtifact);
        let source = elevated.payload.get("source").and_then(|s| s.as_str());
        assert!(source.is_some());
        assert!(source.unwrap().contains("fn build"));
    }

    #[test]
    fn elevate_l0_to_l3_traverses_intermediate_levels() {
        let router = make_router();
        let p = Packet::new_l0("autarch.test", "hello");
        // elevate() sequences L0→L1→L2→L3; multi-step traversal is its purpose.
        let elevated = router.elevate(p, IntelligenceLevel::L3SemanticAst).unwrap();
        assert_eq!(elevated.level, IntelligenceLevel::L3SemanticAst);
    }

    #[test]
    fn elevation_signals_are_broadcast() {
        use std::sync::Arc;
        let bus = Arc::new(SignalBus::new());
        let metrics = Arc::new(HighwayMetrics::new());
        let counter = Arc::new(AtomicUsize::new(0));

        let c = Arc::clone(&counter);
        bus.subscribe(
            SignalKind::PacketElevated,
            Box::new(move |_| {
                c.fetch_add(1, Ordering::Relaxed);
            }),
        )
        .unwrap();

        let router = HighwayRouter::new(Arc::clone(&bus), metrics);
        let p = Packet::new_l0("autarch.signals", "test");
        router.elevate(p, IntelligenceLevel::L2BsmCTokens).unwrap();

        // Two elevation steps: L0→L1 and L1→L2.
        assert_eq!(counter.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn metrics_updated_after_routing() {
        let bus = Arc::new(SignalBus::new());
        let metrics = Arc::new(HighwayMetrics::new());
        let router = HighwayRouter::new(Arc::clone(&bus), Arc::clone(&metrics));

        router.route(Packet::new_l0("autarch.m", "a")).unwrap();
        router.route(Packet::new_l0("autarch.m", "b")).unwrap();

        assert_eq!(metrics.packets_routed(), 2);
    }
}
