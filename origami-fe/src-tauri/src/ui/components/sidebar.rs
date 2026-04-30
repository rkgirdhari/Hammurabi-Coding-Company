// AUTARCH Origami-FE — Sidebar Component (egui)
use egui::{RichText, ScrollArea, Ui};
use crate::app::IdeApp;
use crate::config::theme::Theme;
use crate::state::View;

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ui.set_min_height(ui.available_height());
    ui.style_mut().visuals.panel_fill = Theme::BG_PANEL;

    ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(8.0);
        section_label(ui, "WORKSPACE");
        nav_item(ui, app, View::Home,             "⌂",  "Home");
        nav_item(ui, app, View::ProjectBuilder,   "⚡", "Build");
        nav_item(ui, app, View::ComponentCrafter, "◈",  "Crafter");
        nav_item(ui, app, View::Pipeline,         "→",  "Pipeline");
        nav_item(ui, app, View::OutputConsole,    "▤",  "Output");
        nav_item(ui, app, View::Recall,           "⊞",  "RAMemory");

        ui.add_space(12.0);
        section_label(ui, "SYSTEM");
        nav_item(ui, app, View::AgentMonitor,  "⚙",  "Agents");
        nav_item(ui, app, View::Scoreboard,    "◈",  "Scoreboard");
        nav_item(ui, app, View::Documentation, "☰",  "Docs");
        nav_item(ui, app, View::Settings,      "✦",  "Settings");

        ui.add_space(12.0);
        // Recent projects mini-list
        if app.projects.count() > 0 {
            section_label(ui, "RECENT");
            for p in app.projects.all().iter().rev().take(5) {
                let resp = ui.add(
                    egui::Label::new(
                        RichText::new(format!("  {}", p.name))
                            .size(11.0).color(Theme::TEXT_DIM))
                    .sense(egui::Sense::click()));
                if resp.clicked() {
                    app.actor.navigate(View::Scoreboard);
                }
                resp.on_hover_text(format!("{}  SOV {:.0}%", p.namespace, p.sovereignty_score));
            }
        }

        // Sovereignty score orb at bottom
        ui.add_space(20.0);
        ui.separator();
        ui.add_space(6.0);
        let color = if app.sovereignty_score >= 100.0 { Theme::SUCCESS }
            else if app.sovereignty_score >= 80.0 { Theme::WARNING }
            else { Theme::TEXT_MUTED };
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new(
                format!("SOV {:.0}%", app.sovereignty_score))
                .size(11.0).monospace().color(color));
        });
        ui.add_space(4.0);
    });
}

fn section_label(ui: &mut Ui, label: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(label).size(9.0).color(Theme::TEXT_MUTED).monospace());
    ui.add_space(2.0);
}

fn nav_item(ui: &mut Ui, app: &mut IdeApp, view: View, icon: &str, label: &str) {
    let active = app.actor.current_view == view;
    let bg     = if active { Theme::PRIMARY_DIM } else { egui::Color32::TRANSPARENT };
    let fg     = if active { Theme::PRIMARY     } else { Theme::TEXT_DIM };

    let resp = egui::Frame::none()
        .fill(bg)
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .rounding(4.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon).size(12.0).color(fg));
                ui.label(RichText::new(label).size(12.0).color(fg));
            });
        });
    if resp.response.interact(egui::Sense::click()).clicked() {
        app.actor.navigate(view);
    }
}
