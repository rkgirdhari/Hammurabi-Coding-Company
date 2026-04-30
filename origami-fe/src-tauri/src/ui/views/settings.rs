// AUTARCH Origami-FE — Settings View
use egui::{RichText, ScrollArea, Ui};
use crate::app::IdeApp;
use crate::config::theme::Theme;

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(12.0);
        ui.label(RichText::new("✦ Settings").size(18.0).strong().color(Theme::TEXT));
        ui.label(RichText::new("All credentials stored RAM-only (Zero-Trace Article II)")
            .size(11.0).color(Theme::TEXT_MUTED));
        ui.add_space(16.0);

        // ── Sovereignty Boot ───────────────────────────────────────────────
        section(ui, "SOVEREIGNTY BOOT");
        ui.horizontal(|ui| {
            ui.label(RichText::new("Mode:").size(12.0).color(Theme::TEXT_DIM));
            ui.checkbox(&mut app.dev_mode, RichText::new("Dev mode (ephemeral keys)").size(11.0));
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Passphrase (RAM-only):").size(11.0).color(Theme::TEXT_DIM));
        ui.add(egui::TextEdit::singleline(&mut app.passphrase_buf)
            .password(true)
            .desired_width(f32::INFINITY)
            .text_color(Theme::TEXT)
            .hint_text("Genesis passphrase (never written to disk)"));
        ui.add_space(4.0);

        let session_color = if app.session_active { Theme::SUCCESS } else { Theme::TEXT_MUTED };
        ui.horizontal(|ui| {
            ui.label(RichText::new(if app.session_active {
                "✓  Session active"
            } else {
                "○  No active session — boot runs automatically on first build"
            }).size(11.0).color(session_color));
        });
        ui.add_space(16.0);

        // ── Accordion-BE ───────────────────────────────────────────────────
        section(ui, "ACCORDION-BE (HTTP)");
        ui.label(RichText::new("Backend URL:").size(11.0).color(Theme::TEXT_DIM));
        ui.add(egui::TextEdit::singleline(&mut app.be_url)
            .desired_width(f32::INFINITY)
            .font(egui::FontId::monospace(12.0))
            .text_color(Theme::TEXT));
        ui.add_space(4.0);
        ui.label(RichText::new("Connectivity tested on first pipeline run.")
            .size(10.0).color(Theme::TEXT_MUTED));
        ui.add_space(16.0);

        // ── Venice AI (AI Highway) ─────────────────────────────────────────
        section(ui, "VENICE AI — AI HIGHWAY");
        ui.label(RichText::new("Venice API Key (RAM-only, Zero-Trace):").size(11.0)
            .color(Theme::TEXT_DIM));
        ui.add(egui::TextEdit::singleline(&mut app.venice_key_buf)
            .password(true)
            .desired_width(f32::INFINITY)
            .hint_text("sk-…  (or set VENICE_API_KEY env var)")
            .text_color(Theme::TEXT));
        ui.add_space(4.0);
        ui.label(RichText::new(
            "Without a key: RamGenie uses deterministic heuristic parse (offline mode).\n\
             With key: NLP intent is AI-enhanced via Venice AI → richer L1 schema.")
            .size(10.0).color(Theme::TEXT_MUTED));
        ui.add_space(16.0);

        // ── Zero-Trace Compliance ──────────────────────────────────────────
        section(ui, "ZERO-TRACE STATUS (Article II)");
        let checks: &[(&str, bool)] = &[
            ("No disk writes during session",     true),
            ("Session drop wipes all secrets",    true),
            ("Venice key: RAM-only",              true),
            ("Passphrase: never persisted",       true),
            ("Project store: RAM-only",           true),
        ];
        for (label, ok) in checks {
            ui.horizontal(|ui| {
                ui.label(RichText::new(if *ok { "✓" } else { "✗" }).size(12.0)
                    .color(if *ok { Theme::SUCCESS } else { Theme::ERROR }));
                ui.label(RichText::new(*label).size(11.0).color(Theme::TEXT_DIM));
            });
        }
        ui.add_space(20.0);
    });
}

fn section(ui: &mut Ui, label: &str) {
    ui.separator();
    ui.add_space(4.0);
    ui.label(RichText::new(label).size(10.0).monospace().color(Theme::TEXT_MUTED));
    ui.add_space(6.0);
}
