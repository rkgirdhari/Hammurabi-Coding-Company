// AUTARCH Origami-FE — Home View (egui)
// Shows recent projects grid + pipeline status strip + quick-start buttons.
use egui::{RichText, ScrollArea, Ui};
use crate::app::IdeApp;
use crate::config::theme::Theme;
use crate::state::View;

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(20.0);

        // ── Page title ────────────────────────────────────────────────────────
        ui.horizontal(|ui| {
            ui.label(RichText::new("Sovereign Workspace")
                .size(22.0).strong().color(Theme::TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(RichText::new("⚡ New Build").color(Theme::PRIMARY)).clicked() {
                    app.actor.navigate(View::ProjectBuilder);
                }
                ui.add_space(8.0);
            });
        });
        ui.label(RichText::new("Zero-Trace | Nine Gates | Article IX Genesis")
            .size(11.0).color(Theme::TEXT_MUTED));
        ui.add_space(16.0);

        // ── Pipeline status strip ─────────────────────────────────────────────
        pipeline_strip(ui, app);
        ui.add_space(20.0);

        // ── Projects grid ─────────────────────────────────────────────────────
        ui.label(RichText::new("RECENT PROJECTS").size(10.0)
            .color(Theme::TEXT_MUTED).monospace());
        ui.add_space(8.0);

        if app.projects.count() == 0 {
            empty_state(ui, app);
        } else {
            let projects: Vec<_> = app.projects.all().iter().cloned().collect();
            egui::Grid::new("projects_grid")
                .num_columns(3)
                .spacing([12.0, 12.0])
                .show(ui, |ui| {
                    for (i, p) in projects.iter().enumerate() {
                        project_card(ui, p, app);
                        if (i + 1) % 3 == 0 { ui.end_row(); }
                    }
                });
        }
        ui.add_space(20.0);
    });
}

fn pipeline_strip(ui: &mut Ui, app: &IdeApp) {
    use crate::config::constants::PIPELINE_STAGES;
    egui::Frame::none()
        .fill(Theme::BG_SURFACE)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER))
        .rounding(6.0)
        .inner_margin(egui::Margin::symmetric(16.0, 10.0))
        .show(ui, |ui| {
            ui.label(RichText::new("BSM-C PIPELINE").size(9.0)
                .color(Theme::TEXT_MUTED).monospace());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                for (i, (level, name)) in PIPELINE_STAGES.iter().enumerate() {
                    let done = app.pipeline_stage > i;
                    let active = app.pipeline_stage == i && app.pipeline_running;
                    let (bg, fg) = if done || active {
                        (Theme::PRIMARY_DIM, Theme::PRIMARY)
                    } else {
                        (Theme::BG_RAISED, Theme::TEXT_MUTED)
                    };
                    egui::Frame::none().fill(bg).rounding(4.0)
                        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new(*level).size(9.0)
                                    .monospace().color(fg).strong());
                                ui.label(RichText::new(*name).size(11.0).color(fg));
                            });
                        });
                    if i < PIPELINE_STAGES.len() - 1 {
                        ui.label(RichText::new("→").color(Theme::TEXT_MUTED));
                    }
                }
                ui.add_space(8.0);
                let sov_color = if app.sovereignty_score >= 100.0 { Theme::SUCCESS }
                    else { Theme::TEXT_MUTED };
                ui.label(RichText::new("SOVEREIGN").size(10.0)
                    .monospace().color(sov_color).strong());
            });
        });
}

fn empty_state(ui: &mut Ui, app: &mut IdeApp) {
    ui.centered_and_justified(|ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.label(RichText::new("No projects yet").size(16.0).color(Theme::TEXT_DIM));
            ui.label(RichText::new("Build your first sovereign application.")
                .size(12.0).color(Theme::TEXT_MUTED));
            ui.add_space(16.0);
            if ui.button(RichText::new("⚡ Start Building").color(Theme::PRIMARY)
                .size(14.0)).clicked()
            {
                app.actor.navigate(View::ProjectBuilder);
            }
        });
    });
}

fn project_card(ui: &mut Ui, p: &crate::state::project_store::ProjectMetadata, app: &mut IdeApp) {
    let score_color = if p.sovereignty_score >= 100.0 { Theme::SUCCESS }
        else if p.sovereignty_score >= 80.0 { Theme::WARNING }
        else { Theme::ERROR };
    let resp = egui::Frame::none()
        .fill(Theme::BG_SURFACE)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER))
        .rounding(6.0)
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_width(220.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(&p.name).size(14.0).strong().color(Theme::TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{} {:.0}%", p.score_badge(), p.sovereignty_score))
                        .size(11.0).monospace().color(score_color));
                });
            });
            ui.label(RichText::new(format!("{} • v{}", p.namespace, p.version))
                .size(10.0).monospace().color(Theme::TEXT_MUTED));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} entities", p.entity_count))
                    .size(10.0).color(Theme::TEXT_MUTED));
                let zt_color = if p.zero_trace { Theme::SUCCESS } else { Theme::ERROR };
                ui.label(RichText::new(if p.zero_trace { "Zero-Trace" } else { "⚠ Trace" })
                    .size(10.0).color(zt_color));
            });
        });
    if resp.response.interact(egui::Sense::click()).clicked() {
        app.actor.navigate(View::Scoreboard);
    }
}
