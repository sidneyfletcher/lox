extern crate fxhash;
use fxhash::FxHashMap;
use std::rc::Rc;

use crate::gc::GarbageCollector;
use crate::types::Chunk;

use crate::error::InterpretError;
use crate::error::InterpretResult;
use crate::error::LoxError;
use crate::types::Native;
use crate::types::NativeFn;
use crate::types::ObjFunction;
use crate::types::ObjString;
use crate::types::OpCode;
use crate::types::Value;

pub fn interpret<'src>(value: Value) -> InterpretResult {
    let mut vm = VM::new();
    vm.interpret(value)?;
    Ok(Value::Nil)
}

pub struct VM {
    stack: Vec<Value>,
    globals: FxHashMap<Rc<ObjString>, Value>,
    frames: Vec<CallFrame>,
}

#[derive(Debug, Clone)]
struct CallFrame {
    func: Rc<ObjFunction>,
    slot: usize,
    ip: usize,
}

impl CallFrame {
    fn new(func: Rc<ObjFunction>, slot: usize) -> Self {
        CallFrame { func, slot: slot, ip: 0 }
    }

    fn chunk(&self) -> &Chunk{
        &self.func.chunk
    }

    fn next_op(&mut self) -> Option<OpCode> {
        self.next().map(OpCode::from)
    }

    fn get_constant(&self, index: usize) -> Value {
        self.func.chunk.get_constant(self.slot + index).clone()
    }

    fn next_short(&mut self) -> Option<u16> {
        let first = self.next()?;
        let second = self.next()?;
        Some((first as u16) << 8 | second as u16)
    }
}

impl Iterator for CallFrame {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        let ip = self.ip;
        self.ip += 1;
        self.chunk().code.get(ip).copied()
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.ip += n;
        self.chunk().code.get(self.ip).copied()
    }
}

impl DoubleEndedIterator for CallFrame {
    fn next_back(&mut self) -> Option<Self::Item> {
        let ip = self.ip;
        self.ip -= 1;
        self.chunk().code.get(ip).copied()
    }

    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        self.ip -= n;
        self.chunk().code.get(self.ip).copied()
    }
}

impl VM {
    pub fn new() -> Self {
        let mut vm = VM {
            stack: Vec::new(),
            globals: FxHashMap::default(),
            frames: Vec::new(),
        };
        vm.define_native("clock", Self::native_clock);
        vm.define_native("print", Self::native_print);
        vm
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
        self.globals.get(name)
    }

    pub fn set_global(&mut self, name: Rc<ObjString>, value: Value) {
        self.globals.insert(name, value);
    }

    pub fn define_native(&mut self, name: &str, func: NativeFn) {
        let value = Value::NativeFunction(self.alloc_ptr(Native{function: func}));
        self.globals.insert(self.alloc_ptr(ObjString::from(name)), value);
    }

    pub fn native_clock(_arg_count: usize, _args: &[Value]) -> Value {
        use std::time::SystemTime;
        let now = SystemTime::now();
        let since_the_epoch = now.duration_since(SystemTime::UNIX_EPOCH).unwrap();
        Value::Number(since_the_epoch.as_secs_f64())
    }

    pub fn native_print(arg_count: usize, args: &[Value]) -> Value {
        for i in 0..arg_count {
            print!("{}", args[i]);
        }
        println!();
        args[0].clone()
    }

    pub fn get_local(&self, slot: usize, local: usize) -> &Value {
        return &self.stack[slot + local];
    }

    pub fn set_local(&mut self, local: usize, slot: usize, value: Value) {
        self.stack[slot + local] = value;
    }

    #[cold]
    pub fn error(&self, error: LoxError) -> InterpretResult {
        Err(InterpretError {
            error,
            line: 0,
            start: 0,
        })
    }

    pub fn interpret(&mut self, value: Value) -> InterpretResult {
        // In Rust, easiest if interpret owns the current stack frame.
        let mut frame = match value.as_function() {
            Ok(func) => CallFrame::new(func.clone(), 0),
            Err(_) => return self.error(LoxError::TypeError),
        };
        self.push(value); // Push the function.

        loop {
            let instruction = frame.next_op().unwrap();

            if cfg!(debug_assertions) {
                frame.chunk().dissemble_instruction(frame.ip - 1);
                println!("Stack: {:?}", self.stack);
            }

            match instruction {
                OpCode::Constant => {
                    let index = frame.next().unwrap() as usize;
                    println!("index: {}", index);
                    let constant = frame.chunk().get_constant(index).clone();
                    self.push(constant);
                }
                OpCode::Negate => {
                    let value = self.pop();
                    if let Ok(n) = value.as_number() {
                        self.push(Value::Number(-n));
                    } else {
                        self.error(LoxError::TypeError)?;
                    }
                }
                OpCode::Add => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::Number(n1 + n2));
                    } else if let (Ok(s1), Ok(s2)) = (a.as_string(), b.as_string()) {
                        let mut s = (**s1).clone();
                        s.push_str(&s2);
                        self.push(Value::String(self.alloc_ptr(s)));
                    } else {
                        self.error(LoxError::TypeError)?;
                    }
                }
                OpCode::Subtract => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::Number(n1 - n2));
                    } else {
                        self.error(LoxError::TypeError)?;
                    }
                }
                OpCode::Multiply => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::Number(n1 * n2));
                    } else {
                        self.error(LoxError::TypeError)?;
                    }
                }
                OpCode::Divide => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::Number(n1 / n2));
                    } else {
                        self.error(LoxError::TypeError)?;
                    }
                }
                OpCode::Return => {
                    let value = self.pop();
                    println!("{}", value);

                    if self.frames.is_empty() {
                        self.pop();
                        assert!(self.stack.is_empty());
                        return Ok(Value::Nil);
                    } else {
                        self.stack.truncate(frame.slot);
                        frame = self.frames.pop().unwrap();
                        self.push(value);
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
                        return self.error(LoxError::RuntimeError);
                    }
                }
                OpCode::Less => {
                    let b = self.pop();
                    let a = self.pop();
                    if let (Ok(n1), Ok(n2)) = (a.as_number(), b.as_number()) {
                        self.push(Value::bool(n1 < n2));
                    } else {
                        self.error(LoxError::TypeError)?;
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
                    let index = frame.next().unwrap() as usize;
                    println!("index: {}", index);
                    let name = frame
                        .get_constant(index)
                        .as_string()
                        .expect("Expected string").clone();
                    let value = self.pop();
                    self.set_global(name, value);
                }
                OpCode::GetGlobal => {
                    let index = frame.next().unwrap() as usize;
                    let name = frame
                        .get_constant(index)
                        .as_string()
                        .unwrap().clone();
                    let value = self.get_global(name.as_ref()).unwrap();
                    self.push(value.clone());
                }
                OpCode::SetGlobal => {
                    let index = frame.next().unwrap() as usize;
                    let name = frame
                        .get_constant(index)
                        .as_string()
                        .expect("Expected string").clone();
                    let value = self.pop();
                    self.set_global(name, value);
                }
                OpCode::GetLocal => {
                    let index = frame.next().unwrap() as usize;
                    let value = self.get_local(0, index);
                    self.push(value.clone());
                }
                OpCode::SetLocal => {
                    let index = frame.next().unwrap() as usize;
                    let value = self.pop();
                    self.set_local(index, 0, value);
                }
                OpCode::Jump => {
                    let offset = frame.next_short().unwrap() as usize;
                    frame.nth(offset);
                }
                OpCode::JumpIfFalse => {
                    let offset = frame.next_short().unwrap() as usize;
                    let value: bool = self.peek(0).into();
                    if !value {
                        frame.nth(offset);
                    }
                }
                OpCode::Loop => {
                    let offset = frame.next_short().unwrap() as usize;
                    frame.nth_back(offset);
                }
                OpCode::Call => {
                    let arg_count = frame.next().unwrap() as usize;
                    let value = self.peek(arg_count);
                    let offset = self.stack.len() - arg_count;
                    let new_frame  = if let Ok(func) = value.as_function() {
                        let arity = func.arity;
                        if arg_count != arity {
                            return self.error(LoxError::ArityError);
                        }
                        CallFrame::new(func.clone(), offset - 1)
                    } else if let Ok(native) = value.as_native() {
                        (native.function)(arg_count, &self.stack[offset..]);
                        continue;
                    } else {
                        return self.error(LoxError::TypeError);
                    };
                    self.frames.push(frame);
                    frame = new_frame;
                }
                OpCode::Closure => todo!("Closure"),
                _ => todo!("Opcode: {:?}", instruction),
            }
        }
    }
}

mod tests {
    use super::*;
    use crate::types::Chunk;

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
        let value = Value::Function(vm.alloc_ptr(func));
        let result = vm.interpret(value).unwrap();
        // assert_eq!(result, InterpretResult::Ok);
    }

}