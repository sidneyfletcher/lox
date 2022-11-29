use std::{mem, fmt::{Display, Formatter}};
use string_interner::symbol::SymbolU16;

#[derive(Debug)]
#[repr(u8)]
pub enum OpCode {
    Return = 0,
    Constant,
    Negate,
    Add,
    Subtract,
    Multiply,
    Divide,
    True,
    False,
    Nil,
    Not,
    Equal,
    Greater,
    Less,
    Print,
    Pop,
    DefineGlobal,
    GetGlobal,
    SetGlobal,
}

impl From<u8> for OpCode {
    fn from(byte: u8) -> Self {
        return unsafe { mem::transmute(byte) };
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Symbol(SymbolU16),
    String(SymbolU16),
    Bool(bool),
    Nil,
}

impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Number(n)  => write!(f, "{}", n),
            Value::Symbol(s) => write!(f, "{:?}", s),
            Value::String(s) => write!(f, "{:?}", s),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Nil => write!(f, "nil"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Token<'a> {
    kind: TokenKind<'a>,
    line: usize,
    start: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub enum TokenKind<'a> {
    // Single-character tokens.
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    // One or two character tokens.
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals.
    Identifier(&'a str),
    String(&'a str),
    Number(&'a str),

    // Keywords.
    And,
    Class,
    Else,
    False,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,

    Eof,
    UnterminatedString,
    UnterminatedComment,
    UnexpectedCharacter(char),
}

impl<'a> Token<'a> {
    pub fn new(kind: TokenKind<'a>, line: usize, start: usize) -> Self {
        return Token { kind, line, start };
    }

    pub fn line(&self) -> usize {
        return self.line;
    }

    pub fn kind(&self) -> &TokenKind<'a> {
        return &self.kind;
    }

    pub fn len(&self) -> usize {
        return match &self.kind {
            TokenKind::Identifier(s) => s.len(),
            TokenKind::String(s) => s.len() + 2,
            TokenKind::Number(s) => s.len(),
            TokenKind::And => 3,
            TokenKind::Class => 5,
            TokenKind::Else => 4,
            TokenKind::False => 5,
            TokenKind::Fun => 3,
            TokenKind::For => 3,
            TokenKind::If => 2,
            TokenKind::Nil => 3,
            TokenKind::Or => 2,
            TokenKind::Print => 5,
            TokenKind::Return => 6,
            TokenKind::Super => 5,
            TokenKind::This => 4,
            TokenKind::True => 4,
            TokenKind::Var => 3,
            TokenKind::While => 5,
            TokenKind::Eof => 0,
            TokenKind::BangEqual => 2,
            TokenKind::EqualEqual => 2,
            TokenKind::GreaterEqual => 2,
            TokenKind::LessEqual => 2,
            _ => 1,
        };
    }
}

impl PartialEq<TokenKind<'_>> for &TokenKind<'_> {
    fn eq(&self, other: &TokenKind<'_>) -> bool {
        return *self == other;
    }
}

impl<'a> TokenKind<'a> {
    pub fn matches(&self, kind: TokenKind<'a>) -> bool {
        return mem::discriminant(self) == mem::discriminant(&kind);
    }

    pub fn is_error(&self) -> bool {
        return match self {
            TokenKind::UnexpectedCharacter(_) => true,
            TokenKind::UnterminatedString => true,
            TokenKind::UnterminatedComment => true,
            _ => false,
        };
    }

    pub fn is_identifier(&self) -> bool {
        return match self {
            TokenKind::Identifier(_) => true,
            _ => false,
        };
    }

    pub fn is_string(&self) -> bool {
        return match self {
            TokenKind::String(_) => true,
            _ => false,
        };
    }

    pub fn is_number(&self) -> bool {
        return match self {
            TokenKind::Number(_) => true,
            _ => false,
        };
    }

    pub fn precedence(&self) -> Precedence {
        return match self {
            TokenKind::EqualEqual => Precedence::Equality,
            TokenKind::BangEqual => Precedence::Equality,
            TokenKind::Less => Precedence::Comparison,
            TokenKind::LessEqual => Precedence::Comparison,
            TokenKind::Greater => Precedence::Comparison,
            TokenKind::GreaterEqual => Precedence::Comparison,
            TokenKind::Plus => Precedence::Term,
            TokenKind::Minus => Precedence::Term,
            TokenKind::Slash => Precedence::Factor,
            TokenKind::Star => Precedence::Factor,
            _ => Precedence::None,
        };
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Precedence {
    None,
    Assignment, // =
    Or,         // or
    And,        // and
    Equality,   // == !=
    Comparison, // < > <= >=
    Term,       // + -
    Factor,     // * /
    Unary,      // ! -
    Call,       // . ()
    Primary,
}

impl Precedence {
    pub fn increase(&self) -> Precedence {
        match self {
            Precedence::None => Precedence::Assignment,
            Precedence::Assignment => Precedence::Or,
            Precedence::Or => Precedence::And,
            Precedence::And => Precedence::Equality,
            Precedence::Equality => Precedence::Comparison,
            Precedence::Comparison => Precedence::Term,
            Precedence::Term => Precedence::Factor,
            Precedence::Factor => Precedence::Unary,
            Precedence::Unary => Precedence::Call,
            Precedence::Call => Precedence::Primary,
            Precedence::Primary => Precedence::Primary,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum CompileError {
    ScannerError(TokenKind<'static>),
    ParseError(String),
}

#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub enum InterpretResult {
    Ok,
    CompileError(CompileError),
    RuntimeError,
}
