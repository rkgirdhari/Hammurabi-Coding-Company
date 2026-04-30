// AUTARCH Origami-FE — Header Component (egui)
use egui::{RichText, Ui};
use crate::app::IdeApp;
use crate::config::theme::Theme;
use crate::state::View;

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        // Sidebar toggle
        if ui.button(if app.actor.sidebar_visible { "◀" } else { "▶" })
            .on_hover_text("Toggle sidebar").clicked()
        {
            app.actor.toggle_sidebar();
        }
        ui.separator();
        // Logo / title
        ui.label(RichText::new("AUTARCH")
            .size(16.0).strong().color(Theme::PRIMARY));
        ui.label(RichText::new("Sovereign IDE")
            .size(13.0).color(Theme::TEXT_DIM));
        ui.separator();
        // Quick-nav tabs
        nav_tab(ui, app, View::Home,           "Home");
        nav_tab(ui, app, View::ProjectBuilder, "Build");
        nav_tab(ui, app, View::Pipeline,       "Pipeline");
        nav_tab(ui, app, View::Recall,         "Recall");
        nav_tab(ui, app, View::OutputConsole,  "Output");

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(12.0);
            // Pipeline running spinner
            if app.pipeline_running {
                ui.label(RichText::new("⟳ Building...")
                    .size(12.0).color(Theme::WARNING));
            }
            ui.separator();
            nav_tab(ui, app, View::Settings, "Settings");
            nav_tab(ui, app, View::AgentMonitor, "Agents");
        });
    });
}

fn nav_tab(ui: &mut Ui, app: &mut IdeApp, view: View, label: &str) {
    let active = app.actor.current_view == view;
    let color  = if active { Theme::PRIMARY } else { Theme::TEXT_DIM };
    let resp   = ui.add(egui::Button::new(
        RichText::new(label).size(12.0).color(color))
        .frame(active));
    if resp.clicked() { app.actor.navigate(view); }
}
