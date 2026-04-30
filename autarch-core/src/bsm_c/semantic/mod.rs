use crate::bsm_c::ast::BsmNode;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SemanticError {
    #[error("Namespace '{0}' not found in registry")]
    UnknownNamespace(String),
    #[error("Duplicate namespace declaration: '{0}'")]
    DuplicateNamespace(String),
    #[error("Intent '{0}' references undefined namespace '{1}'")]
    IntentNamespaceMismatch(String, String),
    #[error("Zero-trace violation in namespace '{0}'")]
    ZeroTraceViolation(String),
}

pub struct SemanticAnalyzer {
    declared_namespaces: std::collections::HashSet<String>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        Self {
            declared_namespaces: std::collections::HashSet::new(),
        }
    }

    pub fn analyze(&mut self, nodes: &[BsmNode]) -> Result<(), SemanticError> {
        // First pass: collect namespace declarations
        for node in nodes {
            if let BsmNode::Namespace(ns) = node {
                if !self.declared_namespaces.insert(ns.name.clone()) {
                    return Err(SemanticError::DuplicateNamespace(ns.name.clone()));
                }
            }
        }

        // Allow "default" namespace always
        self.declared_namespaces.insert("default".to_string());

        // Second pass: validate intent references
        for node in nodes {
            if let BsmNode::Intent(intent) = node {
                if !self.declared_namespaces.contains(&intent.namespace) {
                    return Err(SemanticError::IntentNamespaceMismatch(
                        intent.raw.chars().take(50).collect(),
                        intent.namespace.clone(),
                    ));
                }
            }
        }

        Ok(())
    }
}

impl Default for SemanticAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
