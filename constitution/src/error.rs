// Article VIII — Error Sovereignty:
// All Constitution violations return Result<T, SovereignError>.
// panic! is prohibited for violations.

use crate::articles::Article;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SovereignError {
    #[error("Constitution Article {article} violated: {message}")]
    ArticleViolation { article: Article, message: String },

    #[error("Zero-Trace violation: {0}")]
    ZeroTraceViolation(String),

    #[error("Secret not found in OS store: service='{service}', key='{key}'")]
    SecretNotFound { service: String, key: String },

    #[error("Secret store unavailable: {0}")]
    SecretStoreUnavailable(String),

    #[error("Dependency integrity failure: {0}")]
    DependencyIntegrity(String),

    #[error("Compilation integrity failure (Nine Gates): gate={gate}, {message}")]
    CompilationIntegrity { gate: u8, message: String },

    #[error("Signature verification failed: {0}")]
    SignatureInvalid(String),

    #[error("Software key operation failed: {0}")]
    KeyOperationFailed(String),

    #[error("Monitor unavailable: {0}")]
    MonitorUnavailable(String),
}
