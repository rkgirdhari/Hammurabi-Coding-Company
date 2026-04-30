// AUTARCH Origami-FE — BSM-C v7.0.0
// "Sovereign GUI: egui/eframe. Zero Tauri. Zero JS. Zero Trace."
//
// Native:  origami_fe_lib::run()          ← main.rs calls this
// WASM:    #[wasm_bindgen(start)]         → wasm_main() bootstraps browser canvas
//
// Zero-Trace: all state RAM-resident. Drop wipes session (Article II).
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

pub mod app;
pub mod config;
pub mod ipc;
pub mod state;
pub mod ui;

// ── Native entry ──────────────────────────────────────────────────────────────
#[cfg(not(target_arch = "wasm32"))]
pub fn run() {
    use tracing_subscriber::EnvFilter;
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::from_default_env()
                .add_directive("origami_fe_lib=info".parse().expect("static directive is always valid"))
                .add_directive("autarch_ide=info".parse().expect("static directive is always valid"))
                .add_directive("ramgenie=info".parse().expect("static directive is always valid")),
        )
        .with_target(false)
        .init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("AUTARCH Sovereign IDE  v7.0.0")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "AUTARCH IDE",
        options,
        Box::new(|cc| Box::new(app::IdeApp::new(cc))),
    )
    .expect("eframe::run_native failed");
}

// ── WASM entry ────────────────────────────────────────────────────────────────
// wasm_bindgen(start) is called automatically by the browser after the WASM
// module is instantiated from index.html's `import init` call.
// Renders the IDE into <canvas id="autarch-canvas">.
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn wasm_main() {
    // Forward Rust panics to the browser console.
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        eframe::WebRunner::new()
            .start(
                "autarch-canvas",
                web_options,
                Box::new(|cc| Box::new(app::IdeApp::new(cc))),
            )
            .await
            .expect("WebRunner::start failed");
    });
}
