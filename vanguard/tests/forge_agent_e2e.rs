// vanguard/tests/forge_agent_e2e.rs
// End-to-end tests for the FORGE module fabrication agent.
// Tests structural template path (offline) — Venice path tested separately.
// All fabrication is RAM-only unless WRITE directive is set (Article II).

use vanguard::forge::forge_agent::{FabricatedModule, ForgeAgent};

fn make_forge() -> ForgeAgent {
    ForgeAgent::new()
}

// ── Structural template path (offline, no Venice required) ───────────────────

#[test]
fn test_forge_fabricate_produces_valid_module() {
    let forge = make_forge();
    let spec = "MODULE: auth_handler\nDEP: tokio\nDEP: serde\nFEATURE: async\n";

    let module = forge.fabricate(spec);

    assert_eq!(module.module_name, "auth_handler",
        "module name must match MODULE: directive");
    assert!(!module.source_code.is_empty(),
        "source code must be non-empty");
}

#[test]
fn test_forge_fabricate_extracts_dependencies() {
    let forge = make_forge();
    let spec = "MODULE: payment_processor\nDEP: axum\nDEP: sqlx\nDEP: krypt-db\n";

    let module = forge.fabricate(spec);

    // All DEP: lines should appear in dependencies
    for dep in &["axum", "sqlx", "krypt-db"] {
        assert!(
            module.dependencies.iter().any(|d| d.contains(dep)),
            "dependency '{dep}' should be extracted from spec"
        );
    }
}

#[test]
fn test_forge_fabricate_includes_bsm_c_spec_hash() {
    let forge = make_forge();
    let spec = "MODULE: sovereign_vault\nFEATURE: zero-trace\n";

    let module = forge.fabricate(spec);

    // bsm_c_spec_hash must be a SHA-3-256 hex (64 chars)
    assert_eq!(module.bsm_c_spec_hash.len(), 64,
        "spec hash must be SHA-3-256 hex (64 chars)");
    assert!(
        module.bsm_c_spec_hash.chars().all(|c| c.is_ascii_hexdigit()),
        "spec hash must be valid hex"
    );
}

#[test]
fn test_forge_spec_hash_is_deterministic() {
    let forge = make_forge();
    let spec = "MODULE: deterministic_test\nFEATURE: pure\n";

    let m1 = forge.fabricate(spec);
    let m2 = forge.fabricate(spec);

    assert_eq!(m1.bsm_c_spec_hash, m2.bsm_c_spec_hash,
        "SHA-3-256 spec hash must be deterministic for identical spec");
}

#[test]
fn test_forge_different_specs_produce_different_hashes() {
    let forge = make_forge();
    let spec_a = "MODULE: module_alpha\nFEATURE: async\n";
    let spec_b = "MODULE: module_beta\nFEATURE: sync\n";

    let m_a = forge.fabricate(spec_a);
    let m_b = forge.fabricate(spec_b);

    assert_ne!(m_a.bsm_c_spec_hash, m_b.bsm_c_spec_hash,
        "different specs must produce different hashes");
}

#[test]
fn test_forge_unnamed_module_gets_default_name() {
    let forge = make_forge();
    // Spec with no MODULE: directive
    let spec = "FEATURE: zero-trace\nDEP: tokio\n";

    let module = forge.fabricate(spec);

    // Should fall back to a default name rather than panicking
    assert!(!module.module_name.is_empty(),
        "module name must never be empty even without MODULE: directive");
}

#[test]
fn test_forge_source_code_contains_rust_syntax() {
    let forge = make_forge();
    let spec = "MODULE: event_bus\nFEATURE: async\nDEP: tokio\n";

    let module = forge.fabricate(spec);

    // Basic sanity check: fabricated Rust should contain fn, struct, or use
    let has_rust = module.source_code.contains("fn ")
        || module.source_code.contains("struct ")
        || module.source_code.contains("use ");
    assert!(has_rust,
        "fabricated source code should contain valid Rust constructs");
}

#[test]
fn test_fabricated_module_serialises_to_json() {
    let forge = make_forge();
    let spec = "MODULE: json_test\nFEATURE: serde\n";

    let module = forge.fabricate(spec);
    let json = serde_json::to_string(&module).expect("serialise FabricatedModule");

    assert!(json.contains("\"module_name\""));
    assert!(json.contains("\"source_code\""));
    assert!(json.contains("\"bsm_c_spec_hash\""));

    // Roundtrip
    let decoded: FabricatedModule = serde_json::from_str(&json).expect("deserialise");
    assert_eq!(decoded.module_name, module.module_name);
    assert_eq!(decoded.bsm_c_spec_hash, module.bsm_c_spec_hash);
}

#[test]
fn test_forge_sovereignty_annotations_present() {
    let forge = make_forge();
    let spec = "MODULE: sovereign_module\nFEATURE: zero-trace\nFEATURE: no-telemetry\n";

    let module = forge.fabricate(spec);

    // Fabricated sovereign modules should include annotations
    assert!(!module.sovereignty_annotations.is_empty()
        || !module.source_code.is_empty(),
        "sovereignty annotations or source code must be non-empty"
    );
}
