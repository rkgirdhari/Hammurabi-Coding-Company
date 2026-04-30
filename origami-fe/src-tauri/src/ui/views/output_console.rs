// AUTARCH Origami-FE — Output Console View
// Shows build log + generated files with BSM-C Folding (CollapsingHeader).
use egui::{RichText, ScrollArea, Ui};
use crate::app::IdeApp;
use crate::config::theme::Theme;
use crate::state::View;

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("▤ Output Console").size(18.0).strong().color(Theme::TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !app.pipeline_log.is_empty() {
                if ui.small_button("Clear log").clicked() {
                    app.pipeline_log.clear();
                }
            }
            if !app.generated_files.is_empty() {
                ui.add_space(8.0);
                if ui.button(RichText::new("⚡ Rebuild").size(12.0)
                    .color(Theme::PRIMARY)).clicked()
                {
                    app.actor.navigate(View::ProjectBuilder);
                }
            }
        });
    });
    ui.add_space(4.0);
    ui.separator();

    // ── Tabs: Log | Files ─────────────────────────────────────────────────
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("BUILD LOG").size(11.0).monospace().color(Theme::TEXT_MUTED));
        ui.add_space(8.0);
        ui.label(RichText::new(format!(
            "{} file(s)", app.generated_files.len()))
            .size(11.0).monospace().color(Theme::PRIMARY));
    });
    ui.add_space(6.0);

    // Split: top = log, bottom = folding editor
    let avail_h = ui.available_height();
    let log_h   = (avail_h * 0.30).max(80.0);
    let code_h  = (avail_h * 0.70).max(200.0);

    // Log panel
    egui::Frame::none()
        .fill(Theme::BG_RAISED)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER))
        .rounding(4.0)
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ScrollArea::vertical()
                .max_height(log_h)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if app.pipeline_log.is_empty() {
                        ui.label(RichText::new("No output yet. Run a build.")
                            .size(11.0).color(Theme::TEXT_MUTED));
                    } else {
                        for line in &app.pipeline_log {
                            let color = log_line_color(line);
                            ui.label(RichText::new(line).size(11.0)
                                .monospace().color(color));
                        }
                        if app.pipeline_running {
                            ui.label(RichText::new("⟳ Building...")
                                .size(11.0).monospace().color(Theme::WARNING));
                        }
                    }
                });
        });

    ui.add_space(8.0);
    ui.label(RichText::new("GENERATED FILES  (click ▶ to fold/unfold)")
        .size(10.0).monospace().color(Theme::TEXT_MUTED));
    ui.add_space(4.0);

    // Folding code editor
    egui::Frame::none()
        .fill(Theme::BG_SURFACE)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER))
        .rounding(4.0)
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_min_height(code_h);
            crate::ui::components::editor_widget::show(
                ui, &app.generated_files, &mut app.file_fold);
        });
}

fn log_line_color(line: &str) -> egui::Color32 {
    let l = line.to_ascii_lowercase();
    if l.contains("error") || l.contains("failed") || l.contains("fail") {
        Theme::ERROR
    } else if l.contains("warn") {
        Theme::WARNING
    } else if l.contains("complete") || l.contains("✓") || l.contains("success") {
        Theme::SUCCESS
    } else if l.starts_with('[') {
        Theme::PRIMARY
    } else {
        Theme::TEXT_DIM
    }
}
