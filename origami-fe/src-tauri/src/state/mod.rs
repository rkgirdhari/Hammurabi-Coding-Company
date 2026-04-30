// AUTARCH Origami-FE — State (Zero Tauri)
// BSM-C v7.0.0: all state is RAM-resident, no disk writes (Article II).
pub mod app_actor;
pub mod project_store;
pub mod toast_system;

pub use app_actor::{AppActor, View};
pub use project_store::{ProjectMetadata, ProjectStore};
pub use toast_system::{Toast, ToastKind, ToastSystem};
