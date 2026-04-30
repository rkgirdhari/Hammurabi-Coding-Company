// AUTARCH Origami-FE — Toolbar Component
use egui::{RichText, Ui};
use crate::app::IdeApp;
use crate::config::theme::Theme;
use crate::state::View;

/// Context-sensitive toolbar rendered below the header for the Build view.
pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        match app.actor.current_view {
            View::ProjectBuilder | View::OutputConsole => {
                build_toolbar(ui, app);
            }
            View::Recall => {
                recall_toolbar(ui, app);
            }
            _ => {
                ui.label(RichText::new("AUTARCH IDE — BSM-C v7.0.0")
                    .size(10.0).monospace().color(Theme::TEXT_MUTED));
            }
        }
    });
}

fn build_toolbar(ui: &mut Ui, app: &mut IdeApp) {
    let can = !app.pipeline_running && !app.intent_buf.trim().is_empty();
    ui.add_enabled_ui(can, |ui| {
        if ui.button(RichText::new("⚡ Run Pipeline").size(11.0)
            .color(Theme::PRIMARY)).clicked()
        {
            app.run_pipeline();
        }
    });
    ui.separator();
    if ui.small_button("Clear").clicked() {
        app.intent_buf.clear();
        app.generated_files.clear();
        app.file_fold.clear();
        app.pipeline_log.clear();
        app.crystal_markers.clear();
        app.gate_results.clear();
        app.sig_verified = None;
        app.detected_level = None;
        app.sovereignty_score = 0.0;
    }
    ui.separator();
    ui.checkbox(&mut app.write_to_disk, RichText::new("Write").size(10.0));
    ui.checkbox(&mut app.run_validate,  RichText::new("Validate").size(10.0));
    ui.checkbox(&mut app.run_sign,      RichText::new("Sign").size(10.0));
}

fn recall_toolbar(ui: &mut Ui, app: &mut IdeApp) {
    ui.label(RichText::new("RAMemory:").size(10.0).color(Theme::TEXT_MUTED));
    if ui.small_button("Clear results").clicked() {
        app.recall_results.clear();
        app.recall_query.clear();
    }
}
