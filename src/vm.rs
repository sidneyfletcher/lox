use crate::dis::dissemble_instruction;
use crate::types::InterpretResult;
use crate::types::OpCode;
use crate::types::Value;
use std::ops::Index;
use string_interner::DefaultSymbol;
use string_interner::StringInterner;


pub fn interpret(chunk: Chunk) -> InterpretResult {
    let mut vm = VM::new(chunk);
    vm.interpret()
}

#[derive(Debug)]
pub struct Chunk {
    code: Vec<u8>,
    constants: Vec<Value>,
    lines: Vec<usize>,
    interner: StringInterner,
}

impl Chunk {
    pub fn new() -> Self {
        return Chunk {
            code: Vec::new(),
            constants: Vec::new(),
            lines: Vec::new(),
            interner: StringInterner::default(),
        };
    }

    pub fn write_op(&mut self, op: OpCode, line: usize) {
        self.write(op as u8, line);
    }

    fn write(&mut self, op: u8, line: usize) {
        self.code.push(op);
        self.lines.push(line);
    }

    pub fn write_constant(&mut self, value: Value, line: usize) {
        self.write_op(OpCode::Constant, line);
        self.write(self.constants.len() as u8, line);
        self.constants.push(value);
    }

    pub fn get_constant(&self, ip: usize) -> Value {
        return self.constants[self.code[ip] as usize].clone();
    }

    pub fn constants(&self) -> &Vec<Value> {
        return &self.constants;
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

    pub fn intern(&mut self, value: &str) -> DefaultSymbol {
        return self.interner.get_or_intern(value);
    }

    pub fn resolve(&self, symbol: DefaultSymbol) -> &str {
        return self.interner.resolve(symbol).unwrap();
    }
}

impl Index<usize> for Chunk {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        return &self.code[index];
    }
}

pub struct VM {
    chunk: Chunk,
    ip: usize,
    stack: Vec<Value>,
}

impl VM {
    pub fn new(chunk: Chunk) -> Self {
        return Self {
            chunk,
            ip: 0,
            stack: Vec::with_capacity(256),
        };
    }

    fn advance(&mut self) -> () {
        self.ip += 1;
    }

    fn push(&mut self, value: Value) -> () {
        self.stack.push(value);
    }

    fn pop(&mut self) -> Value {
        self.stack.pop().unwrap()
    }

    pub fn interpret(&mut self) -> InterpretResult {
        loop {
            let op = self.chunk.get_op(self.ip);

            if cfg!(debug_assertions) {
                dissemble_instruction(&self.chunk, self.ip);
                println!("Stack: {:?}", self.stack);
            }

            self.advance();
            match op {
                OpCode::Return => {
                    return InterpretResult::Ok(self.pop());
                }
                OpCode::Constant => {
                    let constant = self.chunk.get_constant(self.ip);
                    self.push(constant);
                    self.advance();
                }
                OpCode::Negate => {
                    let value = self.pop();
                    match value {
                        Value::Number(val) => self.push(Value::Number(-val)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Add => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Number(a), Value::Number(b)) => self.push(Value::Number(a + b)),
                        (Value::String(a), Value::String(b)) => {
                            let a = self.chunk.resolve(a);
                            let b = self.chunk.resolve(b);
                            let c = format!("{}{}", a, b);
                            let c = self.chunk.intern(c.as_str());
                            self.push(Value::String(c))
                        }
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Subtract => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Number(a), Value::Number(b)) => self.push(Value::Number(a - b)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Multiply => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Number(a), Value::Number(b)) => self.push(Value::Number(a * b)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Divide => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Number(a), Value::Number(b)) => self.push(Value::Number(a / b)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Nil => {
                    self.push(Value::Nil);
                }
                OpCode::True => {
                    self.push(Value::Bool(true));
                }
                OpCode::False => {
                    self.push(Value::Bool(false));
                }
                OpCode::Not => {
                    let value = self.pop();
                    match value {
                        Value::Nil => self.push(Value::Bool(true)),
                        Value::Bool(false) => self.push(Value::Bool(true)),
                        Value::Number(n) if n == 0.0 => self.push(Value::Bool(true)),
                        _ => self.push(Value::Bool(false)),
                    }
                }
                OpCode::Equal => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Number(a), Value::Number(b)) => self.push(Value::Bool(a == b)),
                        (Value::String(a), Value::String(b)) => self.push(Value::Bool(a == b)),
                        (Value::Bool(a), Value::Bool(b)) => self.push(Value::Bool(a == b)),
                        (Value::Nil, Value::Nil) => self.push(Value::Bool(true)),
                        _ => self.push(Value::Bool(false)),
                    }
                }
                OpCode::Greater => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Number(a), Value::Number(b)) => self.push(Value::Bool(a > b)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Less => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Number(a), Value::Number(b)) => self.push(Value::Bool(a < b)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Print => {
                    let value = self.pop();
                    match value {
                        Value::String(s) => println!("{}", self.chunk.resolve(s)),
                        value => println!("{}", value),
                    }
                }
                OpCode::Pop => {
                    self.pop();
                }
                _ => {
                    println!("Unknown opcode {}", op as u8);
                    return InterpretResult::RuntimeError;
                }
            }
        }
    }
}
