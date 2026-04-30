// AUTARCH Origami-FE — Sovereign Button Component
use egui::{Color32, Response, RichText, Ui};
use crate::config::theme::Theme;

pub enum BtnStyle { Primary, Danger, Ghost }

/// Render a styled button. Returns true if clicked.
pub fn sovereign_btn(ui: &mut Ui, label: &str, style: BtnStyle) -> bool {
    let (bg, fg): (Color32, Color32) = match style {
        BtnStyle::Primary => (Theme::PRIMARY, Theme::BG_BASE),
        BtnStyle::Danger  => (Theme::ERROR,   Theme::TEXT),
        BtnStyle::Ghost   => (Theme::BG_RAISED, Theme::TEXT_DIM),
    };
    ui.add(egui::Button::new(RichText::new(label).size(12.0).color(fg)).fill(bg))
        .clicked()
}

/// Icon button (small, square).
pub fn icon_btn(ui: &mut Ui, icon: &str, tooltip: &str) -> Response {
    ui.button(icon).on_hover_text(tooltip)
}
