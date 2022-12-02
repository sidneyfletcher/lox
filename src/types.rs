use std::collections::HashMap;
use std::ptr::addr_of;
use std::{
    fmt::{Display, Formatter},
    mem,
    ops::Index,
    rc::Rc,
};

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
    GetLocal,
    SetLocal,
    Jump,
    JumpIfFalse,
    Loop,
}

impl From<u8> for OpCode {
    fn from(byte: u8) -> Self {
        return unsafe { mem::transmute(byte) };
    }
}

#[derive(Debug)]
pub struct Chunk {
    pub code: Vec<u8>,
    constants: Vec<Value>,
    lines: Vec<usize>,
}

impl Chunk {
    pub fn new() -> Self {
        return Chunk {
            code: Vec::new(),
            constants: Vec::with_capacity(256),
            lines: Vec::new(),
        };
    }

    pub fn write(&mut self, op: u8, line: usize) {
        self.code.push(op);
        self.lines.push(line);
    }

    pub fn write_constant(&mut self, value: Value, line: usize) -> u8 {
        self.write(OpCode::Constant as u8, line);
        let index = self.constants.len() as u8;
        println!("index: {}", index);
        self.write(index, line);
        self.constants.push(value);
        index
    }

    pub fn get_short(&self, ip: usize) -> u16 {
        let a = self.code[ip] as u16;
        let b = self.code[ip + 1] as u16;
        return (a << 8) | b;
    }

    pub fn emit_short(&mut self, ip: usize, value: u16, line: usize) {
        if ip == self.len() {
            self.write((value >> 8) as u8, line);
            self.write((value & 0xff) as u8, line);
        } else {
            self.code[ip] = (value >> 8) as u8;
            self.code[ip + 1] = (value & 0xff) as u8;
        }
    }

    pub fn get_constant(&self, index: usize) -> &Value {
        return &self.constants[index];
    }

    pub fn get_op(&self, index: usize) -> OpCode {
        return OpCode::from(self.code[index]);
    }

    pub fn get_byte(&self, index: usize) -> u8 {
        return self.code[index];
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
            let inst = &self.code[ip];
            ip = self.dissemble_instruction(inst);
        }
    }

    pub fn get_offset(&self, instruction: &u8) -> usize {
        // theoretically we could use a loop here but the C programmer dies hard
        unsafe { -self.code.as_ptr().offset_from(instruction) as usize }
    }

    pub fn dissemble_instruction(&self, instruction: &u8) -> usize {
        let offset = self.get_offset(instruction);
        let op = OpCode::from(*instruction);

        let line = self.get_line(offset);
        if offset > 0 && line == self.get_line(offset - 1) {
            println!("{:04}    | {:?}", offset, op);
        } else {
            println!("{:04} {:04} {:?}", offset, line, op);
        }

        match op {
            OpCode::Return => offset + 1,
            OpCode::Constant => {
                let index = self.get_byte(offset + 1) as usize;
                let value = self.get_constant(index);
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
                let index = self.get_byte(offset + 1) as usize;
                let symbol = self.get_constant(index);
                println!("{:04}    | {:?}", offset + 1, symbol);
                offset + 2
            }
            OpCode::GetGlobal => {
                let index = self.get_byte(offset + 1) as usize;
                let symbol = self.get_constant(index);
                println!("{:04}    | {:?}", offset + 1, symbol);
                offset + 2
            }
            OpCode::SetGlobal => {
                let index = self.get_byte(offset + 1) as usize;
                let symbol = self.get_constant(index);
                println!("{:04}    | {:?}", offset + 1, symbol);
                offset + 2
            }
            OpCode::GetLocal => {
                let byte = self.get_byte(offset + 1);
                println!("{:04}    | Stack {:?}", offset + 1, byte);
                offset + 2
            }
            OpCode::SetLocal => {
                let byte = self.get_byte(offset + 1);
                println!("{:04}    | Stack {:?}", offset + 1, byte);
                offset + 2
            }
            OpCode::Jump => {
                let jump = self.get_short(offset + 1) as usize;
                println!("{:04}    | -> {:?}", offset + 1, offset + 3 + jump);
                offset + 3
            }
            OpCode::JumpIfFalse => {
                let jump = self.get_short(offset + 1) as usize;
                println!("{:04}    | -> {:?}", offset + 1, offset + 3 + jump);
                offset + 3
            }
            OpCode::Loop => {
                let jump = self.get_short(offset + 1) as usize;
                println!("{:04}    | -> {:?}", offset + 1, offset + 3 - jump);
                offset + 3
            }
        }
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

pub type ObjString = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FunctionType {
    Function,
    Method,
    Initializer,
    Script,
}

#[derive(Debug)]
pub struct ObjFunction {
    pub name: ObjString,
    pub arity: usize,
    pub chunk: Chunk,
}

impl ObjFunction {
    pub fn new(name: ObjString, arity: usize) -> ObjFunction {
        return ObjFunction {
            name,
            arity,
            chunk: Chunk::new(),
        };
    }

    pub fn with_chunk(name: ObjString, arity: usize, chunk: Chunk) -> ObjFunction {
        return ObjFunction { name, arity, chunk };
    }
}

impl PartialEq for ObjFunction {
    fn eq(&self, other: &Self) -> bool {
        return self.name == other.name && self.arity == other.arity;
    }
}

impl Display for ObjFunction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "<fn {}>", self.name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(Rc<ObjString>),
    Function(Rc<ObjFunction>),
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

    pub fn as_function(&self) -> Result<Rc<ObjFunction>, ()> {
        match self {
            Value::Function(f) => Ok(f.clone()),
            _ => Err(()),
        }
    }
}

impl From<&Value> for bool {
    fn from(value: &Value) -> Self {
        match value {
            Value::False => false,
            Value::Nil => false,
            _ => true,
        }
    }
}

impl From<Value> for bool {
    fn from(value: Value) -> Self {
        match value {
            Value::False => false,
            Value::Nil => false,
            _ => true,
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
            Value::Function(r) => write!(f, "{}", r),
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

    pub fn start(&self) -> usize {
        return self.start;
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
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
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

#[derive(Debug, PartialEq)]
pub enum CompileError {
    LexicalError,
    InvalidLiteral,
    ExpectSemicolon,
    InvalidNumber,
    MissingVariableName,
    DuplicateVariable,
    TooManyLocals,
    InvalidExpression,
    ExpectLeftParen,
    ExpectRightParen,
    ExpectLeftBrace,
    ExpectRightBrace,
}

#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub enum InterpretError {
    CompileError {
        message: CompileError,
        line: usize,
        start: usize,
    },
    RuntimeError,
}

pub type InterpretResult = Result<ObjFunction, InterpretError>;
