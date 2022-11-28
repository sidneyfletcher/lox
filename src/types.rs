use std::mem::transmute;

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
}

impl From<u8> for OpCode {
    fn from(byte: u8) -> Self {
        return unsafe { transmute(byte) };
    }
}

#[derive(Debug, Clone)]
pub enum Value {
    Double(f64),
}

#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    // Single-character tokens.
    LeftParen { line: usize },
    RightParen { line: usize },
    LeftBrace { line: usize },
    RightBrace { line: usize },
    Comma { line: usize },
    Dot { line: usize },
    Minus { line: usize },
    Plus { line: usize },
    Semicolon { line: usize },
    Slash { line: usize },
    Star { line: usize },

    // One or two character tokens.
    Bang { line: usize },
    BangEqual { line: usize },
    Equal { line: usize },
    EqualEqual { line: usize },
    Greater { line: usize },
    GreaterEqual { line: usize },
    Less { line: usize },
    LessEqual { line: usize },

    // Literals.
    Identifier { line: usize, value: &'a str },
    String { line: usize, value: &'a str },
    Number { line: usize, value: f64 },

    // Keywords.
    And { line: usize },
    Class { line: usize },
    Else { line: usize },
    False { line: usize },
    Fun { line: usize },
    For { line: usize },
    If { line: usize },
    Nil { line: usize },
    Or { line: usize },
    Print { line: usize },
    Return { line: usize },
    Super { line: usize },
    This { line: usize },
    True { line: usize },
    Var { line: usize },
    While { line: usize },

    // Errors
    UnexpectedCharacter { line: usize, value: char },
    UnterminatedString { line: usize },

    // End of file
    Eof { line: usize },
}
