// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    origami_fe_lib::run()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
