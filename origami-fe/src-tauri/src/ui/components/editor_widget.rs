// AUTARCH Origami-FE — Code Editor Widget with BSM-C Folding
// BSM-C v7.0.0: "Folding" = egui CollapsingHeader per generated file.
// Each file section is independently collapsible (accordion-style).
// Syntax tokens are coloured via simple keyword scanning.

use egui::{CollapsingHeader, FontId, RichText, ScrollArea, Ui};
use crate::config::theme::Theme;

/// Render the code-folding editor for all generated workspace files.
pub fn show(ui: &mut Ui, files: &[(String, String)], fold: &mut Vec<bool>) {
    if files.is_empty() {
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new("No generated files yet.\nRun a build from the Build panel.")
                .color(Theme::TEXT_MUTED).size(13.0));
        });
        return;
    }

    // Ensure fold vec is in sync with files.
    if fold.len() != files.len() {
        *fold = vec![false; files.len()];
    }

    ScrollArea::vertical().show(ui, |ui| {
        for (i, (filename, content)) in files.iter().enumerate() {
            let is_open = !fold[i];
            let header = CollapsingHeader::new(
                RichText::new(format!(" {}  {}", file_icon(filename), filename))
                    .monospace().size(12.0).color(Theme::TEXT))
                .default_open(is_open)
                .id_source(format!("fold_{i}"));

            // egui owns CollapsingHeader open/close state via id_source — do NOT write back.
            header.show(ui, |ui| {
                ui.add_space(4.0);
                egui::Frame::none()
                    .fill(Theme::BG_RAISED)
                    .inner_margin(egui::Margin::same(10.0))
                    .rounding(4.0)
                    .show(ui, |ui| {
                        render_code(ui, content);
                    });
                ui.add_space(4.0);
            });
        }
    });
}

/// Pick an icon for a file based on its extension.
fn file_icon(name: &str) -> &'static str {
    if name.ends_with(".rs")   { "⬡" }
    else if name.ends_with(".toml") { "⚙" }
    else if name.ends_with(".bs")   { "◈" }
    else if name.ends_with(".md")   { "☰" }
    else if name.ends_with(".json") { "{ }" }
    else if name.ends_with(".yaml") || name.ends_with(".yml") { "≡" }
    else { "▤" }
}

/// Render colourised Rust/TOML/BSM-C code line-by-line.
fn render_code(ui: &mut Ui, code: &str) {
    let font = FontId::monospace(12.0);
    for line in code.lines() {
        let trimmed = line.trim_start();
        let indent  = line.len() - trimmed.len();
        let spaces  = " ".repeat(indent);

        if trimmed.starts_with("//") || trimmed.starts_with('#') {
            // Comment
            ui.label(RichText::new(format!("{spaces}{trimmed}"))
                .font(font.clone()).color(Theme::CODE_CMT));
        } else if is_keyword_line(trimmed) {
            render_keyword_line(ui, line, &font);
        } else {
            ui.label(RichText::new(line).font(font.clone()).color(Theme::TEXT));
        }
    }
}

const RUST_KW: &[&str] = &[
    "pub", "fn", "use", "mod", "struct", "enum", "impl", "trait",
    "let", "mut", "const", "static", "async", "await", "return",
    "match", "if", "else", "for", "while", "loop", "type", "where",
    "extern", "crate", "self", "super", "unsafe", "dyn", "Box",
];

fn is_keyword_line(s: &str) -> bool {
    RUST_KW.iter().any(|kw| {
        s.starts_with(kw) && s[kw.len()..].starts_with(|c: char| !c.is_alphanumeric() && c != '_')
    })
}

fn render_keyword_line(ui: &mut Ui, line: &str, font: &FontId) {
    // Simple approach: colour leading keyword, rest as normal text.
    let trimmed = line.trim_start();
    for kw in RUST_KW {
        if trimmed.starts_with(kw) {
            let indent  = line.len() - trimmed.len();
            let rest    = &trimmed[kw.len()..];
            ui.horizontal_wrapped(|ui| {
                if indent > 0 {
                    ui.label(RichText::new(" ".repeat(indent))
                        .font(font.clone()).color(Theme::TEXT));
                }
                ui.label(RichText::new(*kw).font(font.clone()).color(Theme::CODE_KW));
                ui.label(RichText::new(rest).font(font.clone()).color(Theme::TEXT));
            });
            return;
        }
    }
    ui.label(RichText::new(line).font(font.clone()).color(Theme::TEXT));
}
