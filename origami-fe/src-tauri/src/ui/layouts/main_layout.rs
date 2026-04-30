// AUTARCH Origami-FE — Main Layout helpers
// The primary layout is handled by eframe panels in IdeApp::update().
// This module provides shared layout utilities.

use egui::{Margin, Ui};
use crate::config::theme::Theme;

/// Wrap content in a standard content card frame.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::none()
        .fill(Theme::BG_SURFACE)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER))
        .rounding(6.0)
        .inner_margin(Margin::same(16.0))
        .show(ui, add)
}

/// Wrap content in a code/monospace frame.
pub fn code_frame<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::none()
        .fill(Theme::BG_RAISED)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER_DIM))
        .rounding(4.0)
        .inner_margin(Margin::same(10.0))
        .show(ui, add)
}

/// Horizontal key-value row used in detail panels.
pub fn kv_row(ui: &mut Ui, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.allocate_ui(egui::vec2(140.0, 18.0), |ui| {
            ui.label(egui::RichText::new(key).size(11.0).color(Theme::TEXT_MUTED));
        });
        ui.label(egui::RichText::new(value).size(11.0).color(Theme::TEXT));
    });
}
