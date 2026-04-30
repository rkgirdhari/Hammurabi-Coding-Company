// AUTARCH Origami-FE — Pipeline View (L0→L4 Stage Visualiser)
// BSM-C v7.0.0 | Hammurabi Palette: Gold #FFE81F / Black #000000
// TARGET 1 UI: Forgery alert block — Article IX.1 sovereign seal enforcement.
use egui::{Color32, RichText, ScrollArea, Ui};
use crate::app::IdeApp;
use crate::config::theme::Theme;

/// Hammurabi Gold — sovereign alert accent (Article IX.1).
const GOLD: Color32 = Color32::from_rgb(255, 232, 31);
/// Hammurabi Black — alert background.
const BLACK: Color32 = Color32::from_rgb(0, 0, 0);

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(12.0);
        ui.label(RichText::new("BSM-C Pipeline — L0 → L4").size(18.0).strong().color(Theme::TEXT));
        ui.label(RichText::new("RamGenie → Crystal Engine → Forge → Crucible → Genesis")
            .size(11.0).color(Theme::TEXT_MUTED));
        ui.add_space(16.0);

        // ── TARGET 1: Forgery Alert (Article IX.1) ───────────────────────────
        if app.sig_verified == Some(false) {
            forgery_alert(ui);
            ui.add_space(16.0);
        }

        // ── Stage cards ───────────────────────────────────────────────────────
        let stages: &[(&str, &str, &str, &str)] = &[
            ("L0", "Raw Intent",        "ramgenie.intent.parse()",  "NLP text → structured schema"),
            ("L1", "Schema",            "bsm_c.crystallize()",      "Schema → BSM-C marker sequence"),
            ("L2", "Crystal Markers",   "forge.compile()",          "Markers → Rust workspace spec"),
            ("L3", "Forge Workspace",   "crucible.validate()",      "Nine Gates sovereignty check"),
            ("L4", "Signed Artifact",   "genesis.sign()",           "ML-DSA-65 + SHA-3 Merkle seal"),
        ];

        for (i, (level, name, marker, desc)) in stages.iter().enumerate() {
            let done   = !app.pipeline_running
                && app.pipeline_stage >= i
                && app.sovereignty_score > 0.0;
            let active = app.pipeline_running && app.pipeline_stage == i;
            let (bg, border, fg) = if done {
                (Theme::BG_SURFACE, Theme::SUCCESS, Theme::SUCCESS)
            } else if active {
                (Theme::PRIMARY_DIM, Theme::PRIMARY, Theme::PRIMARY)
            } else {
                (Theme::BG_SURFACE, Theme::BORDER, Theme::TEXT_MUTED)
            };

            egui::Frame::none()
                .fill(bg)
                .stroke(egui::Stroke::new(1.0, border))
                .rounding(6.0)
                .inner_margin(egui::Margin::symmetric(16.0, 12.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // Stage badge
                        egui::Frame::none()
                            .fill(if done || active { Theme::PRIMARY } else { Theme::BG_RAISED })
                            .rounding(4.0)
                            .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(*level).size(14.0)
                                    .strong().monospace()
                                    .color(if done || active { Theme::BG_BASE } else { Theme::TEXT_MUTED }));
                            });
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(*name).size(14.0).strong().color(fg));
                                let icon = if done { "✓" } else if active { "⟳" } else { "○" };
                                ui.label(RichText::new(icon).size(14.0).color(fg));
                            });
                            ui.label(RichText::new(*marker).size(11.0)
                                .monospace().color(Theme::CODE_TYPE));
                            ui.label(RichText::new(*desc).size(11.0).color(Theme::TEXT_MUTED));
                        });
                    });
                });

            if i < stages.len() - 1 {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("│").size(14.0).color(Theme::BORDER));
                });
            }
        }

        // ── Signing status banner (verified path) ─────────────────────────────
        if app.sig_verified == Some(true) {
            ui.add_space(12.0);
            egui::Frame::none()
                .fill(Color32::from_rgb(10, 40, 18))
                .stroke(egui::Stroke::new(1.0, Theme::SUCCESS))
                .rounding(6.0)
                .inner_margin(egui::Margin::symmetric(16.0, 10.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("⚖️  SOVEREIGN SEAL VERIFIED")
                            .size(13.0).strong().monospace().color(Theme::SUCCESS));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new("ML-DSA-65  ·  NIST FIPS 204")
                                .size(10.0).monospace().color(Theme::TEXT_MUTED));
                        });
                    });
                    ui.label(RichText::new("Article IX.1 — Genesis seal intact. Deployment authorised.")
                        .size(11.0).color(Theme::TEXT_DIM));
                });
        }

        // ── Crystal markers from last run ─────────────────────────────────────
        if !app.crystal_markers.is_empty() {
            ui.add_space(16.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(RichText::new("LAST RUN — L2 CRYSTAL MARKERS").size(10.0)
                .monospace().color(Theme::TEXT_MUTED));
            ui.add_space(6.0);
            for m in &app.crystal_markers {
                ui.label(RichText::new(format!("  ◈  {m}"))
                    .size(11.0).monospace().color(Theme::CODE_KW));
            }
        }

        // ── Always-active subsystems ──────────────────────────────────────────
        ui.add_space(16.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(RichText::new("ALWAYS ACTIVE").size(10.0).monospace().color(Theme::TEXT_MUTED));
        ui.add_space(6.0);
        for (marker, desc) in &[
            ("monitor.zero_trace()",  "Zero-Trace enforcement (Article II)"),
            ("memory.recall()",       "RAMemory code pattern recall"),
            ("tailor.fit()",          "Developer workflow bespoke adjustment"),
            ("snowflake.generate()",  "Unique provenance marker injection"),
        ] {
            ui.horizontal(|ui| {
                ui.label(RichText::new(*marker).size(11.0)
                    .monospace().color(Theme::PRIMARY));
                ui.label(RichText::new(*desc).size(11.0).color(Theme::TEXT_DIM));
            });
        }

        ui.add_space(20.0);
    });
}

// ── Forgery Alert ─────────────────────────────────────────────────────────────

/// Full-width Hammurabi Gold / Black forgery alert banner.
///
/// Rendered when `app.sig_verified == Some(false)` — ML-DSA-65 signature
/// verification failed. Deployment is locked per Article IX.1.
fn forgery_alert(ui: &mut Ui) {
    egui::Frame::none()
        .fill(BLACK)
        .stroke(egui::Stroke::new(2.0, GOLD))
        .rounding(6.0)
        .inner_margin(egui::Margin::symmetric(20.0, 16.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());

            // Header row
            ui.horizontal(|ui| {
                ui.label(RichText::new("⚖️  ACCESS DENIED — SOVEREIGN KEYS MISSING")
                    .size(16.0).strong().monospace().color(GOLD));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Article IX.1 VIOLATION")
                        .size(10.0).monospace()
                        .color(Color32::from_rgb(200, 160, 10)));
                });
            });
            ui.add_space(8.0);

            // Divider
            let rect = ui.available_rect_before_wrap();
            ui.painter().line_segment(
                [
                    egui::pos2(rect.left(), rect.top()),
                    egui::pos2(rect.right(), rect.top()),
                ],
                egui::Stroke::new(1.0, Color32::from_rgb(80, 60, 0)),
            );
            ui.add_space(8.0);

            // Body
            ui.label(RichText::new(
                "ML-DSA-65 signature verification FAILED — FORGERY or key mismatch detected.")
                .size(12.0).color(Color32::WHITE));
            ui.add_space(4.0);
            ui.label(RichText::new(
                "The artifact's sovereign seal does not match the stored public key.")
                .size(11.0).color(Color32::from_rgb(200, 200, 200)));
            ui.add_space(10.0);

            // Action line
            ui.horizontal(|ui| {
                ui.label(RichText::new("REQUIRED:").size(11.0).strong().color(GOLD).monospace());
                ui.label(RichText::new(
                    "Re-sign with a valid SovereignIdentity or quarantine this artifact.")
                    .size(11.0).color(Color32::from_rgb(200, 200, 200)));
            });
            ui.add_space(4.0);
            ui.label(RichText::new(
                "Deployment is locked until a valid ML-DSA-65 seal is confirmed (NIST FIPS 204).")
                .size(10.0).monospace().color(Color32::from_rgb(160, 120, 0)));
        });
}
