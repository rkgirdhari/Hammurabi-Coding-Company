// BSM-C Marker: eduba.auditor
// Namespace: eduba-library
// Stage: L1→L2
// AUTARCH Sovereign — Eduba Librarian Auditor (BSM-C v7.0.0)

use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use tree_sitter::{Language, Parser, Tree};

#[derive(Debug, thiserror::Error)]
pub enum AuditorError {
    #[error("failed to initialize Rust parser")]
    ParserInitialization,
    #[error("failed to parse source code")]
    ParseFailed,
}

/// Strongly typed audit report DTO sent to the frontend bridge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub record_id: String,
    pub sha3_256_hash: String,
    pub merkle_root: String,
    pub is_verified: bool,
}

/// Tree-sitter AST slice view DTO for frontend inspection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AstNodeView {
    pub file_id: String,
    pub node_kind: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub source_excerpt: String,
}

#[derive(Debug)]
pub struct ParsedAudit {
    pub tree: Tree,
    pub sha3_256_hash: String,
    pub is_verified: bool,
}

/// Librarian Code Auditor entry point for local verification flows.
pub struct LibrarianAuditor {
    parser: Parser,
    language: Language,
}

impl LibrarianAuditor {
    /// Create a new auditor instance.
    pub fn new() -> Result<Self, AuditorError> {
        let mut parser = Parser::new();
        let language: Language = tree_sitter_rust::LANGUAGE.into();
        parser
            .set_language(&language)
            .map_err(|_| AuditorError::ParserInitialization)?;

        Ok(Self { parser, language })
    }

    /// Parse Rust source into a tree-sitter AST and generate a SHA-3-256 digest.
    pub fn parse_file(&mut self, source_code: &str) -> Result<ParsedAudit, AuditorError> {
        let tree = self
            .parser
            .parse(source_code, None)
            .ok_or(AuditorError::ParseFailed)?;

        let mut hasher = Sha3_256::new();
        hasher.update(source_code.as_bytes());
        let digest = hasher.finalize();
        let sha3_256_hash = digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();

        Ok(ParsedAudit {
            is_verified: !tree.root_node().has_error(),
            tree,
            sha3_256_hash,
        })
    }

    /// Return the currently loaded grammar marker.
    pub fn language(&self) -> Language {
        self.language.clone()
    }
}
