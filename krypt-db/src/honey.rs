// BSM-C Marker: krypt.honey_encryption()
// Honey-Encryption ensures attackers cannot distinguish between a valid
// decryption of sovereign data and a failed probe yielding synthetic AST output.

use eduba_library::auditor::AstNodeView;
use rand::{rngs::StdRng, Rng, SeedableRng};
use sha3::{Digest, Sha3_256};

/// Active deception engine for Krypt.DB probe deflection.
#[derive(Debug, Default, Clone, Copy)]
pub struct HoneyPot;

impl HoneyPot {
    pub fn new() -> Self {
        Self
    }

    /// Generate a deterministic but plausible tree-sitter AST slice from a probe key.
    pub fn generate_honey_ast(&self, probe_key: &[u8]) -> AstNodeView {
        let mut seed = [0u8; 32];
        let digest = Sha3_256::digest(probe_key);
        seed.copy_from_slice(&digest);

        let mut rng = StdRng::from_seed(seed);
        let node_kind = AST_NODE_KINDS[rng.gen_range(0..AST_NODE_KINDS.len())];
        let prefix = IDENTIFIER_PREFIXES[rng.gen_range(0..IDENTIFIER_PREFIXES.len())];
        let suffix = IDENTIFIER_SUFFIXES[rng.gen_range(0..IDENTIFIER_SUFFIXES.len())];
        let index = rng.gen_range(11..999);
        let identifier = format!("{prefix}_{suffix}_{index}");
        let start_byte = rng.gen_range(0..2048);
        let width = rng.gen_range(48..224);
        let end_byte = start_byte + width;
        let field_name = format!("field_{}", rng.gen_range(1..16));
        let type_name = RUST_TYPES[rng.gen_range(0..RUST_TYPES.len())];
        let source_excerpt = format!(
            "fn {identifier}({field_name}: {type_name}) -> {type_name} {{\n    {field_name}\n}}"
        );

        AstNodeView {
            file_id: format!("honey://ast/{identifier}.rs"),
            node_kind: node_kind.to_string(),
            start_byte,
            end_byte,
            source_excerpt,
        }
    }
}

const AST_NODE_KINDS: &[&str] = &[
    "function_item",
    "impl_item",
    "mod_item",
    "struct_item",
    "let_declaration",
    "source_file",
];

const IDENTIFIER_PREFIXES: &[&str] = &[
    "audit", "vault", "parser", "lance", "memory", "kernel", "bridge", "relay",
];

const IDENTIFIER_SUFFIXES: &[&str] = &[
    "seal", "node", "proof", "cursor", "entry", "fold", "trace", "guard",
];

const RUST_TYPES: &[&str] = &["usize", "String", "bool", "&str", "Vec<u8>", "u64"];

#[cfg(test)]
mod tests {
    use super::HoneyPot;

    #[test]
    fn honey_ast_is_deterministic_for_probe_key() {
        let pot = HoneyPot::new();
        let first = pot.generate_honey_ast(b"invalid-probe");
        let second = pot.generate_honey_ast(b"invalid-probe");

        assert_eq!(first.file_id, second.file_id);
        assert_eq!(first.node_kind, second.node_kind);
        assert_eq!(first.source_excerpt, second.source_excerpt);
    }
}
