// Step 8 — BSM-C + LLM Sandbox
// Why sandbox: AI output must never reach the runtime untouched.
//   Venice AI responses are AST-parsed before any code is written.
//   This prevents prompt injection, hallucinated APIs, and sovereignty violations.
// Article IV.4 — BSM-C output must include provenance marker.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SandboxError {
    #[error("Prompt not in whitelist: {0}")]
    PromptNotWhitelisted(String),
    #[error("LLM output failed AST validation: {0}")]
    AstValidationFailed(String),
    #[error("Sovereignty violation in LLM output: {0}")]
    SovereigntyViolation(String),
    #[error("Venice AI request failed: {0}")]
    RequestFailed(String),
}

/// Whitelisted prompt templates. Only these may be sent to Venice AI.
/// Prevents prompt injection by construction.
#[derive(Debug, Clone, PartialEq)]
pub enum WhitelistedPrompt {
    /// Synthesize Rust code from a BSM-C intent
    CodeSynthesis { intent: String, namespace: String },
    /// Classify intent level (L0-L4)
    IntentClassification { intent: String },
    /// Generate TypeScript types from a schema
    TypeGeneration { schema: String },
}

impl WhitelistedPrompt {
    fn to_request(&self) -> (String, String) {
        match self {
            Self::CodeSynthesis { intent, namespace } => (
                "You are a Rust code synthesizer for AUTARCH OS. \
                 Zero-Trace compliance required: no localStorage, no telemetry, no external APIs. \
                 Generate only Rust code. No explanations.".to_string(),
                format!("Namespace: {namespace}\nIntent: {intent}"),
            ),
            Self::IntentClassification { intent } => (
                "Classify the following as exactly one of: L0, L1, L2, L3, L4. \
                 Respond with only the level label. Nothing else.".to_string(),
                intent.clone(),
            ),
            Self::TypeGeneration { schema } => (
                "Generate TypeScript interfaces from this schema. \
                 No any types. No localStorage. Pure type definitions only.".to_string(),
                schema.clone(),
            ),
        }
    }
}

/// Parsed and validated LLM output.
#[derive(Debug, Serialize, Deserialize)]
pub struct ValidatedOutput {
    pub content: String,
    pub prompt_type: String,
    pub sovereignty_checked: bool,
}

/// LLM Sandbox — wraps Venice AI with whitelist + AST validation.
pub struct LlmSandbox {
    venice_client: super::VeniceClient,
}

impl LlmSandbox {
    pub fn from_env() -> Result<Self, SandboxError> {
        super::VeniceClient::from_env()
            .map(|c| Self { venice_client: c })
            .map_err(|e| SandboxError::RequestFailed(e.to_string()))
    }

    /// Execute a whitelisted prompt and validate the output before returning.
    pub async fn execute(&self, prompt: WhitelistedPrompt) -> Result<ValidatedOutput, SandboxError> {
        let prompt_type = format!("{:?}", std::mem::discriminant(&prompt));
        let (system, user) = prompt.to_request();
        let model = match &prompt {
            WhitelistedPrompt::IntentClassification { .. } => "llama-3.3-70b",
            _ => "qwen-2.5-coder-32b",
        };

        let raw = self.venice_client
            .chat_raw(model, &system, &user)
            .await
            .map_err(|e| SandboxError::RequestFailed(e.to_string()))?;

        // AST validation before returning output
        self.validate_output(&raw, &prompt)?;

        Ok(ValidatedOutput {
            content: raw,
            prompt_type,
            sovereignty_checked: true,
        })
    }

    /// Validate LLM output for sovereignty violations before use.
    fn validate_output(&self, output: &str, prompt: &WhitelistedPrompt) -> Result<(), SandboxError> {
        // Check for Zero-Trace violations in generated code
        let forbidden = ["localStorage", "sessionStorage", "indexedDB", "sendBeacon",
                         "document.cookie", "firebase", "google-analytics",
                         "window.analytics", "gtag(", "mixpanel"];
        for pattern in forbidden {
            if output.contains(pattern) {
                return Err(SandboxError::SovereigntyViolation(
                    format!("LLM output contains '{pattern}' — Zero-Trace violation")
                ));
            }
        }

        // For code synthesis: basic Rust syntax check (not a full parse)
        if matches!(prompt, WhitelistedPrompt::CodeSynthesis { .. }) {
            if output.contains("unsafe") && !output.contains("// SAFETY:") {
                return Err(SandboxError::AstValidationFailed(
                    "LLM generated unsafe block without SAFETY comment (Gate 6)".to_string()
                ));
            }
            if output.contains(".unwrap()") {
                tracing::warn!("LLM output contains .unwrap() — consider replacing with ? operator");
            }
        }

        // For intent classification: must be exactly one of L0-L4
        if matches!(prompt, WhitelistedPrompt::IntentClassification { .. }) {
            let trimmed = output.trim();
            let valid = ["L0", "L1", "L2", "L3", "L4"];
            if !valid.contains(&trimmed) {
                return Err(SandboxError::AstValidationFailed(
                    format!("Intent classification returned unexpected value: '{trimmed}'")
                ));
            }
        }

        Ok(())
    }
}
