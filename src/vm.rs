use crate::types::Chunk;
use crate::types::InterpretResult;
use crate::types::OpCode;
use crate::types::Value;

pub fn interpret(chunk: Chunk) -> InterpretResult {
    let mut vm = VM::new(chunk);
    vm.interpret()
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
                self.chunk.dissemble_instruction(self.ip);
                println!("Stack: {:?}", self.stack);
            }

            self.advance();
            match op {
                OpCode::Return => {
                    return InterpretResult::Ok;
                }
                OpCode::Constant => {
                    let constant = self.chunk.get_constant(self.ip);
                    self.push(constant.clone());
                    self.advance();
                }
                OpCode::Negate => {
                    let value = self.pop();

                    match value.as_number() {
                        Ok(number) => self.push(Value::Number(-number)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Add => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a.as_number(), b.as_number()) {
                        (Ok(a), Ok(b)) => self.push(Value::Number(a + b)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Subtract => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a.as_number(), b.as_number()) {
                        (Ok(a), Ok(b)) => self.push(Value::Number(a - b)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Multiply => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a.as_number(), b.as_number()) {
                        (Ok(a), Ok(b)) => self.push(Value::Number(a * b)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Divide => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a.as_number(), b.as_number()) {
                        (Ok(a), Ok(b)) => self.push(Value::Number(a / b)),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Nil => {
                    self.push(Value::Nil);
                }
                OpCode::True => {
                    self.push(Value::True);
                }
                OpCode::False => {
                    self.push(Value::False);
                }
                OpCode::Not => {
                    let value = self.pop();
                    match value.into() {
                        true => self.push(Value::False),
                        false => self.push(Value::True),
                    }
                }
                OpCode::Equal => {
                    let b = self.pop();
                    let a = self.pop();
                    self.push((a == b).into())
                }
                OpCode::Greater => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a.as_number(), b.as_number()) {
                        (Ok(a), Ok(b)) => self.push((a > b).into()),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Less => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a.as_number(), b.as_number()) {
                        (Ok(a), Ok(b)) => self.push((a < b).into()),
                        _ => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::Print => {
                    let value = self.pop();
                    println!("{}", value)
                }
                OpCode::Pop => {
                    self.pop();
                }
                OpCode::DefineGlobal => {
                    let name = match self.chunk.get_constant(self.ip).as_string() {
                        Ok(string) => string,
                        _ => return InterpretResult::RuntimeError,
                    };
                    self.advance();
                    let value = self.pop();
                    self.chunk.set_global(name, value);
                }
                OpCode::GetGlobal => {
                    let name = match self.chunk.get_constant(self.ip).as_string() {
                        Ok(string) => string,
                        _ => return InterpretResult::RuntimeError,
                    };
                    self.advance();
                    match self.chunk.get_global(&name) {
                        Some(value) => self.push(value.clone()),
                        None => return InterpretResult::RuntimeError,
                    }
                }
                OpCode::SetGlobal => {
                    let name = match self.chunk.get_constant(self.ip).as_string() {
                        Ok(string) => string,
                        _ => return InterpretResult::RuntimeError,
                    };
                    self.advance();
                    let value = self.pop();
                    self.chunk.set_global(name, value);
                }
            }
        }
    }
}

#[test]
fn test_vm_simple() {
    let mut chunk = Chunk::new();
    chunk.write_constant(Value::Number(1.2), 1);
    chunk.write_constant(Value::Number(3.4), 1);
    chunk.write(OpCode::Add as u8, 1);
    chunk.write(OpCode::Negate as u8, 1);
    chunk.write_constant(Value::Number(4.6), 1);
    chunk.write(OpCode::Divide as u8, 1);
    chunk.write(OpCode::Return as u8, 1);

    let result = interpret(chunk);
    assert_eq!(result, InterpretResult::Ok);
}


