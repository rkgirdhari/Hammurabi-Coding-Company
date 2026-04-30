#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// AUTARCH Sovereign Protocol Active.
// Step 1 — Workspace + Signed Constitution
// Step 2 — Secure Secrets (OS Store)
//
// constitution crate: Articles I-IX enforcement + OS Secret Loader.
// Why this crate exists: centralises all sovereignty rule enforcement so
// every other crate can `use constitution::enforce_article` without
// duplicating policy logic.

pub mod articles;
pub mod error;
pub mod secret_loader;
mod tests;

pub use articles::Article;
pub use error::SovereignError;
pub use secret_loader::SecretLoader;

/// Enforce a Constitution article at runtime.
/// Returns `SovereignError` instead of panicking (Article VIII.1).
///
/// # Example
/// ```
/// use constitution::{enforce, Article};
/// let uses_local_storage = false; // Article II: Zero-Trace
/// enforce(Article::II, !uses_local_storage).unwrap();
/// ```
pub fn enforce(article: Article, condition: bool) -> Result<(), SovereignError> {
    if condition {
        Ok(())
    } else {
        Err(SovereignError::ArticleViolation {
            article,
            message: format!("Article {} violated", article),
        })
    }
}
