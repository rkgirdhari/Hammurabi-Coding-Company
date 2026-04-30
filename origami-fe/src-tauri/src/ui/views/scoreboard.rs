// AUTARCH Origami-FE — Scoreboard View
// BSM-C v7.0.0 | Hammurabi Palette: Gold #FFE81F / Black #000000
// TARGET 2 UI: Nine Gates per-gate breakdown grid replaces hardcoded stubs.
use egui::{Color32, RichText, ScrollArea, Ui};
use crate::app::IdeApp;
use crate::config::theme::Theme;

/// Hammurabi Gold — sovereign accent.
const GOLD: Color32 = Color32::from_rgb(255, 232, 31);

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(12.0);
        ui.label(RichText::new("◈ Sovereignty Scoreboard").size(18.0).strong().color(Theme::TEXT));
        ui.label(RichText::new("BSM-C Nine Gates — per-project sovereignty audit")
            .size(11.0).color(Theme::TEXT_MUTED));
        ui.add_space(12.0);

        // ── Nine Gates Grid (TARGET 2) ────────────────────────────────────────
        if !app.gate_results.is_empty() {
            nine_gates_section(ui, app);
            ui.add_space(16.0);
            ui.separator();
            ui.add_space(12.0);
        }

        // ── Project summary table ─────────────────────────────────────────────
        if app.projects.count() == 0 {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new("No projects built yet.")
                    .size(13.0).color(Theme::TEXT_MUTED));
            });
            return;
        }

        // Table header
        egui::Frame::none().fill(Theme::BG_RAISED).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_width(ui.available_width());
                col(ui, "Project",   200.0, Theme::TEXT_MUTED);
                col(ui, "Domain",    120.0, Theme::TEXT_MUTED);
                col(ui, "SOV %",      70.0, Theme::TEXT_MUTED);
                col(ui, "ZeroTrace",  80.0, Theme::TEXT_MUTED);
                col(ui, "Features",   70.0, Theme::TEXT_MUTED);
                col(ui, "Markers",    80.0, Theme::TEXT_MUTED);
            });
        });
        ui.separator();

        let projects: Vec<_> = app.projects.all().to_vec();
        for p in &projects {
            let score_color = if p.sovereignty_score >= 100.0 { Theme::SUCCESS }
                else if p.sovereignty_score >= 80.0 { Theme::WARNING }
                else { Theme::ERROR };
            let zt_color = if p.zero_trace { Theme::SUCCESS } else { Theme::ERROR };

            ui.horizontal(|ui| {
                col(ui, &p.name,   200.0, Theme::TEXT);
                col(ui, &p.domain, 120.0, Theme::TEXT_DIM);
                ui.allocate_ui(egui::vec2(70.0, 20.0), |ui| {
                    ui.label(RichText::new(format!("{:.0}%", p.sovereignty_score))
                        .size(11.0).monospace().color(score_color));
                });
                ui.allocate_ui(egui::vec2(80.0, 20.0), |ui| {
                    ui.label(RichText::new(if p.zero_trace { "✓" } else { "✗" })
                        .size(12.0).color(zt_color));
                });
                ui.allocate_ui(egui::vec2(70.0, 20.0), |ui| {
                    ui.label(RichText::new(p.feature_count.to_string())
                        .size(11.0).color(Theme::TEXT_DIM));
                });
                ui.allocate_ui(egui::vec2(80.0, 20.0), |ui| {
                    ui.label(RichText::new(p.bsm_markers.len().to_string())
                        .size(11.0).color(Theme::TEXT_DIM));
                });
            });
            ui.separator();
        }

        // Summary
        ui.add_space(12.0);
        let avg: f64 = if projects.is_empty() { 0.0 } else {
            projects.iter().map(|p| p.sovereignty_score).sum::<f64>() / projects.len() as f64
        };
        let all_zt = projects.iter().all(|p| p.zero_trace);
        ui.horizontal(|ui| {
            ui.label(RichText::new("AGGREGATE").size(10.0).monospace().color(Theme::TEXT_MUTED));
            ui.label(RichText::new(format!("avg SOV {avg:.0}%")).size(11.0)
                .color(if avg >= 100.0 { Theme::SUCCESS } else { Theme::WARNING }));
            ui.label(RichText::new(if all_zt { "ALL ZERO-TRACE ✓" } else { "TRACE DETECTED ✗" })
                .size(11.0).color(if all_zt { Theme::SUCCESS } else { Theme::ERROR }));
        });
        ui.add_space(20.0);
    });
}

// ── Nine Gates Section ────────────────────────────────────────────────────────

fn nine_gates_section(ui: &mut Ui, app: &IdeApp) {
    let total    = app.gate_results.len();
    let passed   = app.gate_results.iter().filter(|g| g.passed).count();
    let failed   = total - passed;
    let all_pass = failed == 0;

    // Section header
    ui.horizontal(|ui| {
        ui.label(RichText::new("NINE GATES — LAST VALIDATION RUN")
            .size(10.0).monospace().color(Theme::TEXT_MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (label, color) = if all_pass {
                ("ALL 9 PASSED ✓", Theme::SUCCESS)
            } else {
                (&*format!("{passed}/9 PASSED  ·  {failed} FAILED"), Theme::ERROR)
            };
            ui.label(RichText::new(label).size(11.0).strong().monospace().color(color));
        });
    });
    ui.add_space(8.0);

    // Per-gate grid
    for gate in &app.gate_results {
        gate_row(ui, gate);
        ui.add_space(4.0);
    }
}

fn gate_row(ui: &mut Ui, gate: &crate::app::GateResult) {
    let (bg, border, status_text, status_color) = if gate.passed {
        (
            Color32::from_rgb(8, 30, 14),
            Theme::SUCCESS,
            "✅ PASSED",
            Theme::SUCCESS,
        )
    } else {
        (
            Color32::from_rgb(30, 8, 8),
            Theme::ERROR,
            "❌ FAILED",
            Theme::ERROR,
        )
    };

    egui::Frame::none()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0, border))
        .rounding(4.0)
        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());

            // Gate header
            ui.horizontal(|ui| {
                // Gate badge
                egui::Frame::none()
                    .fill(if gate.passed { Theme::SUCCESS } else { Theme::ERROR })
                    .rounding(3.0)
                    .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                    .show(ui, |ui| {
                        ui.label(RichText::new(format!("G{}", gate.gate))
                            .size(11.0).strong().monospace().color(Color32::BLACK));
                    });
                ui.add_space(8.0);
                ui.label(RichText::new(&gate.name).size(12.0).strong().color(Theme::TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(status_text)
                        .size(12.0).strong().monospace().color(status_color));
                });
            });

            // Violations (collapsed if many)
            if !gate.violations.is_empty() {
                ui.add_space(4.0);
                let preview_count = gate.violations.len().min(3);
                for v in gate.violations.iter().take(preview_count) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("▸").size(10.0).color(GOLD));
                        ui.label(RichText::new(v).size(10.0)
                            .monospace().color(Color32::from_rgb(220, 180, 100)));
                    });
                }
                if gate.violations.len() > preview_count {
                    ui.label(RichText::new(
                        format!("  … {} more violation(s)", gate.violations.len() - preview_count))
                        .size(10.0).color(Theme::TEXT_MUTED));
                }
            }
        });
}

// ── Column helper ─────────────────────────────────────────────────────────────

fn col(ui: &mut Ui, text: &str, width: f32, color: egui::Color32) {
    ui.allocate_ui(egui::vec2(width, 20.0), |ui| {
        ui.label(RichText::new(text).size(11.0).color(color));
    });
}
