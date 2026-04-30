#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Identifier(String),
    StringLiteral(String),
    NumberLiteral(i64),
    BoolLiteral(bool),

    // Keywords — BSM-C language constructs
    KwIntent,
    KwNamespace,
    KwCompile,
    KwValidate,
    KwSovereign,
    KwZeroTrace,

    // Punctuation
    Colon,
    Comma,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    LParen,
    RParen,
    Arrow,   // ->
    Equals,

    // Meta
    Eof,
}
