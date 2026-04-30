/// Focus Mode — reduces cognitive overhead by narrowing context.

#[derive(Debug, Clone, PartialEq)]
pub enum FocusMode {
    /// Full workspace visible
    Open,
    /// Single file/namespace visible
    Focused { namespace: String },
    /// Deep work — all distractions hidden
    Deep { task: String },
}

impl FocusMode {
    pub fn is_distraction_blocking(&self) -> bool {
        matches!(self, FocusMode::Deep { .. })
    }
}

impl Default for FocusMode {
    fn default() -> Self { FocusMode::Open }
}
