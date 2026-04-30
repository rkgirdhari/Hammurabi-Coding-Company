// BSM-CODE: components.craft() — sovereign egui widget scaffolder
// Generates Rust/egui component code from a structured spec.
// Zero-Trace: all state RAM-resident (Article II). No disk write without explicit export.

use egui::{Color32, ComboBox, RichText, ScrollArea, Ui};
use crate::app::{CrafterField, FieldType, IdeApp};
use crate::config::theme::Theme;
use crate::state::View;

const FIELD_TYPES: &[&str] = &[
    "String",
    "bool",
    "f32",
    "f64",
    "u64",
    "usize",
    "Vec<String>",
    "Option<String>",
];

pub fn show(ui: &mut Ui, app: &mut IdeApp) {
    ui.add_space(12.0);
    ui.label(
        RichText::new("◈  Component Crafter — Sovereign egui Widget Forge")
            .size(18.0)
            .strong()
            .color(Theme::TEXT),
    );
    ui.label(
        RichText::new(
            "Design a struct spec → generate Rust/egui widget code → send to pipeline",
        )
        .size(11.0)
        .color(Theme::TEXT_MUTED),
    );
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);

    ui.columns(2, |cols| {
        spec_panel(&mut cols[0], app);
        preview_panel(&mut cols[1], app);
    });
}

// ── Left column: spec form ────────────────────────────────────────────────────

fn spec_panel(ui: &mut Ui, app: &mut IdeApp) {
    ScrollArea::vertical()
        .id_source("crafter_spec")
        .show(ui, |ui| {
            // ── Component name ────────────────────────────────────────────────
            section_label(ui, "COMPONENT NAME");
            ui.add(
                egui::TextEdit::singleline(&mut app.crafter_name)
                    .desired_width(f32::INFINITY)
                    .hint_text("e.g. TaskCard, MetricTile, AgentStatus")
                    .font(egui::FontId::monospace(12.0))
                    .text_color(Theme::TEXT),
            );

            // Live pascal/snake name preview
            if !app.crafter_name.trim().is_empty() {
                let pascal = pascal_case(app.crafter_name.trim());
                let snake  = snake_case(&pascal);
                ui.add_space(3.0);
                ui.label(
                    RichText::new(format!("struct {pascal}  ·  {snake}.rs"))
                        .size(10.0)
                        .monospace()
                        .color(Theme::PRIMARY),
                );
            }
            ui.add_space(12.0);

            // ── Fields ────────────────────────────────────────────────────────
            section_label(ui, "FIELDS");
            ui.add_space(4.0);

            let mut remove_idx: Option<usize> = None;
            for (i, field) in app.crafter_fields.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut field.name)
                            .desired_width(120.0)
                            .hint_text("field_name")
                            .font(egui::FontId::monospace(11.0))
                            .text_color(Theme::TEXT),
                    );

                    let current = field.ty.as_rust();
                    ComboBox::from_id_source(format!("field_type_{i}"))
                        .selected_text(
                            RichText::new(current)
                                .size(11.0)
                                .monospace()
                                .color(type_color(&field.ty)),
                        )
                        .width(120.0)
                        .show_ui(ui, |ui| {
                            for t in FIELD_TYPES {
                                let selected = *t == current;
                                if ui
                                    .selectable_label(
                                        selected,
                                        RichText::new(*t)
                                            .size(11.0)
                                            .monospace()
                                            .color(type_color(&FieldType::from_str(t))),
                                    )
                                    .clicked()
                                {
                                    field.ty = FieldType::from_str(t);
                                }
                            }
                        });

                    if ui
                        .small_button(RichText::new("✕").color(Theme::ERROR))
                        .clicked()
                    {
                        remove_idx = Some(i);
                    }
                });
            }
            if let Some(i) = remove_idx {
                app.crafter_fields.remove(i);
            }

            ui.add_space(4.0);
            if ui
                .button(RichText::new("+ Add Field").size(11.0).color(Theme::PRIMARY))
                .clicked()
            {
                app.crafter_fields.push(CrafterField {
                    name: String::new(),
                    ty:   FieldType::Str,
                });
            }
            ui.add_space(12.0);

            // ── Derives ───────────────────────────────────────────────────────
            section_label(ui, "DERIVES");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.checkbox(
                    &mut app.crafter_derive_clone,
                    RichText::new("Clone").size(11.0),
                );
                ui.checkbox(
                    &mut app.crafter_derive_debug,
                    RichText::new("Debug").size(11.0),
                );
                ui.checkbox(
                    &mut app.crafter_derive_default,
                    RichText::new("Default").size(11.0),
                );
            });
            ui.checkbox(
                &mut app.crafter_derive_serde,
                RichText::new("Serialize / Deserialize  (serde)").size(11.0),
            );
            ui.add_space(12.0);

            // ── Methods ───────────────────────────────────────────────────────
            section_label(ui, "GENERATED METHODS");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.checkbox(
                    &mut app.crafter_fn_new,
                    RichText::new("new()").size(11.0).monospace(),
                );
                ui.checkbox(
                    &mut app.crafter_fn_update,
                    RichText::new("update()").size(11.0).monospace(),
                );
                ui.checkbox(
                    &mut app.crafter_fn_clear,
                    RichText::new("clear()").size(11.0).monospace(),
                );
            });
            ui.add_space(16.0);

            // ── Craft button ──────────────────────────────────────────────────
            let name_ok = !app.crafter_name.trim().is_empty();
            let label = if name_ok {
                format!("◈  Craft  {}", pascal_case(app.crafter_name.trim()))
            } else {
                "◈  Craft Component".to_string()
            };
            ui.add_enabled_ui(name_ok, |ui| {
                let btn = ui.add_sized(
                    [ui.available_width(), 36.0],
                    egui::Button::new(
                        RichText::new(&label)
                            .size(14.0)
                            .strong()
                            .color(if name_ok { Theme::BG_BASE } else { Theme::TEXT_MUTED }),
                    )
                    .fill(if name_ok { Theme::SUCCESS } else { Theme::BG_RAISED }),
                );
                if btn.clicked() {
                    let output = generate_component(app);
                    let n = output.len();
                    app.crafter_output = output;
                    app.crafter_fold   = vec![false; n];
                }
            });

            if !name_ok {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Enter a component name to enable crafting.")
                        .size(10.0)
                        .color(Theme::TEXT_MUTED)
                        .italics(),
                );
            }

            // ── Send to Pipeline ──────────────────────────────────────────────
            if !app.crafter_output.is_empty() {
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
                section_label(ui, "PIPELINE");

                let send_btn = ui.add_sized(
                    [ui.available_width(), 30.0],
                    egui::Button::new(
                        RichText::new("⚡  Send Spec to Build Pipeline")
                            .size(12.0)
                            .color(Theme::BG_BASE),
                    )
                    .fill(Theme::PRIMARY),
                );
                if send_btn.clicked() {
                    app.intent_buf = build_pipeline_intent(app);
                    app.actor.navigate(View::ProjectBuilder);
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Populates the Build intent with this component spec → L0 pipeline",
                    )
                    .size(10.0)
                    .color(Theme::TEXT_MUTED),
                );
            }
        });
}

// ── Right column: code preview ────────────────────────────────────────────────

fn preview_panel(ui: &mut Ui, app: &mut IdeApp) {
    section_label(ui, "GENERATED CODE  (Rust/egui — Zero-Trace Preview)");
    ui.add_space(6.0);

    if app.crafter_output.is_empty() {
        egui::Frame::none()
            .fill(Theme::BG_RAISED)
            .stroke(egui::Stroke::new(1.0, Theme::BORDER))
            .rounding(4.0)
            .inner_margin(egui::Margin::same(16.0))
            .show(ui, |ui| {
                ui.set_min_height(200.0);
                ui.centered_and_justified(|ui| {
                    ui.label(
                        RichText::new(
                            "Fill the spec form\nand click  ◈ Craft\nto generate code here.",
                        )
                        .size(12.0)
                        .color(Theme::TEXT_MUTED),
                    );
                });
            });
        return;
    }

    crate::ui::components::editor_widget::show(
        ui,
        &app.crafter_output,
        &mut app.crafter_fold,
    );
}

// ── Code generator ────────────────────────────────────────────────────────────

fn generate_component(app: &IdeApp) -> Vec<(String, String)> {
    let pascal = pascal_case(app.crafter_name.trim());
    let snake  = snake_case(&pascal);

    vec![
        (
            format!("components/{snake}.rs"),
            gen_widget_file(&pascal, app),
        ),
        (
            "components/mod.rs".to_string(),
            format!("pub mod {snake};\npub use {snake}::*;\n"),
        ),
    ]
}

fn gen_widget_file(name: &str, app: &IdeApp) -> String {
    let mut out = String::with_capacity(512);

    out.push_str(&format!(
        "// BSM-CODE: components.craft() — {name} sovereign egui widget\n"
    ));
    out.push_str("// Zero-Trace: all state RAM-resident (Article II).\n\n");
    out.push_str("use egui::{RichText, Ui};\n\n");

    // #[derive(...)]
    let mut derives: Vec<&str> = Vec::new();
    if app.crafter_derive_debug   { derives.push("Debug"); }
    if app.crafter_derive_clone   { derives.push("Clone"); }
    if app.crafter_derive_default { derives.push("Default"); }
    if app.crafter_derive_serde {
        derives.push("serde::Serialize");
        derives.push("serde::Deserialize");
    }
    if !derives.is_empty() {
        out.push_str(&format!("#[derive({})]\n", derives.join(", ")));
    }

    // struct
    out.push_str(&format!("pub struct {name} {{\n"));
    for f in &app.crafter_fields {
        let fname = f.name.trim();
        if fname.is_empty() { continue; }
        out.push_str(&format!("    pub {fname}: {},\n", f.ty.as_rust()));
    }
    out.push_str("}\n\n");

    // impl block
    out.push_str(&format!("impl {name} {{\n"));

    if app.crafter_fn_new {
        out.push_str("    pub fn new() -> Self {\n        Self {\n");
        for f in &app.crafter_fields {
            let fname = f.name.trim();
            if fname.is_empty() { continue; }
            out.push_str(&format!("            {fname}: {},\n", f.ty.default_val()));
        }
        out.push_str("        }\n    }\n\n");
    }

    if app.crafter_fn_update {
        out.push_str(
            "    pub fn update(&mut self) {\n        // BSM-CODE: tailor.fit()\n    }\n\n",
        );
    }

    if app.crafter_fn_clear {
        out.push_str(
            "    pub fn clear(&mut self) {\n        *self = Self::new();\n    }\n\n",
        );
    }

    out.push_str("}\n\n");

    // show() function
    out.push_str(&format!(
        "/// Renders `{name}` state into an egui panel.\n\
         pub fn show(ui: &mut Ui, state: &mut {name}) {{\n"
    ));
    out.push_str(&format!(
        "    ui.label(RichText::new(\"{name}\").size(14.0).strong());\n"
    ));
    out.push_str("    ui.add_space(6.0);\n");

    for f in &app.crafter_fields {
        let fname = f.name.trim();
        if fname.is_empty() { continue; }
        let label = fname.replace('_', " ");
        out.push_str(&field_egui_snippet(fname, &label, &f.ty));
    }

    out.push_str("}\n");
    out
}

fn field_egui_snippet(fname: &str, label: &str, ty: &FieldType) -> String {
    match ty {
        FieldType::Str => format!(
            "    ui.label(RichText::new(\"{label}\").size(10.0).color(egui::Color32::GRAY));\n    ui.text_edit_singleline(&mut state.{fname});\n"
        ),
        FieldType::Bool => format!(
            "    ui.checkbox(&mut state.{fname}, \"{label}\");\n"
        ),
        FieldType::F32 => format!(
            "    ui.add(egui::Slider::new(&mut state.{fname}, 0.0_f32..=1.0_f32).text(\"{label}\"));\n"
        ),
        FieldType::F64 => format!(
            "    ui.add(egui::Slider::new(&mut state.{fname}, 0.0_f64..=1.0_f64).text(\"{label}\"));\n"
        ),
        FieldType::U64 => format!(
            "    ui.label(RichText::new(format!(\"{label}: {{}}\", state.{fname})).size(11.0));\n"
        ),
        FieldType::Usize => format!(
            "    ui.add(egui::DragValue::new(&mut state.{fname}).prefix(\"{label}: \"));\n"
        ),
        FieldType::VecStr => format!(
            "    for item in &state.{fname} {{\n        ui.label(item);\n    }}\n"
        ),
        FieldType::OptionStr => format!(
            "    if let Some(ref val) = state.{fname} {{\n        ui.label(val);\n    }}\n"
        ),
    }
}

fn build_pipeline_intent(app: &IdeApp) -> String {
    let pascal = pascal_case(app.crafter_name.trim());

    let fields: Vec<String> = app
        .crafter_fields
        .iter()
        .filter(|f| !f.name.trim().is_empty())
        .map(|f| format!("{}: {}", f.name.trim(), f.ty.as_rust()))
        .collect();

    let field_desc = if fields.is_empty() {
        "no fields".to_string()
    } else {
        fields.join(", ")
    };

    let mut methods = Vec::new();
    if app.crafter_fn_new    { methods.push("new()"); }
    if app.crafter_fn_update { methods.push("update()"); }
    if app.crafter_fn_clear  { methods.push("clear()"); }
    let method_desc = if methods.is_empty() {
        "no extra methods".to_string()
    } else {
        methods.join(", ")
    };

    format!(
        "Create a sovereign Rust egui component named `{pascal}` with the following fields: \
{field_desc}. Methods: {method_desc}. \
Include a `pub fn show(ui: &mut egui::Ui, state: &mut {pascal})` function that \
renders all fields using standard egui widgets. \
Apply Zero-Trace (Article II) — all state RAM-resident, no disk writes. \
Use BSM-C marker components.craft(). \
No external dependencies beyond egui."
    )
}

// ── Naming helpers ────────────────────────────────────────────────────────────

fn pascal_case(s: &str) -> String {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut chars = p.chars();
            match chars.next() {
                None    => String::new(),
                Some(f) => f.to_uppercase().to_string() + chars.as_str(),
            }
        })
        .collect()
}

fn snake_case(pascal: &str) -> String {
    let mut out = String::new();
    for (i, c) in pascal.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

// ── Color helpers ─────────────────────────────────────────────────────────────

fn type_color(ty: &FieldType) -> Color32 {
    match ty {
        FieldType::Bool                   => Theme::WARNING,
        FieldType::F32 | FieldType::F64   => Theme::CODE_NUM,
        FieldType::U64 | FieldType::Usize => Theme::CODE_NUM,
        FieldType::VecStr                 => Theme::INFO,
        FieldType::OptionStr              => Theme::CODE_TYPE,
        FieldType::Str                    => Theme::CODE_STR,
    }
}

fn section_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(9.0)
            .monospace()
            .color(Theme::TEXT_MUTED),
    );
    ui.add_space(2.0);
}
