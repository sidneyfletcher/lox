use std::{
    fmt::{Display, Formatter, self, Debug},
    mem,
    ops::Index, rc::Rc,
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
    Call,
    Closure,
}

impl From<u8> for OpCode {
    fn from(byte: u8) -> Self {
        return unsafe { mem::transmute(byte) };
    }
}

#[derive(Debug, Clone)]
pub struct Chunk {
    pub code: Vec<u8>,
    constants: Vec<Value>,
    lines: Vec<usize>, // element lines[i] is the number of codes for line i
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
            OpCode::Call => {
                let arg_count = self.get_byte(offset + 1);
                println!("{:04}    | {:?}", offset + 1, arg_count);
                offset + 2
            }
            OpCode::Closure => {
                todo!("Closure dissemble");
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

#[derive(Debug, Clone)]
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

pub type NativeFn = fn(arg_count: usize, args: &[Value]) -> Value;

#[derive(Clone)]
pub struct Native {
    pub function: NativeFn,
}

impl Native {
    pub fn new(function: NativeFn) -> Self {
        Self { function }
    }
}

impl Display for Native {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "<native fn>")
    }
}

impl Debug for Native {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "<native fn>")
    }
}

impl PartialEq for Native {
    fn eq(&self, other: &Self) -> bool {
        self.function as usize == other.function as usize
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Upvalue {
    pub location: *mut Value,
    pub closed: Value,
    pub next: Option<Box<Upvalue>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjClosure {
    pub function: Rc<ObjFunction>,
    pub upvalues: Vec<Upvalue>,
}

impl Display for ObjClosure {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "<closure {}>", self.function.name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(Rc<ObjString>),
    Function(Rc<ObjFunction>),
    NativeFunction(Rc<Native>),
    Closure(Rc<ObjClosure>),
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

    pub fn as_string(&self) -> Result<&Rc<ObjString>, ()> {
        match self {
            Value::String(s) => Ok(s),
            _ => Err(()),
        }
    }

    pub fn as_function(&self) -> Result<&Rc<ObjFunction>, ()> {
        match self {
            Value::Function(f) => Ok(f),
            _ => Err(()),
        }
    }

    pub fn as_native(&self) -> Result<&Rc<Native>, ()> {
        match self {
            Value::NativeFunction(f) => Ok(f),
            _ => Err(()),
        }
    }

    pub fn as_closure(&self) -> Result<&Rc<ObjClosure>, ()> {
        match self {
            Value::Closure(c) => Ok(c),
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
            Value::NativeFunction(r) => write!(f, "{}", r),
            Value::Closure(r) => write!(f, "{}", r),
            Value::False => write!(f, "false"),
            Value::True => write!(f, "true"),
            Value::Nil => write!(f, "nil"),
        }
    }
}
