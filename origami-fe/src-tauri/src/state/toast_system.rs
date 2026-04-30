// AUTARCH Origami-FE — Toast Notification System (RAM-only)
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ToastKind { Info, Success, Warning, Error }

#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub kind: ToastKind,
    /// Remaining display frames (countdown to auto-dismiss).
    pub ttl: u32,
}

impl Toast {
    pub fn new(message: impl Into<String>, kind: ToastKind) -> Self {
        Self { message: message.into(), kind, ttl: 180 }
    }
    pub fn color(&self) -> egui::Color32 {
        use crate::config::theme::Theme;
        match self.kind {
            ToastKind::Info    => Theme::INFO,
            ToastKind::Success => Theme::SUCCESS,
            ToastKind::Warning => Theme::WARNING,
            ToastKind::Error   => Theme::ERROR,
        }
    }
}

/// RAM-only toast queue.
#[derive(Default)]
pub struct ToastSystem { pub toasts: Vec<Toast> }

impl ToastSystem {
    pub fn new() -> Self { Self::default() }
    pub fn push(&mut self, msg: impl Into<String>, kind: ToastKind) {
        self.toasts.push(Toast::new(msg, kind));
    }
    /// Tick all toasts — remove expired ones. Returns true if any remain.
    pub fn tick(&mut self) -> bool {
        self.toasts.retain_mut(|t| { t.ttl = t.ttl.saturating_sub(1); t.ttl > 0 });
        !self.toasts.is_empty()
    }
}
