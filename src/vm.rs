extern crate fxhash;
use fxhash::FxHashMap;
use std::rc::Rc;

use crate::gc::GarbageCollector;
use crate::types::Chunk;
use crate::types::InterpretError;
use crate::types::ObjFunction;
use crate::types::ObjString;
use crate::types::OpCode;
use crate::types::Value;

pub fn interpret<'src>(func: ObjFunction) -> Result<(), InterpretError> {
    let mut vm = VM::new();
    vm.interpret(func)?;
    Ok(())
}

pub struct VM {
    // chunk: Chunk,
    stack: Vec<Value>,
    globals: FxHashMap<Rc<ObjString>, Value>,
    frames: Vec<CallFrame>,
}

struct CallFrame {
    func: ObjFunction,
    slot: usize,
}

impl VM {
    pub fn new() -> Self {
        return VM {
            stack: Vec::new(),
            globals: FxHashMap::default(),
            frames: Vec::new(),
        };
    }

    fn push(&mut self, value: Value) -> () {
        self.stack.push(value);
    }

    fn pop(&mut self) -> Value {
        self.stack.pop().unwrap()
    }

    fn peek(&self, distance: usize) -> &Value {
        &self.stack[self.stack.len() - 1 - distance]
    }

    pub fn get_global(&self, name: &ObjString) -> Option<&Value> {
        return self.globals.get(name);
    }

    pub fn set_global(&mut self, name: Rc<ObjString>, value: Value) {
        self.globals.insert(name, value);
    }

    pub fn get_local(&self, slot: usize, local: usize) -> &Value {
        return &self.stack[slot + local];
    }

    pub fn set_local(&mut self, local: usize, slot: usize, value: Value) {
        self.stack[slot + local] = value;
    }

    pub fn interpret(&mut self, func: ObjFunction) -> Result<(), InterpretError> {
        let frame = CallFrame {
            func,
            slot: self.stack.len(),
        };
        let chunk = frame.func.chunk;
        let ip = &mut chunk.code.iter();

        loop {
            let instruction = match ip.next() {
                Some(instruction) => instruction,
                None => break,                
            };

            if cfg!(debug_assertions) {
                chunk.dissemble_instruction(instruction);
                println!("Stack: {:?}", self.stack);
            }

            match OpCode::from(*instruction) {
                OpCode::Constant => {
                    let index = *ip.next().unwrap() as usize;
                    println!("index: {}", index);
                    let constant = chunk.get_constant(index).clone();
                    self.push(constant);
                }
                OpCode::Negate => {
                    let value = self.pop();
                    if let Ok(n) = value.as_number() {
                        self.push(Value::Number(-n));
                    } else {
                        return Err(InterpretError::RuntimeError);
                    }
                }
                OpCode::Add => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::Number(n1 + n2));
                    } else if let (Ok(s1), Ok(s2)) = (a.as_string(), b.as_string()) {
                        let mut s = (*s1).clone();
                        s.push_str(&s2);
                        self.push(self.alloc_string(&s));
                    } else {
                        return Err(InterpretError::RuntimeError);
                    }
                }
                OpCode::Subtract => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::Number(n1 - n2));
                    } else {
                        return Err(InterpretError::RuntimeError);
                    }
                }
                OpCode::Multiply => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::Number(n1 * n2));
                    } else {
                        return Err(InterpretError::RuntimeError);
                    }
                }
                OpCode::Divide => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::Number(n1 / n2));
                    } else {
                        return Err(InterpretError::RuntimeError);
                    }
                }
                OpCode::Return => {
                    let value = self.pop();
                    println!("{}", value);
                    break;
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
                    let value: bool = self.pop().into();
                    self.push(Value::bool(!value));
                }
                OpCode::Equal => {
                    let b = self.pop();
                    let a = self.pop();
                    self.push(Value::bool(a == b));
                }
                OpCode::Greater => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::bool(n1 > n2));
                    } else {
                        return Err(InterpretError::RuntimeError);
                    }
                }
                OpCode::Less => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::bool(n1 < n2));
                    } else {
                        return Err(InterpretError::RuntimeError);
                    }
                }
                OpCode::Print => {
                    let value = self.pop();
                    println!("{}", value);
                }
                OpCode::Pop => {
                    self.pop();
                }
                OpCode::DefineGlobal => {
                    let index = *ip.next().unwrap() as usize;
                    println!("index: {}", index);
                    let name = chunk
                        .get_constant(index)
                        .as_string()
                        .expect("Expected string");
                    let value = self.pop();
                    self.set_global(name, value);
                }
                OpCode::GetGlobal => {
                    let index = *ip.next().unwrap() as usize;
                    let name = chunk
                        .get_constant(index)
                        .as_string()
                        .expect("Expected string");
                    let value = self.get_global(name.as_ref()).unwrap();
                    self.push(value.clone());
                }
                OpCode::SetGlobal => {
                    let index = *ip.next().unwrap() as usize;
                    let name = chunk
                        .get_constant(index)
                        .as_string()
                        .expect("Expected string");
                    let value = self.pop();
                    self.set_global(name, value);
                }
                OpCode::GetLocal => {
                    let index = *ip.next().unwrap() as usize;
                    let value = self.get_local(frame.slot, index);
                    self.push(value.clone());
                }
                OpCode::SetLocal => {
                    let index = *ip.next().unwrap() as usize;
                    let value = self.pop();
                    self.set_local(index, frame.slot, value);
                }
                OpCode::Jump => {
                    let hi = ip.next().unwrap();
                    let low = ip.next().unwrap();
                    let offset = ((hi << 8) | low) as usize;
                    ip.nth(offset);
                }
                OpCode::JumpIfFalse => {
                    let hi = ip.next().unwrap();
                    let low = ip.next().unwrap();
                    let offset = ((hi << 8) | low) as usize;
                    let value: bool = self.peek(0).into();
                    if !value {
                        ip.nth(offset);
                    }
                }
                OpCode::Loop => {
                    let hi = ip.next().unwrap();
                    let low = ip.next().unwrap();
                    let offset = ((hi << 8) | low) as usize;
                    ip.nth_back(offset);
                }
            }
        }

        Ok(())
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

    let func = ObjFunction::with_chunk("".into(), 0, chunk);

    let mut vm = VM::new();
    let result = vm.interpret(func).unwrap();
    // assert_eq!(result, InterpretResult::Ok);
}
