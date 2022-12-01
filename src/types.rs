use std::{
    fmt::{Display, Formatter},
    mem,
    rc::Rc, ops::Index,
};
use std::collections::HashMap;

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

#[derive(Debug)]
pub struct Chunk {
    code: Vec<u8>,
    constants: Vec<Value>,
    lines: Vec<usize>,
    globals: HashMap<Rc<ObjString>, Value>,
}

impl Chunk {
    pub fn new() -> Self {
        return Chunk {
            code: Vec::new(),
            constants: Vec::with_capacity(256),
            lines: Vec::new(),
            globals: HashMap::new(),
        };
    }

    pub fn write(&mut self, op: u8, line: usize) {
        self.code.push(op);
        self.lines.push(line);
    }

    pub fn write_constant(&mut self, value: Value, line: usize) -> u8 {
        self.write(OpCode::Constant as u8, line);
        let index = self.constants.len() as u8;
        self.write(index, line);
        self.constants.push(value);
        index
    }

    pub fn get_constant(&self, ip: usize) -> &Value {
        return &self.constants[self.code[ip] as usize];
    }

    pub fn get_op(&self, index: usize) -> OpCode {
        return OpCode::from(self.code[index]);
    }

    pub fn get_line(&self, index: usize) -> usize {
        return self.lines[index];
    }

    pub fn len(&self) -> usize {
        return self.code.len();
    }

    pub fn dissemble(&self, name: &str) {
        println!("== {} ==", name);
        let mut ip = 0;
        while ip < self.code.len() {
            ip = self.dissemble_instruction(ip);
        }
    }

    pub fn dissemble_instruction(&self, offset: usize) -> usize {
        let op = self.get_op(offset);
        let line = self.get_line(offset);
        if offset > 0 && line == self.get_line(offset - 1) {
            println!("{:04}    | {:?}", offset, op);
        } else {
            println!("{:04} {:04} {:?}", offset, line, op);
        }

        match op {
            OpCode::Return => offset + 1,
            OpCode::Constant => {
                let value = &self.get_constant(offset + 1);
                println!("{:04}    | {:?}", offset + 1, value);
                offset + 2
            }
            OpCode::Negate => offset + 1,
            OpCode::Add => offset + 1,
            OpCode::Subtract => offset + 1,
            OpCode::Multiply => offset + 1,
            OpCode::Divide => offset + 1,
            OpCode::False => offset + 1,
            OpCode::True => offset + 1,
            OpCode::Nil => offset + 1,
            OpCode::Equal => offset + 1,
            OpCode::Greater => offset + 1,
            OpCode::Less => offset + 1,
            OpCode::Not => offset + 1,
            OpCode::Print => offset + 1,
            OpCode::Pop => offset + 1,
            OpCode::DefineGlobal => {
                let symbol = self.get_constant(offset + 1);
                println!("{:04}    | {:?}", offset + 1, symbol);
                offset + 2
            }
            OpCode::GetGlobal => {
                let symbol = self.get_constant(offset + 1);
                println!("{:04}    | {:?}", offset + 1, symbol);
                offset + 2
            }
            OpCode::SetGlobal => {
                let symbol = self.get_constant(offset + 1);
                println!("{:04}    | {:?}", offset + 1, symbol);
                offset + 2
            }
        }
    }

    pub fn get_global(&self, name: &ObjString) -> Option<&Value> {
        return self.globals.get(name);
    }

    pub fn set_global(&mut self, name: Rc<ObjString>, value: Value) {
        self.globals.insert(name, value);
    }

    #[allow(dead_code)]
    pub fn num_constants(&self) -> usize {
        return self.constants.len();
    }
}

impl Index<usize> for Chunk {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        return &self.code[index];
    }
}

// non-owned string
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjString {
    chars: *const u8,
    size: u32,
    hash: u32,
}

impl ObjString {
    fn hash_string(chars: *const u8, size: u32) -> u32 {
        let mut hash = 2166136261u32;
        for i in 0..size {
            hash ^= unsafe { *chars.offset(i as isize) } as u32;
            hash = hash.wrapping_mul(16777619);
        }
        return hash;
    }

    pub fn new(string: &str) -> Self {
        let chars = string.as_ptr();
        let size = string.len() as u32;
        let hash = Self::hash_string(chars, size);
        Self { chars, size, hash }
    }

    pub fn hash(&self) -> u32 {
        self.hash
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
}

impl From<&str> for ObjString {
    fn from(string: &str) -> Self {
        Self::new(string)
    }
}

impl From<&ObjString> for &str {
    fn from(obj_string: &ObjString) -> Self {
        let chars = unsafe {
            let slice = std::slice::from_raw_parts(obj_string.chars, obj_string.size as usize);
            std::str::from_utf8(slice)
        };
        return chars.expect("Invalid string");
    }
}

impl Display for ObjString {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let str: &str = self.into();
        write!(f, "{}", str)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(Rc<ObjString>),
    Number(f64),
    False,
    True,
    Nil,
}

impl Value {
    pub fn as_number(&self) -> Result<f64, ()> {
        self.try_into()
    }

    pub fn bool(value: bool) -> Self {
        if value {
            Self::True
        } else {
            Self::False
        }
    }

    pub fn as_string(&self) -> Result<Rc<ObjString>, ()> {
        self.try_into()
    }
}

impl From<Value> for bool {
    fn from(value: Value) -> Self {
        match value {
            Value::False => false,
            Value::True => true,
            _ => panic!("Cannot convert value to bool"),
        }
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        if value {
            Value::True
        } else {
            Value::False
        }
    }
}

impl TryFrom<&Value> for f64 {
    type Error = ();

    fn try_from(value: &Value) -> Result<Self, Self::Error> {
        match value {
            Value::Number(number) => Ok(*number),
            _ => Err(()),
        }
    }
}

impl TryFrom<&Value> for Rc<ObjString> {
    type Error = ();

    fn try_from(value: &Value) -> Result<Self, Self::Error> {
        match value {
            Value::String(string) => Ok(string.clone()),
            _ => Err(()),
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{}", n),
            Value::String(s) => write!(f, "{}", s),
            Value::False => write!(f, "false"),
            Value::True => write!(f, "true"),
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
