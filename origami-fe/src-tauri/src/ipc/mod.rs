// AUTARCH Origami-FE — IPC layer (Zero Tauri)
// BSM-C v7.0.0: channel-based pipeline dispatch, no Tauri commands.
//
// Native:  dispatch_pipeline() spawns std::thread → IdePipeline runs in-process.
// WASM:    dispatch_pipeline() POSTs to accordion-be /api/generator/build.
pub mod commands;
pub mod listeners;

// Re-export types used across crate. dispatch_pipeline is cfg-gated in commands.rs.
pub use commands::{PipelineRequest, PipelineResponse};
pub use listeners::AccordionEvent;
