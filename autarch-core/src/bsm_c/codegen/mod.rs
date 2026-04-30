pub mod rust;

use crate::bsm_c::ast::BsmNode;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CodegenError {
    #[error("Unsupported target: {0}")]
    UnsupportedTarget(String),
    #[error("Code generation failed: {0}")]
    GenerationFailed(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodegenTarget {
    Rust,
}

pub fn generate(nodes: &[BsmNode], target: CodegenTarget) -> Result<String, CodegenError> {
    match target {
        CodegenTarget::Rust => rust::generate(nodes),
    }
}
