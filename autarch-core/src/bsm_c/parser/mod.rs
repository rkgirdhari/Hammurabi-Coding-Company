use crate::bsm_c::ast::{BsmNode, IntentNode, NamespaceDecl, BsmLiteral};
use crate::bsm_c::lexer::tokens::Token;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Unexpected token {0:?} at position {1}")]
    UnexpectedToken(Token, usize),
    #[error("Expected {expected}, found {found:?}")]
    Expected { expected: String, found: Token },
    #[error("Unexpected end of input")]
    UnexpectedEof,
}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<Vec<BsmNode>, ParseError> {
        let mut nodes = Vec::new();
        while !self.at_eof() {
            nodes.push(self.parse_top_level()?);
        }
        Ok(nodes)
    }

    fn parse_top_level(&mut self) -> Result<BsmNode, ParseError> {
        match self.current() {
            Token::KwIntent => self.parse_intent(),
            Token::KwNamespace => self.parse_namespace(),
            Token::Identifier(_) => self.parse_assignment(),
            t => Err(ParseError::UnexpectedToken(t.clone(), self.pos)),
        }
    }

    fn parse_intent(&mut self) -> Result<BsmNode, ParseError> {
        self.expect(Token::KwIntent)?;
        let name = self.expect_identifier()?;
        self.expect(Token::LBrace)?;

        let mut raw = String::new();
        let mut namespace = "default".to_string();
        let mut sovereignty_markers = Vec::new();

        while !matches!(self.current(), Token::RBrace | Token::Eof) {
            match self.current().clone() {
                Token::Identifier(key) => {
                    self.advance();
                    self.expect(Token::Colon)?;
                    match key.as_str() {
                        "raw" => raw = self.expect_string()?,
                        "namespace" => namespace = self.expect_string()?,
                        "sovereign" => sovereignty_markers.push(self.expect_string()?),
                        _ => { self.advance(); }
                    }
                }
                Token::KwSovereign => {
                    self.advance();
                    self.expect(Token::Colon)?;
                    sovereignty_markers.push(self.expect_string()?);
                }
                _ => { self.advance(); }
            }
        }

        self.expect(Token::RBrace)?;
        let _ = name; // intent name used as metadata

        Ok(BsmNode::Intent(IntentNode { raw, namespace, sovereignty_markers }))
    }

    fn parse_namespace(&mut self) -> Result<BsmNode, ParseError> {
        self.expect(Token::KwNamespace)?;
        let name = self.expect_identifier()?;
        self.expect(Token::LBrace)?;

        let mut version = "1.0.0".to_string();
        let mut zero_trace = false;

        while !matches!(self.current(), Token::RBrace | Token::Eof) {
            match self.current().clone() {
                Token::Identifier(key) => {
                    self.advance();
                    self.expect(Token::Colon)?;
                    match key.as_str() {
                        "version" => version = self.expect_string()?,
                        _ => { self.advance(); }
                    }
                }
                Token::KwZeroTrace => {
                    self.advance();
                    self.expect(Token::Colon)?;
                    zero_trace = matches!(self.current(), Token::BoolLiteral(true));
                    self.advance();
                }
                _ => { self.advance(); }
            }
        }

        self.expect(Token::RBrace)?;
        Ok(BsmNode::Namespace(NamespaceDecl { name, version, zero_trace }))
    }

    fn parse_assignment(&mut self) -> Result<BsmNode, ParseError> {
        let name = self.expect_identifier()?;
        self.expect(Token::Equals)?;
        let value = self.parse_value()?;
        Ok(BsmNode::Assignment { name, value: Box::new(value) })
    }

    fn parse_value(&mut self) -> Result<BsmNode, ParseError> {
        match self.current().clone() {
            Token::StringLiteral(s) => { self.advance(); Ok(BsmNode::Literal(BsmLiteral::String(s))) }
            Token::NumberLiteral(n) => { self.advance(); Ok(BsmNode::Literal(BsmLiteral::Number(n))) }
            Token::BoolLiteral(b) => { self.advance(); Ok(BsmNode::Literal(BsmLiteral::Bool(b))) }
            Token::Identifier(id) => { self.advance(); Ok(BsmNode::Identifier(id)) }
            t => Err(ParseError::UnexpectedToken(t.clone(), self.pos)),
        }
    }

    fn current(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) {
        if self.pos < self.tokens.len() { self.pos += 1; }
    }

    fn at_eof(&self) -> bool {
        matches!(self.current(), Token::Eof)
    }

    fn expect(&mut self, expected: Token) -> Result<(), ParseError> {
        if self.current() == &expected {
            self.advance();
            Ok(())
        } else {
            Err(ParseError::Expected {
                expected: format!("{expected:?}"),
                found: self.current().clone(),
            })
        }
    }

    fn expect_identifier(&mut self) -> Result<String, ParseError> {
        match self.current().clone() {
            Token::Identifier(s) => { self.advance(); Ok(s) }
            t => Err(ParseError::Expected { expected: "identifier".to_string(), found: t }),
        }
    }

    fn expect_string(&mut self) -> Result<String, ParseError> {
        match self.current().clone() {
            Token::StringLiteral(s) => { self.advance(); Ok(s) }
            t => Err(ParseError::Expected { expected: "string literal".to_string(), found: t }),
        }
    }
}
