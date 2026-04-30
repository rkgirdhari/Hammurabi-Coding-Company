/// BSM-C Abstract Syntax Tree
///
/// Represents the L0→L4 compilation pipeline nodes.

#[derive(Debug, Clone)]
pub struct IntentNode {
    pub raw: String,
    pub namespace: String,
    pub sovereignty_markers: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct NamespaceDecl {
    pub name: String,
    pub version: String,
    pub zero_trace: bool,
}

#[derive(Debug, Clone)]
pub enum BsmNode {
    Intent(IntentNode),
    Namespace(NamespaceDecl),
    Block(Vec<BsmNode>),
    Assignment { name: String, value: Box<BsmNode> },
    Literal(BsmLiteral),
    Identifier(String),
}

#[derive(Debug, Clone)]
pub enum BsmLiteral {
    String(String),
    Number(i64),
    Bool(bool),
}

/// BSM-C compilation pipeline stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompilationLevel {
    L0Intent,          // Raw human intent
    L1Structure,       // Parsed structure
    L2Logic,           // Semantic analysis
    L3Implementation,  // Code synthesis (Venice AI)
    L4Binary,          // Compiled binary
}
