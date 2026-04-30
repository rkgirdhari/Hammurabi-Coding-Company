pub mod tokens;

use tokens::Token;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LexError {
    #[error("Unexpected character '{0}' at line {1}:{2}")]
    UnexpectedChar(char, usize, usize),
    #[error("Unterminated string literal at line {0}")]
    UnterminatedString(usize),
}

/// BSM-C Lexer — tokenizes intent text into a token stream.
pub struct Lexer {
    source: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexError> {
        let mut tokens = Vec::new();
        while self.pos < self.source.len() {
            self.skip_whitespace();
            if self.pos >= self.source.len() { break; }

            let ch = self.source[self.pos];
            let token = match ch {
                '/' if self.peek_next() == Some('/') => {
                    self.skip_line_comment();
                    continue;
                }
                '"' => self.lex_string()?,
                c if c.is_alphabetic() || c == '_' => self.lex_identifier(),
                c if c.is_ascii_digit() => self.lex_number(),
                ':' => { self.advance(); Token::Colon }
                ',' => { self.advance(); Token::Comma }
                '{' => { self.advance(); Token::LBrace }
                '}' => { self.advance(); Token::RBrace }
                '[' => { self.advance(); Token::LBracket }
                ']' => { self.advance(); Token::RBracket }
                '(' => { self.advance(); Token::LParen }
                ')' => { self.advance(); Token::RParen }
                '-' if self.peek_next() == Some('>') => { self.pos += 2; self.col += 2; Token::Arrow }
                '=' => { self.advance(); Token::Equals }
                '\n' => { self.line += 1; self.col = 1; self.pos += 1; continue; }
                c => return Err(LexError::UnexpectedChar(c, self.line, self.col)),
            };
            tokens.push(token);
        }
        tokens.push(Token::Eof);
        Ok(tokens)
    }

    fn advance(&mut self) -> char {
        let ch = self.source[self.pos];
        self.pos += 1;
        self.col += 1;
        ch
    }

    fn peek_next(&self) -> Option<char> {
        self.source.get(self.pos + 1).copied()
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.source.len() && self.source[self.pos].is_whitespace() && self.source[self.pos] != '\n' {
            self.advance();
        }
    }

    fn skip_line_comment(&mut self) {
        while self.pos < self.source.len() && self.source[self.pos] != '\n' {
            self.pos += 1;
        }
    }

    fn lex_identifier(&mut self) -> Token {
        let start = self.pos;
        while self.pos < self.source.len() && (self.source[self.pos].is_alphanumeric() || self.source[self.pos] == '_') {
            self.advance();
        }
        let ident: String = self.source[start..self.pos].iter().collect();
        match ident.as_str() {
            "intent" => Token::KwIntent,
            "namespace" => Token::KwNamespace,
            "compile" => Token::KwCompile,
            "validate" => Token::KwValidate,
            "sovereign" => Token::KwSovereign,
            "zero_trace" => Token::KwZeroTrace,
            "true" => Token::BoolLiteral(true),
            "false" => Token::BoolLiteral(false),
            _ => Token::Identifier(ident),
        }
    }

    fn lex_number(&mut self) -> Token {
        let start = self.pos;
        while self.pos < self.source.len() && self.source[self.pos].is_ascii_digit() {
            self.advance();
        }
        let num: String = self.source[start..self.pos].iter().collect();
        Token::NumberLiteral(num.parse().unwrap_or(0))
    }

    fn lex_string(&mut self) -> Result<Token, LexError> {
        self.advance(); // consume opening "
        let start_line = self.line;
        let mut s = String::new();
        loop {
            if self.pos >= self.source.len() {
                return Err(LexError::UnterminatedString(start_line));
            }
            let ch = self.source[self.pos];
            if ch == '"' { self.advance(); break; }
            if ch == '\\' {
                self.advance();
                if self.pos < self.source.len() {
                    s.push(match self.source[self.pos] {
                        'n' => '\n', 't' => '\t', '"' => '"', '\\' => '\\', c => c,
                    });
                    self.advance();
                }
            } else {
                s.push(ch);
                self.advance();
            }
        }
        Ok(Token::StringLiteral(s))
    }
}
