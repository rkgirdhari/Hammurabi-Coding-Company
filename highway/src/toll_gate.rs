// AUTARCH Sovereign — Toll Gate
// Resource allocation checkpoints: sovereignty, namespace, and rate limiting.
// Zero-Trace Protocol: all state is RAM-only and non-persistent.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use crate::error::HighwayError;
use crate::levels::{IntelligenceLevel, Packet, MIN_SOVEREIGNTY_SCORE};

// ─── Constants ───────────────────────────────────────────────────────────────

/// Maximum packets per second per namespace before a rate-limit error is raised.
const DEFAULT_RATE_LIMIT: u64 = 100;

/// Namespace strings that are banned under the Sovereignty Protocol.
const BANNED_NAMESPACE_FRAGMENTS: &[&str] = &[
    "localStorage",
    "firebase",
    "google",
    "amazonaws",
    "azure",
    "cloudflare",
    "vercel",
    "netlify",
    // Explicitly banned under the local-first rule.
    "supabase",
    "heroku",
];

#[derive(Debug, Serialize)]
struct VeniceMessagePayload {
    role: &'static str,
    content: String,
}

#[derive(Debug, Serialize)]
struct VeniceChatCompletionPayload {
    model: &'static str,
    messages: Vec<VeniceMessagePayload>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct VeniceChatCompletionResponse {
    choices: Vec<VeniceChoice>,
}

#[derive(Debug, Deserialize)]
struct VeniceChoice {
    message: VeniceResponseMessage,
}

#[derive(Debug, Deserialize)]
struct VeniceResponseMessage {
    content: String,
}

/// Venice relay client for Highway-controlled inference requests.
#[derive(Debug, Clone)]
pub struct VeniceHighwayClient {
    base_url: String,
    api_key: String,
}

impl VeniceHighwayClient {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            api_key: api_key.into(),
        }
    }

    fn completions_endpoint(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }

    // BSM-C ENFORCEMENT: NO telemetry, user identifiers, session markers, or
    // metadata beyond the raw prompt may be included in the outbound payload.
    pub async fn request_inference(&self, prompt: &str) -> Result<String, String> {
        let trimmed_prompt = prompt.trim();
        if trimmed_prompt.is_empty() {
            return Err("venice inference prompt must not be empty".to_string());
        }
        if self.api_key.trim().is_empty() {
            return Err("venice API key must not be empty".to_string());
        }

        let payload = VeniceChatCompletionPayload {
            model: "venice-pro",
            messages: vec![
                VeniceMessagePayload {
                    role: "system",
                    content:
                        "You are the AUTARCH Venice Highway relay. Return only the requested completion text."
                            .to_string(),
                },
                VeniceMessagePayload {
                    role: "user",
                    content: trimmed_prompt.to_string(),
                },
            ],
            temperature: 0.0,
            max_tokens: 4096,
        };

        let endpoint = self.completions_endpoint();
        let client = reqwest::Client::new();
        let response = client
            .post(endpoint)
            .bearer_auth(&self.api_key)
            .json(&payload)
            .send()
            .await
            .map_err(|err| format!("venice inference request failed: {err}"))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = match response.text().await {
                Ok(body) => body,
                Err(err) => format!("unable to read Venice error body: {err}"),
            };
            return Err(format!(
                "venice inference request returned {status}: {body}"
            ));
        }

        let body: VeniceChatCompletionResponse = response
            .json()
            .await
            .map_err(|err| format!("venice inference response parse failed: {err}"))?;

        body.choices
            .into_iter()
            .next()
            .map(|choice| choice.message.content.trim().to_string())
            .filter(|content| !content.is_empty())
            .ok_or_else(|| "venice inference response contained no completion text".to_string())
    }
}

// ─── RateWindow ──────────────────────────────────────────────────────────────

/// A sliding one-second window counter for a single namespace.
#[derive(Debug)]
struct RateWindow {
    count: u64,
    window_start: Instant,
}

impl RateWindow {
    fn new() -> Self {
        Self {
            count: 0,
            window_start: Instant::now(),
        }
    }

    /// Increment the counter, resetting the window if a second has elapsed.
    /// Returns the current count *after* increment.
    fn tick(&mut self) -> u64 {
        let elapsed = self.window_start.elapsed();
        if elapsed >= Duration::from_secs(1) {
            self.count = 0;
            self.window_start = Instant::now();
        }
        self.count += 1;
        self.count
    }
}

// ─── TollGate ────────────────────────────────────────────────────────────────

/// Enforces the three sovereignty rules at every highway entry point:
///
/// 1. **Sovereignty score**: packets below [`MIN_SOVEREIGNTY_SCORE`] are rejected.
/// 2. **Namespace validity**: empty namespaces and banned provider fragments are rejected.
/// 3. **Rate limiting**: more than [`DEFAULT_RATE_LIMIT`] packets/second per namespace
///    triggers a [`HighwayError::RateLimitExceeded`].
///
/// Additionally enforces the level-jump rule: an L0 packet cannot request elevation
/// directly to L3 or L4 — it must traverse interchanges sequentially.
#[derive(Debug)]
pub struct TollGate {
    rate_limit: u64,
    /// Per-namespace sliding-window rate counters (RAM-only).
    rate_windows: Arc<Mutex<HashMap<String, RateWindow>>>,
}

impl TollGate {
    /// Create a TollGate with the default rate limit.
    pub fn new() -> Self {
        Self {
            rate_limit: DEFAULT_RATE_LIMIT,
            rate_windows: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Create a TollGate with a custom rate limit (packets/second).
    pub fn with_rate_limit(rate_limit: u64) -> Self {
        Self {
            rate_limit,
            rate_windows: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Run all checks on `packet`.  Returns `Ok(())` if the packet may proceed,
    /// or a specific [`HighwayError`] variant describing the violation.
    pub fn check(&self, packet: &Packet) -> Result<(), HighwayError> {
        self.check_sovereignty(packet)?;
        self.check_namespace(packet)?;
        self.check_rate_limit(packet)?;
        self.check_payload(packet)?;
        Ok(())
    }

    /// Run all checks **plus** validate a requested target level is reachable.
    pub fn check_with_target(
        &self,
        packet: &Packet,
        target: &IntelligenceLevel,
    ) -> Result<(), HighwayError> {
        self.check(packet)?;
        self.check_level_jump(packet, target)?;
        Ok(())
    }

    // ── Individual checks ────────────────────────────────────────────────────

    fn check_sovereignty(&self, packet: &Packet) -> Result<(), HighwayError> {
        if packet.sovereignty_score < MIN_SOVEREIGNTY_SCORE {
            warn!(
                packet_id = %packet.id,
                score = packet.sovereignty_score,
                threshold = MIN_SOVEREIGNTY_SCORE,
                "toll gate: sovereignty violation"
            );
            return Err(HighwayError::SovereigntyViolation {
                packet_id: packet.id,
                score: packet.sovereignty_score,
                threshold: MIN_SOVEREIGNTY_SCORE,
            });
        }
        debug!(
            packet_id = %packet.id,
            score = packet.sovereignty_score,
            "toll gate: sovereignty OK"
        );
        Ok(())
    }

    fn check_namespace(&self, packet: &Packet) -> Result<(), HighwayError> {
        let ns = &packet.namespace;

        if ns.is_empty() {
            return Err(HighwayError::InvalidNamespace {
                namespace: ns.clone(),
                reason: "namespace must not be empty".to_string(),
            });
        }

        if ns.len() > 256 {
            return Err(HighwayError::InvalidNamespace {
                namespace: ns.clone(),
                reason: "namespace exceeds maximum length of 256 characters".to_string(),
            });
        }

        for banned in BANNED_NAMESPACE_FRAGMENTS {
            if ns.contains(banned) {
                warn!(
                    packet_id = %packet.id,
                    namespace = %ns,
                    banned_fragment = *banned,
                    "toll gate: banned namespace fragment"
                );
                return Err(HighwayError::InvalidNamespace {
                    namespace: ns.clone(),
                    reason: format!(
                        "namespace contains banned external-provider fragment: '{banned}'"
                    ),
                });
            }
        }

        // Must start with an ASCII letter or digit (no leading dots/slashes).
        if !ns.starts_with(|c: char| c.is_ascii_alphanumeric()) {
            return Err(HighwayError::InvalidNamespace {
                namespace: ns.clone(),
                reason: "namespace must start with an alphanumeric character".to_string(),
            });
        }

        debug!(packet_id = %packet.id, namespace = %ns, "toll gate: namespace OK");
        Ok(())
    }

    fn check_rate_limit(&self, packet: &Packet) -> Result<(), HighwayError> {
        let mut windows = self
            .rate_windows
            .lock()
            .map_err(|e| HighwayError::Internal(format!("rate_windows mutex poisoned: {e}")))?;

        let window = windows
            .entry(packet.namespace.clone())
            .or_insert_with(RateWindow::new);

        let current = window.tick();

        if current > self.rate_limit {
            warn!(
                packet_id = %packet.id,
                namespace = %packet.namespace,
                current,
                limit = self.rate_limit,
                "toll gate: rate limit exceeded"
            );
            return Err(HighwayError::RateLimitExceeded {
                namespace: packet.namespace.clone(),
                current,
                limit: self.rate_limit,
            });
        }

        debug!(
            packet_id = %packet.id,
            namespace = %packet.namespace,
            current,
            "toll gate: rate OK"
        );
        Ok(())
    }

    fn check_payload(&self, packet: &Packet) -> Result<(), HighwayError> {
        if !packet.has_payload() {
            return Err(HighwayError::EmptyPayload {
                packet_id: packet.id,
            });
        }
        Ok(())
    }

    /// Enforce that an L0 packet cannot jump directly to L3 or L4.
    fn check_level_jump(
        &self,
        packet: &Packet,
        target: &IntelligenceLevel,
    ) -> Result<(), HighwayError> {
        let from = &packet.level;

        // Backwards or same-level requests are always illegal.
        if from >= target {
            return Err(HighwayError::CannotLowerLevel {
                current: from.clone(),
                target: target.clone(),
            });
        }

        // L0 cannot skip past L1 (i.e., cannot target L2, L3, L4 directly
        // as a *single* route call without going through `elevate`).
        if from == &IntelligenceLevel::L0RawIntent && *target >= IntelligenceLevel::L2BsmCTokens {
            warn!(
                packet_id = %packet.id,
                from = %from,
                to = %target,
                "toll gate: illegal level jump"
            );
            return Err(HighwayError::IllegalLevelJump {
                from: from.clone(),
                to: target.clone(),
            });
        }

        Ok(())
    }

    /// Return the current rate-window count for a namespace (for metrics).
    pub fn current_rate(&self, namespace: &str) -> u64 {
        self.rate_windows
            .lock()
            .map(|windows| {
                windows
                    .get(namespace)
                    .map(|w| {
                        if w.window_start.elapsed() < Duration::from_secs(1) {
                            w.count
                        } else {
                            0
                        }
                    })
                    .unwrap_or(0)
            })
            .unwrap_or(0)
    }

    /// Reset all rate-window counters.  Useful in tests.
    pub fn reset_rates(&self) {
        if let Ok(mut windows) = self.rate_windows.lock() {
            windows.clear();
        }
    }
}

impl Default for TollGate {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::Packet;

    fn sovereign_packet(ns: &str) -> Packet {
        let mut p = Packet::new_l0(ns, "test payload");
        p.sovereignty_score = 95;
        p
    }

    #[test]
    fn valid_packet_passes() {
        let gate = TollGate::new();
        let p = sovereign_packet("autarch.core");
        assert!(gate.check(&p).is_ok());
    }

    #[test]
    fn low_sovereignty_rejected() {
        let gate = TollGate::new();
        let mut p = sovereign_packet("autarch.core");
        p.sovereignty_score = 50;
        let err = gate.check(&p).unwrap_err();
        assert!(matches!(err, HighwayError::SovereigntyViolation { .. }));
    }

    #[test]
    fn empty_namespace_rejected() {
        let gate = TollGate::new();
        let p = sovereign_packet("");
        let err = gate.check(&p).unwrap_err();
        assert!(matches!(err, HighwayError::InvalidNamespace { .. }));
    }

    #[test]
    fn banned_namespace_firebase_rejected() {
        let gate = TollGate::new();
        let p = sovereign_packet("firebase.myapp");
        let err = gate.check(&p).unwrap_err();
        assert!(matches!(err, HighwayError::InvalidNamespace { .. }));
    }

    #[test]
    fn rate_limit_enforced() {
        let gate = TollGate::with_rate_limit(5);
        for _ in 0..5 {
            let p = sovereign_packet("autarch.ratelimited");
            gate.check(&p).unwrap();
        }
        let p = sovereign_packet("autarch.ratelimited");
        let err = gate.check(&p).unwrap_err();
        assert!(matches!(err, HighwayError::RateLimitExceeded { .. }));
    }

    #[test]
    fn l0_cannot_jump_to_l3() {
        let gate = TollGate::new();
        let p = sovereign_packet("autarch.jump");
        let err = gate
            .check_with_target(&p, &IntelligenceLevel::L3SemanticAst)
            .unwrap_err();
        assert!(matches!(err, HighwayError::IllegalLevelJump { .. }));
    }

    #[test]
    fn l0_can_target_l1() {
        let gate = TollGate::new();
        let p = sovereign_packet("autarch.step");
        assert!(gate
            .check_with_target(&p, &IntelligenceLevel::L1StructuredIntent)
            .is_ok());
    }

    #[test]
    fn venice_highway_endpoint_is_normalized() {
        let client = VeniceHighwayClient::new("https://api.venice.ai/api/v1/", "key");
        assert_eq!(
            client.completions_endpoint(),
            "https://api.venice.ai/api/v1/chat/completions"
        );
    }
}
