#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
// Accordion.BE — BSM-C v7.0.0 Sovereign Full-Stack Backend Engine
// "Accordion.BE is not a database. It is the full-stack bespoke backend engine."
//
// Public API surface for use by autarch-ide pipeline and tests.

pub mod api;
pub mod auth;
pub mod db;
pub mod deploy;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod schema;
pub mod sync;

pub use schema::types::{AutarchSchema, EntityDef, FieldDef, FieldType, SchemaResponse};
pub use auth::{Claims, RBACMatrix};
pub use sync::{CrdtManager, DiscoveryManager};
