// AUTARCH Origami-FE — AUTARCH Sovereign Colour Palette
// BSM-C v7.0.0 — Zero Tauri. Pure egui.

use egui::Color32;

/// AUTARCH dark-mode colour scheme.
pub struct Theme;

impl Theme {
    // ── Backgrounds ──────────────────────────────────────────────────────────
    pub const BG_BASE:    Color32 = Color32::from_rgb(10,  12,  18);
    pub const BG_SURFACE: Color32 = Color32::from_rgb(16,  20,  30);
    pub const BG_RAISED:  Color32 = Color32::from_rgb(22,  28,  42);
    pub const BG_PANEL:   Color32 = Color32::from_rgb(14,  18,  26);

    // ── Borders ──────────────────────────────────────────────────────────────
    pub const BORDER:     Color32 = Color32::from_rgb(38,  46,  68);
    pub const BORDER_DIM: Color32 = Color32::from_rgb(28,  34,  50);

    // ── Accent (sovereign teal/blue) ─────────────────────────────────────────
    pub const PRIMARY:    Color32 = Color32::from_rgb(56, 189, 248);
    pub const PRIMARY_DIM:Color32 = Color32::from_rgb(14,  60,  92);

    // ── Text ─────────────────────────────────────────────────────────────────
    pub const TEXT:       Color32 = Color32::from_rgb(226, 232, 240);
    pub const TEXT_DIM:   Color32 = Color32::from_rgb(148, 163, 184);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(71,  85, 105);

    // ── Status ───────────────────────────────────────────────────────────────
    pub const SUCCESS:    Color32 = Color32::from_rgb( 34, 197,  94);
    pub const WARNING:    Color32 = Color32::from_rgb(234, 179,   8);
    pub const ERROR:      Color32 = Color32::from_rgb(239,  68,  68);
    pub const INFO:       Color32 = Color32::from_rgb(99,  102, 241);

    // ── Code / Monospace ─────────────────────────────────────────────────────
    pub const CODE_KW:    Color32 = Color32::from_rgb(196, 148, 255); // keywords
    pub const CODE_STR:   Color32 = Color32::from_rgb(134, 239, 172); // strings
    pub const CODE_NUM:   Color32 = Color32::from_rgb(251, 191, 105); // numbers
    pub const CODE_CMT:   Color32 = Color32::from_rgb(71,  85, 105);  // comments
    pub const CODE_TYPE:  Color32 = Color32::from_rgb(125, 211, 252); // types
}

/// Apply the AUTARCH theme visuals to an egui context.
pub fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.window_fill       = Theme::BG_BASE;
    style.visuals.panel_fill        = Theme::BG_PANEL;
    style.visuals.extreme_bg_color  = Theme::BG_BASE;
    style.visuals.faint_bg_color    = Theme::BG_SURFACE;
    style.visuals.code_bg_color     = Theme::BG_RAISED;
    style.visuals.window_stroke     = egui::Stroke::new(1.0, Theme::BORDER);
    style.visuals.widgets.noninteractive.bg_fill  = Theme::BG_SURFACE;
    style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, Theme::TEXT_DIM);
    style.visuals.widgets.inactive.bg_fill         = Theme::BG_RAISED;
    style.visuals.widgets.hovered.bg_fill          = Theme::PRIMARY_DIM;
    style.visuals.widgets.active.bg_fill           = Theme::PRIMARY;
    style.visuals.selection.bg_fill                = Theme::PRIMARY_DIM;
    style.visuals.selection.stroke                 = egui::Stroke::new(1.0, Theme::PRIMARY);
    style.visuals.override_text_color = Some(Theme::TEXT);
    ctx.set_style(style);
}
