/// Shared validation helpers for Accordion.BE handlers.
use crate::models::schemas::BsmCIntent;

pub fn validate_namespace(namespace: &str) -> Result<(), String> {
    if namespace.is_empty() {
        return Err("namespace cannot be empty".to_string());
    }
    if namespace.len() > 64 {
        return Err("namespace exceeds 64 character limit".to_string());
    }
    if !namespace.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
        return Err("namespace must be alphanumeric with - or _".to_string());
    }
    Ok(())
}

pub fn validate_intent(intent: &BsmCIntent) -> Result<(), String> {
    if intent.raw.is_empty() {
        return Err("intent cannot be empty".to_string());
    }
    if intent.raw.len() > 10_000 {
        return Err("intent exceeds maximum length (10,000 chars)".to_string());
    }
    validate_namespace(&intent.namespace)?;
    Ok(())
}
