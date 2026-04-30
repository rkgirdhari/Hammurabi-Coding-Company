// AUTARCH Origami-FE — UI Constants
// BSM-C v7.0.0 — Zero Tauri. Pure egui.

/// Sidebar width in logical pixels.
pub const SIDEBAR_WIDTH: f32 = 200.0;

/// Status bar height in logical pixels.
pub const STATUS_BAR_HEIGHT: f32 = 22.0;

/// Top header height.
pub const HEADER_HEIGHT: f32 = 44.0;

/// Default editor font size (pt).
pub const EDITOR_FONT_DEFAULT: u8 = 13;
pub const EDITOR_FONT_MIN: u8 = 10;
pub const EDITOR_FONT_MAX: u8 = 24;

/// Accordion-BE base URL (overridable via env AUTARCH_BE_URL).
pub const ACCORDION_BE_DEFAULT: &str = "http://127.0.0.1:8080";

/// Max NLP intent length (chars).
pub const INTENT_MAX_LEN: usize = 10_000;

/// Pipeline stage labels (L0 → L4).
pub const PIPELINE_STAGES: &[(&str, &str)] = &[
    ("L0", "Intent"),
    ("L1", "Schema"),
    ("L2", "Crystal"),
    ("L3", "Forge"),
    ("L4", "Artifact"),
];
