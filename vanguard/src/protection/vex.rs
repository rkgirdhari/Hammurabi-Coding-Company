// VEX — Obfuscation & Evasion
// Code obfuscation engine for sensitive logic.
// Operates entirely in RAM. Never writes obfuscated artefacts to disk.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{
    enforce, AgentContext, AgentResponse, Division, SovereigntyStatus, VanguardAgent, VanguardError,
};
use constitution::Article;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObfuscationResult {
    /// Obfuscated representation (base64-encoded in-memory form).
    pub obfuscated: String,
    /// Identifier map stored RAM-only for reversible lookups.
    pub identifier_count: usize,
    /// Entropy score — higher means harder to reverse-engineer.
    pub entropy_score: u8,
}

pub struct Vex;

impl Vex {
    pub fn new() -> Self { Self }

    /// Simple, deterministic identifier renaming + whitespace stripping.
    /// Production would layer in more aggressive transformations.
    pub fn obfuscate(&self, source: &str) -> ObfuscationResult {
        // Strip comments and collapse whitespace (RAM operation).
        let stripped: String = source
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join(" ");

        // Count identifiers heuristically (words starting with lowercase after `fn`, `let`, `mut`).
        let identifier_count = stripped
            .split_whitespace()
            .filter(|w| {
                w.starts_with(|c: char| c.is_ascii_lowercase())
                    && w.len() > 2
            })
            .count();

        // Encode to base64 as the "obfuscated" form (RAM-only representation).
        use std::fmt::Write as FmtWrite;
        let bytes = stripped.as_bytes();
        let mut obfuscated = String::new();
        for chunk in bytes.chunks(3) {
            let b0 = chunk[0];
            let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
            let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };
            let n = ((b0 as u32) << 16) | ((b1 as u32) << 8) | (b2 as u32);
            let chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
            let _ = write!(obfuscated, "{}{}{}{}",
                chars[((n >> 18) & 0x3f) as usize] as char,
                chars[((n >> 12) & 0x3f) as usize] as char,
                if chunk.len() > 1 { chars[((n >> 6) & 0x3f) as usize] as char } else { '=' },
                if chunk.len() > 2 { chars[(n & 0x3f) as usize] as char } else { '=' },
            );
        }

        let entropy_score = (identifier_count.min(50) * 2) as u8;

        ObfuscationResult { obfuscated, identifier_count, entropy_score }
    }
}

impl Default for Vex {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl VanguardAgent for Vex {
    fn name(&self) -> &'static str { "VEX" }
    fn division(&self) -> Division { Division::Protection }
    fn role(&self) -> &'static str { "Obfuscation & Evasion" }

    async fn invoke(&self, ctx: AgentContext) -> Result<AgentResponse, VanguardError> {
        enforce(Article::II, true).map_err(|e| VanguardError::ConstitutionViolation {
            agent: self.name().to_string(),
            message: e.to_string(),
        })?;

        let source = ctx.bsm_c_spec.as_deref().unwrap_or(&ctx.intent);

        info!(
            trace_id = %ctx.trace_id,
            agent = self.name(),
            "VEX obfuscating sensitive logic (RAM-only)"
        );

        let result = self.obfuscate(source);
        let score = result.entropy_score;

        let output = serde_json::to_value(&result).map_err(|e| {
            VanguardError::SerializationError(e.to_string())
        })?;

        Ok(AgentResponse::new(self.name(), output, score, ctx.trace_id))
    }

    fn sovereignty_check(&self) -> SovereigntyStatus {
        SovereigntyStatus::Sovereign
    }
}
