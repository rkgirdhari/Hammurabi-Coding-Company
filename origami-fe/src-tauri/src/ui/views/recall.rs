// AUTARCH Origami-FE — RAMemory Recall View
// BSM-C v7.0.0: memory.recall() — query RAM-resident code patterns.
// TARGET 3 UI: SemanticVault replaces WASM stub; vault queried directly in-process.
use egui::{RichText, ScrollArea, Ui};
use crate::app::{IdeApp, RecallEntry};
use crate::config::theme::Theme;

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ui.add_space(12.0);
    ui.label(RichText::new("⊞ RAMemory — Code Pattern Recall")
        .size(18.0).strong().color(Theme::TEXT));
    ui.label(RichText::new("memory.recall() — sovereign pattern library (RAM-only, Article II)")
        .size(11.0).color(Theme::TEXT_MUTED));
    ui.add_space(4.0);

    // Vault stats chip
    let vault_len = app.semantic_vault.len();
    ui.horizontal(|ui| {
        egui::Frame::none()
            .fill(Theme::PRIMARY_DIM)
            .rounding(3.0)
            .inner_margin(egui::Margin::symmetric(8.0, 3.0))
            .show(ui, |ui| {
                ui.label(RichText::new(format!("{vault_len} pattern(s) in vault"))
                    .size(10.0).monospace().color(Theme::PRIMARY));
            });
    });
    ui.add_space(12.0);

    // Search bar
    ui.horizontal(|ui| {
        ui.label(RichText::new("Query:").size(12.0).color(Theme::TEXT_DIM));
        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.recall_query)
                .desired_width(ui.available_width() - 100.0)
                .font(egui::FontId::monospace(12.0))
                .hint_text("krypt-db, genesis, axum, nine-gates…")
                .text_color(Theme::TEXT),
        );
        let search_clicked = ui.button(RichText::new("Recall").color(Theme::PRIMARY)).clicked();
        if search_clicked || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
            perform_recall(app);
        }
    });
    ui.add_space(10.0);

    if app.recall_results.is_empty() {
        if app.recall_query.is_empty() {
            ui.label(RichText::new("Enter a query to search the sovereign code vault.")
                .size(12.0).color(Theme::TEXT_MUTED));
        } else {
            ui.label(RichText::new(format!(
                "No patterns found for '{}'.", app.recall_query))
                .size(12.0).color(Theme::TEXT_MUTED));
        }
        return;
    }

    // Result count
    ui.label(RichText::new(format!("{} result(s)", app.recall_results.len()))
        .size(10.0).color(Theme::TEXT_MUTED).monospace());
    ui.add_space(6.0);

    ScrollArea::vertical().show(ui, |ui| {
        for entry in &app.recall_results {
            recall_card(ui, entry);
        }
    });
}

// ── Recall dispatch ───────────────────────────────────────────────────────────

fn perform_recall(app: &mut IdeApp) {
    // ── Native: query ramgenie RAMemory (curated pattern library) then vault ──
    #[cfg(not(target_arch = "wasm32"))]
    {
        use ramgenie::RAMemory;
        let mem = RAMemory::new();
        let mut results: Vec<RecallEntry> = mem.recall(&app.recall_query)
            .into_iter()
            .map(|p| RecallEntry {
                id:          p.id.clone(),
                description: p.description.clone(),
                namespace:   p.namespace.clone(),
                tags:        p.tags.clone(),
                preview:     p.template.lines().take(5)
                              .collect::<Vec<_>>().join("\n"),
            })
            .collect();

        // Collect vault entries first (drops the borrow on semantic_vault).
        let vault_entries: Vec<RecallEntry> = app.semantic_vault
            .recall(&app.recall_query)
            .into_iter()
            .map(|e| RecallEntry {
                id:          e.id.clone(),
                description: e.description.clone(),
                namespace:   e.namespace.clone(),
                tags:        e.tags.clone(),
                preview:     e.content.lines().take(5).collect::<Vec<_>>().join("\n"),
            })
            .collect();

        // Deduplicate by id — owned HashSet avoids borrow conflict with results.
        let existing_ids: std::collections::HashSet<String> =
            results.iter().map(|r| r.id.clone()).collect();
        for entry in vault_entries {
            if !existing_ids.contains(&entry.id) {
                results.push(entry);
            }
        }

        app.recall_results = results;
    }

    // ── WASM: query SemanticVault directly (in-process RAM, no HTTP required) ─
    #[cfg(target_arch = "wasm32")]
    {
        // Collect into owned RecallEntry vec before assigning (drops the SemanticVault borrow).
        let entries: Vec<RecallEntry> = app.semantic_vault
            .recall(&app.recall_query)
            .into_iter()
            .map(|e| RecallEntry {
                id:          e.id.clone(),
                description: e.description.clone(),
                namespace:   e.namespace.clone(),
                tags:        e.tags.clone(),
                preview:     e.content.lines().take(5).collect::<Vec<_>>().join("\n"),
            })
            .collect();
        app.recall_results = entries;
    }
}

// ── Recall card ───────────────────────────────────────────────────────────────

fn recall_card(ui: &mut Ui, entry: &RecallEntry) {
    egui::Frame::none()
        .fill(Theme::BG_SURFACE)
        .stroke(egui::Stroke::new(1.0, Theme::BORDER))
        .rounding(6.0)
        .inner_margin(egui::Margin::symmetric(14.0, 10.0))
        .show(ui, |ui| {
            // Id + namespace header
            ui.horizontal(|ui| {
                ui.label(RichText::new(&entry.id[..16.min(entry.id.len())])
                    .size(10.0).monospace().color(Theme::TEXT_MUTED));
                ui.label(RichText::new("…").size(10.0).color(Theme::TEXT_MUTED));
                ui.label(RichText::new(format!("  ns:{}", entry.namespace))
                    .size(10.0).monospace().color(Theme::PRIMARY));
            });

            // Description
            ui.label(RichText::new(&entry.description).size(12.0).strong().color(Theme::TEXT));
            ui.add_space(4.0);

            // Tag badges (Hammurabi palette)
            ui.horizontal_wrapped(|ui| {
                for tag in &entry.tags {
                    egui::Frame::none()
                        .fill(Theme::PRIMARY_DIM)
                        .rounding(3.0)
                        .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(tag).size(10.0)
                                .monospace().color(Theme::PRIMARY));
                        });
                    ui.add_space(2.0);
                }
            });

            // Code preview (collapsible)
            if !entry.preview.is_empty() {
                ui.add_space(4.0);
                egui::CollapsingHeader::new(
                    RichText::new("Code preview").size(11.0).color(Theme::TEXT_DIM))
                    .id_source(format!("recall_preview_{}", entry.id))
                    .show(ui, |ui| {
                        egui::Frame::none()
                            .fill(Theme::BG_RAISED)
                            .rounding(4.0)
                            .inner_margin(egui::Margin::same(8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(&entry.preview)
                                    .font(egui::FontId::monospace(11.0))
                                    .color(Theme::CODE_STR));
                            });
                    });
            }
        });
    ui.add_space(6.0);
}
