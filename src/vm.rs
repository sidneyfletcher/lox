use crate::types::OpCode;
use crate::types::Value;

#[derive(Debug)]
pub struct Chunk {
    ops: Vec<u8>,
    constants: Vec<Value>,
    lines: Vec<u32>,
}

impl Chunk {
    pub fn new() -> Self {
        return Chunk {
            ops: Vec::new(),
            constants: Vec::new(),
            lines: Vec::new(),
        };
    }

    pub fn write(&mut self, op: OpCode, line: u32) {
        self.write_op(op as u8, line);
    }

    fn write_op(&mut self, op: u8, line: u32) {
        self.ops.push(op);
        self.lines.push(line);
    }

    pub fn write_constant(&mut self, value: Value, line: u32) {
        self.write(OpCode::Constant, line);
        self.write_op(self.constants.len() as u8, line);
        self.constants.push(value);
    }

    pub fn get_constant(&self, ip: usize) -> Value {
        return self.constants[self.ops[ip] as usize].clone();
    }

    pub fn get_op(&self, index: usize) -> OpCode {
        return OpCode::from(self.ops[index]);
    }

    pub fn get_line(&self, index: usize) -> u32 {
        return self.lines[index];
    }

    fn len(&self) -> usize {
        return self.ops.len();
    }
}

pub struct VM<'a> {
    chunk: &'a Chunk,
    ip: usize,
    stack: Vec<Value>,
}

pub enum InterpretResult {
    Ok(Value),
    CompileError,
    RuntimeError,
}

impl<'a> VM<'a> {
    pub fn new(chunk: &'a Chunk) -> Self {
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
        self.stack.pop().unwrap().clone()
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
                        Value::Double(val) => self.push(Value::Double(-val)),
                    }
                }
                OpCode::Add => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Double(a), Value::Double(b)) => self.push(Value::Double(a + b)),
                    }
                }
                OpCode::Subtract => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Double(a), Value::Double(b)) => self.push(Value::Double(a - b)),
                    }
                }
                OpCode::Multiply => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Double(a), Value::Double(b)) => self.push(Value::Double(a * b)),
                    }
                }
                OpCode::Divide => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Value::Double(a), Value::Double(b)) => self.push(Value::Double(a / b)),
                    }
                }
                _ => {
                    println!("Unknown opcode {}", op as u8);
                    return InterpretResult::RuntimeError;
                }
            }
        }
    }
}

pub fn dissemble(chunk: &Chunk) {
    let mut offset = 0;
    while offset < chunk.len() {
        offset = dissemble_instruction(chunk, offset);
    }
}

fn dissemble_instruction(chunk: &Chunk, offset: usize) -> usize {
    let op = chunk.get_op(offset);
    let line = chunk.get_line(offset);
    if offset > 0 && line == chunk.get_line(offset - 1) {
        println!("{:04}    | {:?}", offset, op);
    } else {
        println!("{:04} {:04} {:?}", offset, line, op);
    }

    match op {
        OpCode::Return => offset + 1,
        OpCode::Constant => {
            let value = &chunk.get_constant(offset + 1);
            println!("{:04}    | {:?}", offset + 1, value);
            offset + 2
        }
        OpCode::Negate => offset + 1,
        OpCode::Add => offset + 1,
        OpCode::Subtract => offset + 1,
        OpCode::Multiply => offset + 1,
        OpCode::Divide => offset + 1,
        _ => panic!("Unknown opcode"),
    }
}
