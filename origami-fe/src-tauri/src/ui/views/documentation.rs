// AUTARCH Origami-FE — Documentation View
use egui::{RichText, ScrollArea, Ui};
use crate::app::IdeApp;
use crate::config::theme::Theme;

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(12.0);
        ui.label(RichText::new("☰ Documentation").size(18.0).strong().color(Theme::TEXT));
        ui.add_space(12.0);

        // ── Live session telemetry ────────────────────────────────────────────
        live_session_section(ui, app);

        doc_section(ui, "AUTARCH Sovereign IDE — BSM-C v7.0.0", &[
            ("Stack", "Origami-FE (egui/WASM) + Accordion-BE (Axum) + RamGenie (NLP) +\nGenesis Engine (ML-DSA-65) + AI Highway (5-level) + BSM-C + Krypt.db"),
            ("No JS", "Zero JavaScript. Zero Node.js. Zero Tauri. Zero Supabase.\nPure Rust GUI (egui/eframe) compiles to native binary and WASM."),
            ("Zero-Trace", "Article II: all session state is RAM-only. No telemetry. No cloud."),
        ]);

        doc_section(ui, "Pipeline — L0 → L4", &[
            ("L0 Intent",   "Raw NLP text → ramgenie.intent.parse()"),
            ("L1 Schema",   "Structured .autarch.yaml → bsm_c.crystallize()"),
            ("L2 Crystal",  "BSM-C marker sequence → forge.compile()"),
            ("L3 Workspace","Sovereign Rust workspace → crucible.validate() (Nine Gates)"),
            ("L4 Artifact", "Signed binary → genesis.sign() (ML-DSA-65 + SHA-3 + Merkle)"),
        ]);

        doc_section(ui, "Key Subsystems", &[
            ("RamGenie",     "NLP intent parser. Heuristic (offline) or Venice AI-assisted.\n memory.recall() pulls patterns from RAM to enrich L1 schema."),
            ("BSM-C Crystal","Crystallise L1 schema into marker notation. bsm_c.crystallize()."),
            ("Forge",        "Compile crystal markers to Rust Cargo workspace. forge.compile().\nTemplates Cargo.toml, src/lib.rs, src/main.rs, middleware, entities."),
            ("Krypt.db",     "AES-256-GCM encrypted SQLite (Argon2id KDF). RAM-key. Article II."),
            ("AI Highway",   "Five-level packet router: TollGate → LanePool → LoadBalancer.\nSovereignty score enforced at every step. No banned namespaces."),
            ("Genesis",      "ML-DSA-65 + SHA-3-256 + rs_merkle Merkle log. Article IX sealing."),
        ]);

        doc_section(ui, "Build Guide", &[
            ("Native", "cargo build -p origami-fe --release\n./target/release/autarch-ide-gui"),
            ("WASM",   "rustup target add wasm32-unknown-unknown\ncargo build -p origami-fe --target wasm32-unknown-unknown --release\n# serve with any static HTTP server"),
            ("CLI",    "cargo run -p autarch-ide -- --dev build \"your intent here\" --write"),
        ]);
        ui.add_space(20.0);
    });
}

/// Live telemetry block — populated from IdeApp state after each pipeline run.
fn live_session_section(ui: &mut Ui, app: &IdeApp) {
    ui.separator();
    ui.add_space(6.0);
    ui.label(RichText::new("LIVE SESSION STATE").size(13.0).strong().color(Theme::PRIMARY));
    ui.add_space(6.0);

    let sov_color = if app.sovereignty_score >= 100.0 { Theme::SUCCESS }
        else if app.sovereignty_score >= 80.0         { Theme::WARNING }
        else                                           { Theme::ERROR };

    let zt_str = if app.zero_trace { "YES — Article II active" } else { "NO — trace detected" };
    let zt_color = if app.zero_trace { Theme::SUCCESS } else { Theme::ERROR };

    let gates_passed = app.gate_results.iter().filter(|g| g.passed).count();
    let gates_total  = app.gate_results.len();
    let gates_str = if gates_total == 0 {
        "No crucible run yet".to_string()
    } else {
        format!("{gates_passed} / {gates_total} passed")
    };
    let gates_color = if gates_passed == gates_total && gates_total > 0 {
        Theme::SUCCESS
    } else if gates_total == 0 {
        Theme::TEXT_MUTED
    } else {
        Theme::ERROR
    };

    let level_str = app.detected_level.as_deref().unwrap_or("—");
    let mode_str  = if app.dev_mode { "Dev (no signing)" } else { "Production" };

    // Sovereignty score row
    ui.horizontal_top(|ui| {
        ui.allocate_ui(egui::vec2(160.0, 0.0), |ui| {
            ui.label(RichText::new("Sovereignty Score").size(11.0).strong().color(Theme::TEXT_DIM));
        });
        ui.label(RichText::new(format!("{:.0}%", app.sovereignty_score))
            .size(11.0).color(sov_color));
    });
    ui.add_space(4.0);

    // Zero-Trace row
    ui.horizontal_top(|ui| {
        ui.allocate_ui(egui::vec2(160.0, 0.0), |ui| {
            ui.label(RichText::new("Zero-Trace").size(11.0).strong().color(Theme::TEXT_DIM));
        });
        ui.label(RichText::new(zt_str).size(11.0).color(zt_color));
    });
    ui.add_space(4.0);

    // Nine Gates row
    ui.horizontal_top(|ui| {
        ui.allocate_ui(egui::vec2(160.0, 0.0), |ui| {
            ui.label(RichText::new("Nine Gates").size(11.0).strong().color(Theme::TEXT_DIM));
        });
        ui.label(RichText::new(&gates_str).size(11.0).color(gates_color));
    });
    ui.add_space(4.0);

    // AI Highway counters row
    ui.horizontal_top(|ui| {
        ui.allocate_ui(egui::vec2(160.0, 0.0), |ui| {
            ui.label(RichText::new("AI Highway").size(11.0).strong().color(Theme::TEXT_DIM));
        });
        ui.label(RichText::new(format!(
            "{} pkts routed  |  {} elevated  |  {} rejected",
            app.highway_packets_routed, app.highway_elevated, app.highway_rejected,
        )).size(11.0).color(Theme::TEXT));
    });
    ui.add_space(4.0);

    // Detected level row
    ui.horizontal_top(|ui| {
        ui.allocate_ui(egui::vec2(160.0, 0.0), |ui| {
            ui.label(RichText::new("Detected Level").size(11.0).strong().color(Theme::TEXT_DIM));
        });
        ui.label(RichText::new(level_str).size(11.0).color(Theme::TEXT));
    });
    ui.add_space(4.0);

    // Crystal markers + mode row
    ui.horizontal_top(|ui| {
        ui.allocate_ui(egui::vec2(160.0, 0.0), |ui| {
            ui.label(RichText::new("Crystal Markers").size(11.0).strong().color(Theme::TEXT_DIM));
        });
        ui.label(RichText::new(format!("{}  (mode: {mode_str})", app.crystal_markers.len()))
            .size(11.0).color(Theme::TEXT));
    });
    ui.add_space(6.0);
}

fn doc_section(ui: &mut Ui, title: &str, entries: &[(&str, &str)]) {
    ui.separator();
    ui.add_space(6.0);
    ui.label(RichText::new(title).size(13.0).strong().color(Theme::PRIMARY));
    ui.add_space(6.0);
    for (key, val) in entries {
        ui.horizontal_top(|ui| {
            ui.allocate_ui(egui::vec2(140.0, 0.0), |ui| {
                ui.label(RichText::new(*key).size(11.0).strong().color(Theme::TEXT_DIM));
            });
            ui.label(RichText::new(*val).size(11.0).color(Theme::TEXT));
        });
        ui.add_space(4.0);
    }
    ui.add_space(6.0);
}
