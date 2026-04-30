// AUTARCH Origami-FE — Agent Monitor View (AI Highway)
// Shows live Highway metrics: routed packets, lanes, sovereignty score.
use egui::{RichText, ScrollArea, Ui};
use crate::app::{AgentEvent, AgentEventStatus, IdeApp};
use crate::config::theme::Theme;

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(12.0);
        ui.label(RichText::new("⚙ AI Highway — Agent Monitor")
            .size(18.0).strong().color(Theme::TEXT));
        ui.label(RichText::new(
            "Five-Level Intelligence Stack: L0 Raw → L1 Schema → L2 BSM → L3 AST → L4 Artifact")
            .size(11.0).color(Theme::TEXT_MUTED));
        ui.add_space(12.0);

        // Live metrics — updated after each pipeline run via apply_response().
        highway_metrics(ui, app);

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(8.0);

        invocation_stream(ui, app);

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(8.0);

        // Lane pool status
        ui.label(RichText::new("LANE POOL").size(10.0).monospace().color(Theme::TEXT_MUTED));
        ui.add_space(6.0);
        let lanes = &[
            ("RawIntent",      "L0 → L1  NLP parsing lane"),
            ("StructuredIntent","L1 → L2  schema enrichment"),
            ("BsmTokens",      "L2 → L3  crystal compilation"),
            ("SemanticAst",    "L3 → L4  workspace forge"),
            ("BinaryArtifact", "L4  signed output"),
            ("Sovereign",      "Cross-level sovereignty enforcer"),
        ];
        for (lane, desc) in lanes.iter() {
            ui.horizontal(|ui| {
                egui::Frame::none()
                    .fill(Theme::PRIMARY_DIM).rounding(3.0)
                    .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                    .show(ui, |ui| {
                        ui.label(RichText::new(*lane).size(10.0)
                            .monospace().color(Theme::PRIMARY));
                    });
                ui.label(RichText::new(*desc).size(11.0).color(Theme::TEXT_DIM));
            });
            ui.add_space(2.0);
        }

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        // TollGate rules
        ui.label(RichText::new("TOLLGATE RULES").size(10.0).monospace().color(Theme::TEXT_MUTED));
        ui.add_space(4.0);
        for rule in &[
            "Sovereignty score < 80  → REJECTED",
            "Empty payload           → REJECTED",
            "Banned namespace        → REJECTED (localStorage, eval, etc.)",
            "Rate limit > 100 pkt/s  → THROTTLED",
            "L0 → L2+ direct jump   → BLOCKED (must step L0→L1→L2)",
        ] {
            ui.horizontal(|ui| {
                ui.label(RichText::new("⊘").size(11.0).color(Theme::ERROR));
                ui.label(RichText::new(*rule).size(11.0).color(Theme::TEXT_DIM));
            });
        }
        ui.add_space(20.0);
    });
}

fn highway_metrics(ui: &mut Ui, app: &IdeApp) {
    let packets  = app.highway_packets_routed;
    let elevated = app.highway_elevated;
    let rejected = app.highway_rejected;
    let sov_pct  = format!("{:.0}%", app.sovereignty_score);

    egui::Frame::none()
        .fill(Theme::BG_SURFACE)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER))
        .rounding(6.0)
        .inner_margin(egui::Margin::symmetric(16.0, 12.0))
        .show(ui, |ui| {
            ui.label(RichText::new("LIVE METRICS").size(10.0)
                .monospace().color(Theme::TEXT_MUTED));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                metric_tile(ui, "Pkts Routed", &packets.to_string());
                metric_tile(ui, "Elevated",    &elevated.to_string());
                metric_tile(ui, "Rejected",    &rejected.to_string());
                metric_tile(ui, "SOV Score",   &sov_pct);
            });
            ui.add_space(4.0);
            if packets == 0 {
                ui.label(RichText::new(
                    "Run a build to populate live highway telemetry.")
                    .size(10.0).color(Theme::TEXT_MUTED));
            } else {
                ui.label(RichText::new(
                    format!("{} L2 marker packets processed this session.", packets))
                    .size(10.0).color(Theme::TEXT_DIM));
            }
        });
}

fn invocation_stream(ui: &mut Ui, app: &IdeApp) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("INVOCATION STREAM").size(10.0).monospace().color(Theme::TEXT_MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{} event(s)", app.agent_events.len()))
                    .size(10.0)
                    .monospace()
                    .color(Theme::PRIMARY),
            );
        });
    });
    ui.add_space(6.0);

    egui::Frame::none()
        .fill(Theme::BG_SURFACE)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER))
        .rounding(6.0)
        .inner_margin(egui::Margin::same(10.0))
        .show(ui, |ui| {
            if app.agent_events.is_empty() {
                ui.label(
                    RichText::new("Run a build to populate the RAM-only agent stream.")
                        .size(11.0)
                        .color(Theme::TEXT_MUTED),
                );
                return;
            }

            for event in app.agent_events.iter().rev() {
                event_row(ui, event);
                ui.add_space(4.0);
            }
        });
}

fn event_row(ui: &mut Ui, event: &AgentEvent) {
    let (row_bg, border, status_text, status_color) = match event.status {
        AgentEventStatus::Running => (
            Theme::BG_RAISED,
            Theme::PRIMARY,
            "RUNNING",
            Theme::PRIMARY,
        ),
        AgentEventStatus::Success => (
            egui::Color32::from_rgb(8, 30, 14),
            Theme::SUCCESS,
            "OK",
            Theme::SUCCESS,
        ),
        AgentEventStatus::Warning => (
            egui::Color32::from_rgb(40, 28, 0),
            Theme::WARNING,
            "WARN",
            Theme::WARNING,
        ),
        AgentEventStatus::Error => (
            egui::Color32::from_rgb(30, 8, 8),
            Theme::ERROR,
            "ERROR",
            Theme::ERROR,
        ),
        AgentEventStatus::Info => (
            Theme::BG_RAISED,
            Theme::TEXT_DIM,
            "INFO",
            Theme::TEXT_DIM,
        ),
    };

    egui::Frame::none()
        .fill(row_bg)
        .stroke(egui::Stroke::new(1.0, border))
        .rounding(4.0)
        .inner_margin(egui::Margin::symmetric(10.0, 7.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                badge(ui, &event.stage, Theme::PRIMARY_DIM, Theme::PRIMARY);
                badge(ui, &event.agent, Theme::BG_RAISED, Theme::TEXT);
                badge(ui, status_text, row_bg, status_color);
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(&event.summary)
                    .size(10.0)
                    .monospace()
                    .color(Theme::TEXT_DIM),
            );
        });
}

fn badge(ui: &mut Ui, text: &str, bg: egui::Color32, fg: egui::Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(3.0)
        .inner_margin(egui::Margin::symmetric(6.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.0).monospace().color(fg));
        });
    ui.add_space(4.0);
}

fn metric_tile(ui: &mut Ui, label: &str, value: &str) {
    egui::Frame::none()
        .fill(Theme::BG_RAISED).rounding(4.0)
        .inner_margin(egui::Margin::symmetric(14.0, 8.0))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(value).size(20.0)
                    .strong().color(Theme::PRIMARY));
                ui.label(RichText::new(label).size(9.0)
                    .color(Theme::TEXT_MUTED).monospace());
            });
        });
    ui.add_space(6.0);
}
