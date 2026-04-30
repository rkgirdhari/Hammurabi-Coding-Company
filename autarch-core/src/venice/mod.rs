//! Venice AI Integration.
//!
//! Provides code synthesis (qwen-2.5-coder-32b) and intent classification
//! (llama-3.3-70b). All requests use server-side API keys from environment
//! variables and OS-backed secret loading.
//!
//! BSM-C Section 6.1: Venice AI is BRIDGE Tier — the only permitted external
//! network pathway. Every outbound request passes through `BridgeTierGate`
//! which runs the TERMINUS extraction scan and enforces explicit opt-in.

pub mod sandbox;
pub mod bridge_gate;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use constitution::secret_loader::SecretLoader;
use bridge_gate::{BridgeTierGate, BridgeGateError};
use crate::bsm_c::ast::CompilationLevel;

#[derive(Error, Debug)]
pub enum VeniceError {
    #[error("API key not configured (VENICE_API_KEY)")]
    MissingApiKey,
    #[error("Request failed: {0}")]
    RequestFailed(String),
    #[error("Response parse error: {0}")]
    ParseError(String),
    #[error("Bridge Tier gate blocked request: {0}")]
    BridgeGateBlocked(String),
}

impl From<BridgeGateError> for VeniceError {
    fn from(e: BridgeGateError) -> Self {
        VeniceError::BridgeGateBlocked(e.to_string())
    }
}

#[derive(Debug, Serialize)]
struct VeniceRequest {
    model: String,
    messages: Vec<VeniceMessage>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct VeniceMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct VeniceResponse {
    choices: Vec<VeniceChoice>,
}

#[derive(Debug, Deserialize)]
struct VeniceChoice {
    message: VeniceMessage,
}

pub struct VeniceClient {
    api_key: String,
    client: reqwest::Client,
    bridge_gate: BridgeTierGate,
}

impl VeniceClient {
    pub fn from_env() -> Result<Self, VeniceError> {
        // Prefer OS keyring (SecretLoader) per Article I; fall back to env var for dev.
        let loader = SecretLoader::new();
        let api_key = match loader.get("VENICE_API_KEY") {
            Ok(secret) => secret.as_str().map(|s| s.to_string()),
            Err(_) => None,
        }.or_else(|| std::env::var("VENICE_API_KEY").ok())
        .ok_or(VeniceError::MissingApiKey)?;
        Ok(Self {
            api_key,
            client: reqwest::Client::new(),
            bridge_gate: BridgeTierGate::from_env(),
        })
    }

    /// Create a client with Bridge Tier explicitly opted in for this session.
    /// Per BSM-C Section 6.1: "ARBITER #1 must approve any transition to BRIDGE tier."
    /// This constructor records that the sovereign architect has granted approval.
    pub fn with_bridge_opt_in(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            client: reqwest::Client::new(),
            bridge_gate: BridgeTierGate::new(true),
        }
    }

    /// Synthesize code from a BSM-C intent using qwen-2.5-coder-32b.
    pub async fn synthesize_code(&self, intent: &str, context: &str) -> Result<String, VeniceError> {
        self.chat(
            "qwen-2.5-coder-32b",
            &format!("You are a Rust code synthesizer for AUTARCH OS. Zero-Trace compliance required. Context: {context}"),
            intent,
        ).await
    }

    /// Classify intent level (L0–L4) using llama-3.3-70b.
    ///
    /// Sends the intent to Venice and parses the response into a [`CompilationLevel`].
    /// The model is prompted to respond with the level only; `parse_level()` handles
    /// any surrounding prose gracefully, defaulting to `L0Intent` on ambiguity.
    pub async fn classify_intent(&self, intent: &str) -> Result<CompilationLevel, VeniceError> {
        let response = self.chat(
            "llama-3.3-70b",
            "Classify the following as L0 (raw intent), L1 (structure), L2 (logic), \
             L3 (implementation), or L4 (binary). Respond with only the level label.",
            intent,
        ).await?;
        Ok(parse_level(&response))
    }

    /// Public alias used by the LLM sandbox wrapper.
    pub async fn chat_raw(&self, model: &str, system: &str, user: &str) -> Result<String, VeniceError> {
        self.chat(model, system, user).await
    }

    /// Core chat method — passes through BridgeTierGate (TERMINUS scan + opt-in check)
    /// before firing the outbound HTTP request.
    async fn chat(&self, model: &str, system: &str, user: &str) -> Result<String, VeniceError> {
        // ── TERMINUS Bridge Tier Gate (BSM-C Section 6.1) ────────────────────
        self.bridge_gate.evaluate(model, system, user)?;

        let req = VeniceRequest {
            model: model.to_string(),
            messages: vec![
                VeniceMessage { role: "system".to_string(), content: system.to_string() },
                VeniceMessage { role: "user".to_string(), content: user.to_string() },
            ],
            temperature: 0.2,
            max_tokens: 4096,
        };

        let resp = self.client
            .post("https://api.venice.ai/api/v1/chat/completions")
            .bearer_auth(&self.api_key)
            .json(&req)
            .send()
            .await
            .map_err(|e| VeniceError::RequestFailed(e.to_string()))?;

        let body: VeniceResponse = resp.json().await
            .map_err(|e| VeniceError::ParseError(e.to_string()))?;

        Ok(body.choices.into_iter().next()
            .map(|c| c.message.content)
            .unwrap_or_default())
    }
}

// ── Intent Classification ─────────────────────────────────────────────────────

/// Parse a Venice classification response into a [`CompilationLevel`].
///
/// Scans for the level label (case-insensitive). The most specific match wins:
/// explicit "L4" beats "binary"; "L3" beats "implementation"; etc.
/// Defaults to `L0Intent` when no recognisable level is found — the safest
/// assumption for ambiguous or empty responses.
///
/// This function is pure and has no I/O — suitable for unit testing without
/// a live Venice connection.
pub fn parse_level(response: &str) -> CompilationLevel {
    let s = response.to_ascii_lowercase();

    // Prefer explicit label match first (most precise).
    if s.contains("l4") || s.contains("binary") {
        return CompilationLevel::L4Binary;
    }
    if s.contains("l3") || s.contains("implementation") {
        return CompilationLevel::L3Implementation;
    }
    if s.contains("l2") || s.contains("logic") {
        return CompilationLevel::L2Logic;
    }
    if s.contains("l1") || s.contains("structure") {
        return CompilationLevel::L1Structure;
    }

    // Default — raw intent, safest assumption.
    CompilationLevel::L0Intent
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bsm_c::ast::CompilationLevel;

    #[test]
    fn parse_level_explicit_labels() {
        assert_eq!(parse_level("L0"), CompilationLevel::L0Intent);
        assert_eq!(parse_level("L1"), CompilationLevel::L1Structure);
        assert_eq!(parse_level("L2"), CompilationLevel::L2Logic);
        assert_eq!(parse_level("L3"), CompilationLevel::L3Implementation);
        assert_eq!(parse_level("L4"), CompilationLevel::L4Binary);
    }

    #[test]
    fn parse_level_prose_responses() {
        assert_eq!(parse_level("This is raw intent."), CompilationLevel::L0Intent);
        assert_eq!(parse_level("The answer is L2 (logic)."), CompilationLevel::L2Logic);
        assert_eq!(parse_level("L3 — Implementation"), CompilationLevel::L3Implementation);
        assert_eq!(parse_level("binary output"), CompilationLevel::L4Binary);
        assert_eq!(parse_level("structured schema"), CompilationLevel::L1Structure);
    }

    #[test]
    fn parse_level_case_insensitive() {
        assert_eq!(parse_level("BINARY"), CompilationLevel::L4Binary);
        assert_eq!(parse_level("Logic Layer"), CompilationLevel::L2Logic);
    }

    #[test]
    fn parse_level_empty_defaults_to_l0() {
        assert_eq!(parse_level(""), CompilationLevel::L0Intent);
        assert_eq!(parse_level("   "), CompilationLevel::L0Intent);
        assert_eq!(parse_level("unknown response"), CompilationLevel::L0Intent);
    }
}
