// AUTARCH Origami-FE — Toast Overlay (egui)
use egui::{Align2, Area, Color32, Frame, Id, RichText};
use crate::state::toast_system::Toast;

/// Render active toasts as floating overlays (bottom-right corner).
pub fn show_toasts(ctx: &egui::Context, toasts: &[Toast]) {
    let screen = ctx.screen_rect();
    let mut offset_y = screen.max.y - 16.0;

    for (i, toast) in toasts.iter().rev().enumerate() {
        let height = 42.0_f32;
        offset_y -= height + 6.0;
        Area::new(Id::new(format!("toast_{i}")))
            .anchor(Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -(screen.max.y - offset_y - height)))
            .interactable(false)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(Color32::from_rgba_premultiplied(22, 28, 42, 230))
                    .stroke(egui::Stroke::new(1.0, toast.color()))
                    .rounding(6.0)
                    .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                    .show(ui, |ui| {
                        ui.label(RichText::new(&toast.message)
                            .size(12.0).color(toast.color()));
                    });
            });
    }
}
