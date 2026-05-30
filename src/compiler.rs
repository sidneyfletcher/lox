use std::collections::HashMap;
use std::rc::Rc;

use crate::parser::Parser;
use crate::scanner::Scanner;
use crate::error::CompileError;

use crate::gc::GarbageCollector;
use crate::types::Chunk;
use crate::types::FunctionType;
use crate::error::InterpretError;
use crate::error::InterpretResult;
use crate::types::ObjFunction;
use crate::types::OpCode;
use crate::scanner::TokenKind;
use crate::types::Value;

pub(crate) struct Compiler<'src> {
    pub scanner: Scanner<'src>,
    symbols: HashMap<&'src str, u8>, // map from string to constant pool index
    locals: Vec<Local<'src>>,
    scope_depth: u32,
    frames: Vec<ObjFunction>,
    function_type: FunctionType,
}

#[derive(Debug)]
struct Local<'src> {
    name: &'src str,
    depth: u32,
}

pub fn compile<'src>(source: &'src str) -> InterpretResult {
    let mut compiler = Compiler::new();
    compiler.compile(source)
}

type CompileResult = Result<(), InterpretError>;

impl<'src> Compiler<'src> {
    pub fn with_scanner(scanner: Scanner<'src>) -> Self {
        let mut compiler = Self {
            scanner,
            symbols: HashMap::new(),
            locals: Vec::new(),
            scope_depth: 0,
            frames: Vec::new(),
            function_type: FunctionType::Script,
        };
        let name = compiler.alloc_ptr(compiler.alloc_string(""));
        compiler.frames.push(ObjFunction::new(name, 0));
        compiler
    }

    pub fn new() -> Self {
        Compiler::with_scanner(Scanner::default())
    }

    pub fn compile(&mut self, source: &'src str) -> InterpretResult {
        let scanner = Scanner::new(source);
        self.scanner = scanner;
        match self.program() {
            Ok(_) => {
                let value = Value::Function(Rc::new(self.frames.pop().unwrap()));
                InterpretResult::Ok(value)
            },
            Err(e) => InterpretResult::Err(e),
        }
    }

    pub fn current_chunk(&mut self) -> &mut Chunk {
        return &mut self.frames.last_mut().unwrap().chunk;
    }

    pub fn error(&self, message: CompileError) -> CompileResult {
        Err(InterpretError {
            error: message,
            line: self.scanner.line,
            start: self.scanner.start,
        })
    }

    pub fn emit_op(&mut self, op: OpCode) {
        let line = self.scanner.line;
        self.current_chunk().write(op as u8, line);
    }

    pub fn emit_constant(&mut self, value: Value) {
        let line = self.scanner.line;
        self.current_chunk().write_constant(value, line);
    }

    pub fn emit_string(&mut self, value: &'src str) -> u8 {
        if let Some(index) = self.symbols.get(value) {
            *index
        } else {
            let str = Value::String(self.alloc_ptr(self.alloc_string(value)));
            let line = self.scanner.line;
            let index = self.current_chunk().write_constant(str, line);
            self.symbols.insert(value, index);
            index
        }
    }

    pub fn emit_ref(&mut self, value: u8) {
        let line = self.scanner.line;
        self.current_chunk().write(value, line)
    }

    pub fn emit_nil(&mut self) {
        self.emit_op(OpCode::Nil);
    }

    pub fn emit_return(&mut self) {
        self.emit_op(OpCode::Return);
    }

    pub fn emit_pop(&mut self) {
        self.emit_op(OpCode::Pop);
    }

    pub fn emit_print(&mut self) {
        self.emit_op(OpCode::Print);
    }

    pub fn emit_binary_op(&mut self, kind: &TokenKind<'_>) {
        match kind {
            TokenKind::Plus => self.emit_op(OpCode::Add),
            TokenKind::Minus => self.emit_op(OpCode::Subtract),
            TokenKind::Star => self.emit_op(OpCode::Multiply),
            TokenKind::Slash => self.emit_op(OpCode::Divide),
            TokenKind::BangEqual => {
                self.emit_op(OpCode::Equal);
                self.emit_op(OpCode::Not);
            }
            TokenKind::EqualEqual => self.emit_op(OpCode::Equal),
            TokenKind::Greater => self.emit_op(OpCode::Greater),
            TokenKind::GreaterEqual => {
                self.emit_op(OpCode::Less);
                self.emit_op(OpCode::Not);
            }
            TokenKind::Less => self.emit_op(OpCode::Less),
            TokenKind::LessEqual => {
                self.emit_op(OpCode::Greater);
                self.emit_op(OpCode::Not);
            }

            _ => panic!("Invalid binary operator"),
        }
    }

    pub fn emit_unary_op(&mut self, kind: &TokenKind<'_>) {
        match kind {
            TokenKind::Minus => self.emit_op(OpCode::Negate),
            TokenKind::Bang => self.emit_op(OpCode::Not),
            _ => panic!("Invalid unary operator"),
        }
    }

    pub fn emit_literal(&mut self, kind: &TokenKind<'src>) -> CompileResult {
        match kind {
            TokenKind::Number(n) => {
                let value: f64 = match { n.parse::<f64>() } {
                    Ok(n) => n,
                    Err(_) => return self.error(CompileError::InvalidNumber),
                };
                self.emit_constant(Value::Number(value));
            }
            TokenKind::String(value) => {
                self.emit_string(&value[1..value.len() - 1]);
                ()
            }
            TokenKind::True => self.emit_constant(Value::True),
            TokenKind::False => self.emit_constant(Value::False),
            TokenKind::Nil => self.emit_constant(Value::Nil),
            _ => return self.error(CompileError::InvalidLiteral),
        };
        Ok(())
    }

    pub fn begin_scope(&mut self) {
        self.scope_depth += 1;
    }

    pub fn end_scope(&mut self) {
        self.scope_depth -= 1;
        while let Some(local) = self.locals.pop() {
            if local.depth > self.scope_depth {
                self.emit_op(OpCode::Pop);
            } else {
                break;
            }
        }
    }

    pub fn define_variable(&mut self, name: &'src str) -> Result<u8, InterpretError> {
        if self.is_global_scope() {
            let global = self.emit_string(name);
            self.emit_op(OpCode::DefineGlobal);
            self.emit_ref(global);
            return Ok(global);
        }
        if self.locals.len() == 256 {
            match self.error(CompileError::TooManyLocals) {
                Ok(_) => (),
                Err(e) => return Err(e),
            }
        }
        // don't allow variables with the same name in the same scope
        for local in self.locals.iter().rev() {
            if local.depth < self.scope_depth {
                break;
            }
            if local.name == name {
                match self.error(CompileError::DuplicateVariable) {
                    Ok(_) => (),
                    Err(e) => return Err(e),
                }
            }
        }
        self.locals.push(Local {
            name,
            depth: self.scope_depth,
        });
        Ok(self.locals.len() as u8 - 1)
    }

    pub fn mark_initialized(&mut self) {
        if self.is_global_scope() {
            return;
        }
        self.locals.last_mut().unwrap().depth = self.scope_depth;
    }

    pub fn get_variable(&mut self, name: &'src str) -> Result<u8, InterpretError> {
        if let Some(local) = self.resolve_local(name) {
            self.emit_op(OpCode::GetLocal);
            self.emit_ref(local);
            return Ok(local);
        } else {
            let global = self.emit_string(name);
            self.emit_op(OpCode::GetGlobal);
            self.emit_ref(global);
            return Ok(global);
        }
    }

    pub fn set_variable(&mut self, name: &'src str) -> Result<u8, InterpretError> {
        if let Some(local) = self.resolve_local(name) {
            self.emit_op(OpCode::SetLocal);
            self.emit_ref(local);
            return Ok(local);
        } else {
            let global = self.emit_string(name);
            self.emit_op(OpCode::SetGlobal);
            self.emit_ref(global);
            return Ok(global);
        }
    }

    pub fn resolve_local(&mut self, name: &'src str) -> Option<u8> {
        for (i, local) in self.locals.iter().enumerate().rev() {
            if local.name == name {
                return Some(i as u8);
            }
        }
        None
    }

    pub fn is_global_scope(&mut self) -> bool {
        self.scope_depth == 0
    }

    pub fn start_jump(&mut self) -> usize {
        self.emit_jump(OpCode::Jump)
    }

    pub fn start_jump_if_false(&mut self) -> usize {
        self.emit_jump(OpCode::JumpIfFalse)
    }

    pub fn emit_jump(&mut self, jump: OpCode) -> usize {
        self.emit_op(jump);
        let chunk_len = self.current_chunk().len();
        let line = self.scanner.line;
        self.current_chunk().emit_short(chunk_len, 0, line);
        chunk_len
    }

    pub fn end_jump(&mut self, offset: usize) -> u16 {
        println!("patching jump at {}", offset);
        let jump = (self.current_chunk().len() - offset - 2) as u16;
        println!("jump is {}", jump);
        let line = self.scanner.line;
        self.current_chunk().emit_short(offset, jump, line);
        jump
    }

    pub fn emit_loop(&mut self, loop_start: usize) -> u16 {
        self.emit_op(OpCode::Loop);
        let offset = (self.current_chunk().len() - loop_start + 2) as u16;
        let line = self.scanner.line;
        let current = self.current_chunk().len();
        self.current_chunk().emit_short(current, offset, line);
        offset
    }

    pub fn start_frame(&mut self, name: &'src str) -> () {
        let name = self.alloc_ptr(self.alloc_string(name));
        self.frames.push(ObjFunction::new(name, 0));
    }

    pub fn end_frame(&mut self, arity: usize) -> () {
        let mut frame = self.frames.pop().unwrap();
        frame.arity = arity;
        self.emit_constant(Value::Function(self.alloc_ptr(frame)));
        self.emit_op(OpCode::Closure);
        self.emit_op(OpCode::Return);
    }

    pub fn emit_call(&mut self, arity: usize) -> () {
        self.emit_op(OpCode::Call);
        self.emit_ref(arity as u8);
    }
}

#[test]
fn test_compiler() {
    let source = "3 + 2;";
    let value = compile(source).expect("compile failed");
    let chunk = &value.as_function().unwrap().chunk;
    assert_eq!(chunk.len(), 7);
    assert_eq!(chunk[0], OpCode::Constant as u8);
    assert_eq!(chunk[1], 0);
    assert_eq!(chunk[2], OpCode::Constant as u8);
    assert_eq!(chunk[3], 1);
    assert_eq!(chunk[4], OpCode::Add as u8);
    assert_eq!(chunk[5], OpCode::Pop as u8);
    assert_eq!(chunk[6], OpCode::Return as u8);
    assert_eq!(chunk.num_constants(), 2);
    assert_eq!(*chunk.get_constant(0), Value::Number(3.0));
    assert_eq!(*chunk.get_constant(1), Value::Number(2.0));
}

#[test]
fn test_print_compiler() {
    let source = "print 3 + 2;";
    let value = compile(source).expect("compile failed");
    let chunk = &value.as_function().unwrap().chunk;
    assert_eq!(chunk.len(), 7);
    assert_eq!(chunk[0], OpCode::Constant as u8);
    assert_eq!(chunk[1], 0); // 3
    assert_eq!(chunk[2], OpCode::Constant as u8);
    assert_eq!(chunk[3], 1); // 3
    assert_eq!(chunk[4], OpCode::Add as u8);
    assert_eq!(chunk[5], OpCode::Print as u8);
    assert_eq!(chunk[6], OpCode::Return as u8);
    assert_eq!(chunk.num_constants(), 2);
    assert_eq!(*chunk.get_constant(0), Value::Number(3.0));
    assert_eq!(*chunk.get_constant(1), Value::Number(2.0));
}

#[test]
fn test_assigment() {
    let source = "var a; a = 2; print a;";
    let value = compile(source).expect("compile failed");
    let chunk = &value.as_function().unwrap().chunk;
    chunk.dissemble("assignment");
    assert_eq!(chunk.len(), 14);
    assert_eq!(chunk[0], OpCode::Nil as u8); // nil is the default value
    assert_eq!(chunk[1], OpCode::Constant as u8);
    assert_eq!(chunk[2], 0); // 'a'
    assert_eq!(chunk[3], OpCode::DefineGlobal as u8);
    assert_eq!(chunk[4], 0); // 'a'
    assert_eq!(chunk[5], OpCode::Constant as u8);
    assert_eq!(chunk[6], 1); // number 2
    assert_eq!(chunk[7], OpCode::SetGlobal as u8);
    assert_eq!(chunk[8], 0); // 'a'
    assert_eq!(chunk[9], OpCode::Pop as u8); // ??
    assert_eq!(chunk[10], OpCode::GetGlobal as u8);
    assert_eq!(chunk[11], 0); // 'a'
    assert_eq!(chunk[12], OpCode::Print as u8);
    assert_eq!(chunk[13], OpCode::Return as u8);

    assert_eq!(chunk.num_constants(), 2);
    assert_eq!(*chunk.get_constant(0).to_string(), "a".to_string());
    assert_eq!(*chunk.get_constant(1), Value::Number(2.0));
}

#[test]
fn test_local_variable() {
    let source = "{ var a = 2; print a; }";
    let value = compile(source).expect("compile failed");
    let chunk = &value.as_function().unwrap().chunk;
    chunk.dissemble("local variable");
    assert_eq!(chunk.len(), 7);
    assert_eq!(chunk[0], OpCode::Constant as u8);
    assert_eq!(chunk[1], 0); // number 2
    assert_eq!(chunk[2], OpCode::GetLocal as u8);
    assert_eq!(chunk[3], 0); // stack item 0
    assert_eq!(chunk[4], OpCode::Print as u8);
    assert_eq!(chunk[5], OpCode::Pop as u8);
    assert_eq!(chunk[6], OpCode::Return as u8);
}

#[test]
fn test_if_statement() {
    let source = "if (true) { print 1; }";
    let value = compile(source).expect("compile failed");
    let chunk = &value.as_function().unwrap().chunk;
    chunk.dissemble("test_if_statement");
    assert_eq!(chunk.len(), 14);
    assert_eq!(chunk[0], OpCode::Constant as u8);
    assert_eq!(chunk[1], 0); // true
    assert_eq!(chunk[2], OpCode::JumpIfFalse as u8);
    assert_eq!(chunk[3], 0); // high byte of jump offset
    assert_eq!(chunk[4], 7); // jump to 12
    assert_eq!(chunk[5], OpCode::Pop as u8);
    assert_eq!(chunk[6], OpCode::Constant as u8);
    assert_eq!(chunk[7], 1); // number 1
    assert_eq!(chunk[8], OpCode::Print as u8);
    assert_eq!(chunk[9], OpCode::Jump as u8);
    assert_eq!(chunk[10], 0); // high byte of jump offset
    assert_eq!(chunk[11], 1); // jump to 13
    assert_eq!(chunk[12], OpCode::Pop as u8);
    assert_eq!(chunk[13], OpCode::Return as u8);
}

#[test]
fn test_while_statement() {
    let source = "var a = 1; while (a < 3) { a = a + 1; }";
    let value = compile(source).expect("compile failed");
    let chunk = &value.as_function().unwrap().chunk;
    chunk.dissemble("test_while_statement");
    assert_eq!(chunk.len(), 28);
}
