use crate::bsm_c::{
    ast::CompilationLevel,
    codegen::{ generate, CodegenTarget },
    lexer::Lexer,
    parser::Parser,
    semantic::SemanticAnalyzer,
    validation::NamespaceValidator,
};
use thiserror::Error;
use serde::{ Deserialize, Serialize };

#[derive(Error, Debug)]
pub enum CompilerError {
    #[error("Lex error: {0}")] Lex(#[from] crate::bsm_c::lexer::LexError),
    #[error("Parse error: {0}")] Parse(#[from] crate::bsm_c::parser::ParseError),
    #[error("Semantic error: {0}")] Semantic(#[from] crate::bsm_c::semantic::SemanticError),
    #[error("Codegen error: {0}")] Codegen(#[from] crate::bsm_c::codegen::CodegenError),
    #[error("Venice AI error: {0}")] VeniceAi(String),
    #[error("Unknown namespace: {0}")] InvalidNamespace(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompilerOutput {
    pub source: String,
    pub level: String,
    pub bsm_code_marker: String,
    pub namespace: String,
    pub zero_trace: bool,
}

/// BSM-C Compiler — L0 Intent → L4 Binary pipeline.
pub struct BsmCCompiler {
    namespace_validator: NamespaceValidator,
    target: CodegenTarget,
}

impl BsmCCompiler {
    pub fn new_rust() -> Self {
        Self {
            namespace_validator: NamespaceValidator::with_defaults(),
            target: CodegenTarget::Rust,
        }
    }

    /// Compile BSM-C source text to target language.
    pub fn compile(&mut self, source: &str) -> Result<CompilerOutput, CompilerError> {
        // L0 → L1: Lex
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize()?;

        // L1 → L2: Parse
        let mut parser = Parser::new(tokens);
        let ast = parser.parse()?;

        // L2 → L3: Semantic analysis
        let mut analyzer = SemanticAnalyzer::new();
        analyzer.analyze(&ast)?;

        let namespace = extract_primary_namespace(&ast);
        let namespace_meta = self.namespace_validator
            .get(&namespace)
            .ok_or_else(|| CompilerError::InvalidNamespace(namespace.clone()))?;

        // L3 → L4: Code generation
        let code = generate(&ast, self.target)?;

        let bsm_code_marker = generate_bsm_marker(&namespace, source);

        Ok(CompilerOutput {
            source: code,
            level: format!("{:?}", CompilationLevel::L4Binary),
            bsm_code_marker,
            namespace,
            zero_trace: namespace_meta.zero_trace,
        })
    }
}

fn extract_primary_namespace(nodes: &[crate::bsm_c::ast::BsmNode]) -> String {
    for node in nodes {
        if let crate::bsm_c::ast::BsmNode::Namespace(ns) = node {
            return ns.name.clone();
        }
        if let crate::bsm_c::ast::BsmNode::Intent(intent) = node {
            return intent.namespace.clone();
        }
    }
    "default".to_string()
}

/// Generate a BSM-CODE provenance marker using SHA-3-256 (NIST FIPS 202).
/// SovereigntyPoint 6.13.14 — SHA-3 Attestation (BSM-C v7.0.0: blake3 purged).
/// Even a single-character change in source produces a completely different marker.
fn generate_bsm_marker(namespace: &str, source: &str) -> String {
    use sha3::{Sha3_256, Digest};
    let mut hasher = Sha3_256::new();
    hasher.update(source.as_bytes());
    let hash = hasher.finalize();
    let hex = hex::encode(hash);
    format!("BSM-CODE:{namespace}:{}", &hex[..16])
}
