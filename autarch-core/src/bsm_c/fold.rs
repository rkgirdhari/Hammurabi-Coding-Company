// BSM-C Fold Stack — SovereigntyPoint 6.13.16 (FoldStateTransition)
//
// The Fold Stack governs how AUTARCH OS compress, archive, and resurface
// intent states. Every logical module has exactly three states:
//
//   Unfolded  — actively loaded in RAM, fully operable
//   Latent    — schema preserved, execution paused (accordion compression)
//   Collapsed — wiped from RAM; only a SHA-3-256 hash anchor remains
//
// Transitions are one-way downward without an explicit `unfold()` call.
// Zero-Trace: Collapsed state holds NO plaintext — only a provenance hash.
// Article VIII: all transitions return Result, never panic.
// SovereigntyPoint 6.13.16 (FoldStateTransition): every fold emits a
// BSM-CODE marker so the audit chain remains unbroken.

use serde::{Deserialize, Serialize};
use std::fmt;

/// The three observable states of a foldable AUTARCH module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FoldState {
    /// Fully loaded in RAM — all intent fields accessible.
    Unfolded,
    /// Compressed — schema outline preserved, execution paused.
    Latent,
    /// RAM-wiped — only a SHA-3-256 anchor hash remains.
    Collapsed,
}

impl fmt::Display for FoldState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FoldState::Unfolded => write!(f, "UNFOLDED"),
            FoldState::Latent => write!(f, "LATENT"),
            FoldState::Collapsed => write!(f, "COLLAPSED"),
        }
    }
}

/// A fold transition event — emitted on every state change.
/// Carries the BSM-CODE marker and the SHA-3-256 provenance anchor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoldEvent {
    /// The module or namespace being folded.
    pub namespace: String,
    /// State before the transition.
    pub from: FoldState,
    /// State after the transition.
    pub to: FoldState,
    /// SHA-3-256 hash of the content at the moment of transition.
    /// For `Collapsed` → unfold attempts, this is the only remaining proof
    /// of what was held in RAM.
    pub content_hash: String,
    /// BSM-CODE marker: "BSM-CODE:fold:<namespace>:<hash_prefix>"
    pub bsm_code_marker: String,
}

/// Error type for illegal fold transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoldError {
    /// Cannot unfold a Collapsed module — wipe is irreversible.
    CollapseIsIrreversible,
    /// Cannot fold to a higher state (e.g. Collapsed → Unfolded).
    IllegalUpwardTransition { from: FoldState, to: FoldState },
    /// Content was empty — nothing to fold.
    EmptyContent,
}

impl fmt::Display for FoldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FoldError::CollapseIsIrreversible => {
                write!(f, "TERMINUS: Collapsed state is irreversible — content was wiped")
            }
            FoldError::IllegalUpwardTransition { from, to } => {
                write!(f, "Illegal fold transition: {from} → {to} (downward only)")
            }
            FoldError::EmptyContent => write!(f, "Cannot fold empty content"),
        }
    }
}

/// The `Foldable` trait — every AUTARCH module that participates in the
/// Fold Stack must implement this interface.
///
/// SovereigntyPoint 6.13.16 (FoldStateTransition): implementors must emit
/// a `FoldEvent` on every transition.
pub trait Foldable {
    /// Return the current fold state of this module.
    fn fold_state(&self) -> &FoldState;

    /// Compress from `Unfolded` → `Latent`.
    /// Content is still partially accessible but execution is paused.
    fn fold(&mut self) -> Result<FoldEvent, FoldError>;

    /// Full wipe from any state → `Collapsed`.
    /// After collapse, only the SHA-3-256 anchor hash survives.
    fn collapse(&mut self) -> Result<FoldEvent, FoldError>;

    /// Attempt to restore from `Latent` → `Unfolded`.
    /// Returns `Err(CollapseIsIrreversible)` if already Collapsed.
    fn unfold(&mut self) -> Result<FoldEvent, FoldError>;
}

/// A concrete fold-stack entry that wraps arbitrary serialisable content.
///
/// Zero-Trace: when `collapse()` is called the `content` field is replaced
/// with `None` — the only remaining record is the SHA-3-256 anchor.
pub struct FoldEntry {
    pub namespace: String,
    pub state: FoldState,
    /// The content bytes — `None` once collapsed.
    content: Option<Vec<u8>>,
    /// SHA-3-256 hash of the original content (set on first fold or collapse).
    anchor_hash: Option<String>,
}

impl FoldEntry {
    /// Create a new unfolded entry with the given content.
    pub fn new(namespace: impl Into<String>, content: Vec<u8>) -> Self {
        Self {
            namespace: namespace.into(),
            state: FoldState::Unfolded,
            content: Some(content),
            anchor_hash: None,
        }
    }

    /// Access content if still loaded.
    pub fn content(&self) -> Option<&[u8]> {
        self.content.as_deref()
    }

    /// Retrieve the SHA-3-256 anchor hash if one has been computed (NIST FIPS 202).
    pub fn anchor_hash(&self) -> Option<&str> {
        self.anchor_hash.as_deref()
    }

    fn compute_hash(content: &[u8]) -> String {
        use sha3::{Sha3_256, Digest};
        hex::encode(Sha3_256::digest(content))
    }

    fn make_event(&self, from: FoldState, to: FoldState) -> FoldEvent {
        let hash = self.anchor_hash.clone().unwrap_or_default();
        let bsm_code_marker = format!(
            "BSM-CODE:fold:{}:{}",
            self.namespace,
            &hash[..16.min(hash.len())]
        );
        FoldEvent {
            namespace: self.namespace.clone(),
            from,
            to,
            content_hash: hash,
            bsm_code_marker,
        }
    }
}

impl Foldable for FoldEntry {
    fn fold_state(&self) -> &FoldState {
        &self.state
    }

    fn fold(&mut self) -> Result<FoldEvent, FoldError> {
        match &self.state {
            FoldState::Unfolded => {
                let content = self
                    .content
                    .as_deref()
                    .ok_or(FoldError::EmptyContent)?;
                let hash = Self::compute_hash(content);
                self.anchor_hash = Some(hash);
                let event = self.make_event(FoldState::Unfolded, FoldState::Latent);
                self.state = FoldState::Latent;
                Ok(event)
            }
            FoldState::Latent => Err(FoldError::IllegalUpwardTransition {
                from: FoldState::Latent,
                to: FoldState::Latent,
            }),
            FoldState::Collapsed => Err(FoldError::CollapseIsIrreversible),
        }
    }

    fn collapse(&mut self) -> Result<FoldEvent, FoldError> {
        if self.state == FoldState::Collapsed {
            return Err(FoldError::CollapseIsIrreversible);
        }
        if let Some(content) = &self.content {
            let hash = Self::compute_hash(content);
            self.anchor_hash = Some(hash);
        }
        let from = self.state.clone();
        let event = self.make_event(from, FoldState::Collapsed);
        // Zero-Trace wipe — content is gone.
        self.content = None;
        self.state = FoldState::Collapsed;
        Ok(event)
    }

    fn unfold(&mut self) -> Result<FoldEvent, FoldError> {
        match &self.state {
            FoldState::Collapsed => Err(FoldError::CollapseIsIrreversible),
            FoldState::Unfolded => Err(FoldError::IllegalUpwardTransition {
                from: FoldState::Unfolded,
                to: FoldState::Unfolded,
            }),
            FoldState::Latent => {
                let event = self.make_event(FoldState::Latent, FoldState::Unfolded);
                self.state = FoldState::Unfolded;
                Ok(event)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(content: &str) -> FoldEntry {
        FoldEntry::new("test.fold", content.as_bytes().to_vec())
    }

    #[test]
    fn unfold_to_latent_to_collapsed() {
        let mut e = entry("sovereign intent payload");
        assert_eq!(*e.fold_state(), FoldState::Unfolded);

        let ev = e.fold().unwrap();
        assert_eq!(ev.from, FoldState::Unfolded);
        assert_eq!(ev.to, FoldState::Latent);
        assert!(ev.bsm_code_marker.starts_with("BSM-CODE:fold:test.fold:"));
        assert_eq!(*e.fold_state(), FoldState::Latent);

        let ev2 = e.collapse().unwrap();
        assert_eq!(ev2.from, FoldState::Latent);
        assert_eq!(ev2.to, FoldState::Collapsed);
        assert!(e.content().is_none()); // Zero-Trace wipe confirmed
    }

    #[test]
    fn collapse_is_irreversible() {
        let mut e = entry("payload");
        e.collapse().unwrap();
        assert!(matches!(e.unfold(), Err(FoldError::CollapseIsIrreversible)));
        assert!(matches!(e.fold(), Err(FoldError::CollapseIsIrreversible)));
    }

    #[test]
    fn direct_collapse_wipes_content() {
        let mut e = entry("secret data");
        e.collapse().unwrap();
        assert!(e.content().is_none());
        assert!(e.anchor_hash().is_some()); // provenance survives
    }

    #[test]
    fn bsm_marker_format() {
        let mut e = entry("hello");
        let ev = e.fold().unwrap();
        assert!(ev.bsm_code_marker.contains("BSM-CODE:fold:"));
    }
}
