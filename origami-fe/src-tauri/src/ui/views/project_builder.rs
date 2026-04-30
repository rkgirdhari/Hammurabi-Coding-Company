// AUTARCH Origami-FE — Project Builder View (NLP → Code Generation)
// BSM-C v7.0.0: L0 intent → L1 schema → L2 crystal → L3 forge → L4 artifact
//
// This is the primary IDE panel. The developer types a natural-language intent
// (L0), hits "Build", and the RamGenie + BSM-C pipeline generates a complete
// sovereign Rust workspace displayed in the folding code editor.
// TARGET 4 UI: dynamic CompilationLevel label from Venice intent classification.
use egui::{Color32, RichText, ScrollArea, Ui};
use crate::app::IdeApp;
use crate::config::{constants::INTENT_MAX_LEN, theme::Theme};
use crate::state::View;

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ui.add_space(12.0);
    ui.label(RichText::new("⚡ Sovereign Build — NLP → Code")
        .size(18.0).strong().color(Theme::TEXT));
    ui.label(RichText::new("L0 intent → RamGenie → BSM-C Crystal → Forge → Genesis")
        .size(11.0).color(Theme::TEXT_MUTED));
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(10.0);

    // ── Split layout: left = intent form, right = generated output ─────────
    let avail = ui.available_width();
    ui.columns(2, |cols| {
        intent_panel(&mut cols[0], app, avail / 2.0);
        output_panel(&mut cols[1], app);
    });
}

fn intent_panel(ui: &mut Ui, app: &mut IdeApp, _width: f32) {
    ui.label(RichText::new("INTENT  (L0 Natural Language)").size(10.0)
        .monospace().color(Theme::TEXT_MUTED));
    ui.add_space(6.0);

    // Multiline NLP input
    egui::Frame::none()
        .fill(Theme::BG_RAISED)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER))
        .rounding(4.0)
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut app.intent_buf)
                    .font(egui::FontId::monospace(12.0))
                    .hint_text(
"Describe what to build in plain English.\n\
Example: \"Create a sovereign encrypted API server with axum, krypt-db \
AES-256-GCM storage, Nine Gates validation, and Genesis signing.\""
                    )
                    .desired_rows(8)
                    .desired_width(f32::INFINITY)
                    .text_color(Theme::TEXT)
                    .frame(false),
            );
        });

    // Char counter
    let len = app.intent_buf.len();
    let over = len > INTENT_MAX_LEN;
    ui.label(RichText::new(format!("{}/{}", len, INTENT_MAX_LEN)).size(10.0)
        .color(if over { Theme::ERROR } else { Theme::TEXT_MUTED }));
    ui.add_space(8.0);

    // Project name
    ui.label(RichText::new("PROJECT NAME").size(10.0).monospace().color(Theme::TEXT_MUTED));
    ui.add(egui::TextEdit::singleline(&mut app.project_name_buf)
        .desired_width(f32::INFINITY)
        .font(egui::FontId::monospace(12.0))
        .text_color(Theme::TEXT));
    ui.add_space(8.0);

    // Options row
    ui.horizontal(|ui| {
        ui.checkbox(&mut app.write_to_disk, RichText::new("Write files").size(11.0));
        ui.checkbox(&mut app.run_validate,  RichText::new("Nine Gates").size(11.0));
        ui.checkbox(&mut app.run_sign,      RichText::new("Genesis sign").size(11.0));
    });
    ui.add_space(10.0);

    // Build button
    let can_build = !app.intent_buf.trim().is_empty()
        && !over && !app.pipeline_running;

    ui.add_enabled_ui(can_build, |ui| {
        let btn = ui.add_sized(
            [ui.available_width(), 36.0],
            egui::Button::new(
                RichText::new(if app.pipeline_running {
                    "⟳  Building..."
                } else {
                    "⚡  Build Sovereign App"
                })
                .size(14.0).strong()
                .color(if can_build { Theme::BG_BASE } else { Theme::TEXT_MUTED }),
            )
            .fill(if can_build { Theme::PRIMARY } else { Theme::BG_RAISED }),
        );
        if btn.clicked() {
            app.run_pipeline();
            app.actor.navigate(View::OutputConsole);
        }
    });

    ui.add_space(16.0);

    // ── Pipeline stage indicator ────────────────────────────────────────────
    use crate::config::constants::PIPELINE_STAGES;
    ui.label(RichText::new("PIPELINE STAGES").size(10.0)
        .monospace().color(Theme::TEXT_MUTED));
    ui.add_space(4.0);
    for (i, (level, name)) in PIPELINE_STAGES.iter().enumerate() {
        let done   = !app.pipeline_running && app.pipeline_stage >= i && app.sovereignty_score > 0.0;
        let active = app.pipeline_running && app.pipeline_stage == i;
        let color  = if done { Theme::SUCCESS }
            else if active { Theme::PRIMARY }
            else { Theme::TEXT_MUTED };
        let prefix = if done { "✓" } else if active { "⟳" } else { "○" };
        ui.label(RichText::new(format!("{prefix}  {level}  {name}"))
            .size(11.0).color(color).monospace());
    }

    // ── Intent classification label (TARGET 4) ──────────────────────────────
    if let Some(level) = &app.detected_level {
        ui.add_space(8.0);
        detected_level_chip(ui, level);
    }

    // ── Log preview ─────────────────────────────────────────────────────────
    if !app.pipeline_log.is_empty() {
        ui.add_space(10.0);
        ui.separator();
        ui.label(RichText::new("BUILD LOG").size(10.0)
            .monospace().color(Theme::TEXT_MUTED));
        ScrollArea::vertical().max_height(120.0).stick_to_bottom(true).show(ui, |ui| {
            for line in app.pipeline_log.iter().rev().take(20) {
                ui.label(RichText::new(line).size(10.0)
                    .monospace().color(Theme::TEXT_DIM));
            }
        });
    }
}

// ── CompilationLevel chip ─────────────────────────────────────────────────────

/// Renders the detected CompilationLevel as a colour-coded status chip.
///
/// Colors by stage depth:
///   L0 = muted (raw intent)
///   L1 = info blue (structure)
///   L2 = primary (logic)
///   L3 = warning amber (implementation)
///   L4 = success green (binary)
fn detected_level_chip(ui: &mut Ui, level_str: &str) {
    let (bg, fg, border) = level_colors(level_str);
    ui.label(RichText::new("VENICE CLASSIFICATION").size(10.0)
        .monospace().color(Theme::TEXT_MUTED));
    ui.add_space(2.0);
    egui::Frame::none()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0, border))
        .rounding(4.0)
        .inner_margin(egui::Margin::symmetric(10.0, 5.0))
        .show(ui, |ui| {
            ui.label(RichText::new(level_str)
                .size(12.0).strong().monospace().color(fg));
        });
}

fn level_colors(s: &str) -> (Color32, Color32, Color32) {
    let lower = s.to_ascii_lowercase();
    if lower.contains("l4") || lower.contains("binary") {
        // Green: fully compiled
        (Color32::from_rgb(8, 40, 16), Theme::SUCCESS, Theme::SUCCESS)
    } else if lower.contains("l3") || lower.contains("implementation") {
        // Amber: implementation stage
        (Color32::from_rgb(40, 28, 0), Theme::WARNING, Theme::WARNING)
    } else if lower.contains("l2") || lower.contains("logic") {
        // Teal: logic/semantic
        (Theme::PRIMARY_DIM, Theme::PRIMARY, Theme::PRIMARY)
    } else if lower.contains("l1") || lower.contains("structure") {
        // Info: structural
        (Color32::from_rgb(16, 20, 50), Theme::INFO, Theme::INFO)
    } else {
        // L0 default: muted
        (Theme::BG_RAISED, Theme::TEXT_DIM, Theme::BORDER)
    }
}

fn output_panel(ui: &mut Ui, app: &mut IdeApp) {
    ui.label(RichText::new("GENERATED WORKSPACE  (L3 Forge Output — Folding View)")
        .size(10.0).monospace().color(Theme::TEXT_MUTED));
    ui.add_space(6.0);
    crate::ui::components::editor_widget::show(ui, &app.generated_files, &mut app.file_fold);
}
