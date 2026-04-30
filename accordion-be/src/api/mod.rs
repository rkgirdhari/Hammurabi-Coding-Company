// AUTARCH Accordion-BE — API modules
// BSM-C v7.0.0

// Existing AUTARCH internal APIs
pub mod auth;
pub mod bsm_c;
pub mod health;
pub mod krypt_db;
pub mod nine_gates;
pub mod origami;

// NLP → Code pipeline endpoint (POST /api/generator/build) — called by WASM origami-fe
pub mod nlp_build;

// Schema-driven entity routing (the Accordion.BE core fold)
pub mod crud;
pub mod generator;
pub mod schema_endpoint;
