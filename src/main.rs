mod compiler;
mod gc;
mod parser;
mod scanner;
mod types;
mod vm;

use std::env;
use std::io;
use std::io::prelude::*;

use vm::VM;

use crate::compiler::Compiler;
use crate::types::InterpretError;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args[..] {
        [_, ref file] => {
            let mut file = std::fs::File::open(file).unwrap();
            let mut source = String::new();
            file.read_to_string(&mut source).unwrap();

            let func = match compiler::compile(&source) {
                Ok(func) => func,
                Err(InterpretError::CompileError {
                    message,
                    line,
                    start,
                }) => {
                    eprintln!(
                        "Compile error {:?} at line {} column {}",
                        message, line, start
                    );
                    return;
                }
                Err(InterpretError::RuntimeError) => unreachable!("Runtime error in compile"),
            };
            vm::interpret(func).unwrap();
        }
        [_] => {
            let stdin = io::stdin();
            let mut lines = stdin.lock().lines();
            let mut storage: Vec<String> = Vec::new();
            let mut vm = VM::new();
            loop {
                print!("> ");
                io::stdout().flush().unwrap();
                let line = match lines.next() {
                    Some(line) => {
                        storage.push(line.unwrap());
                        storage.pop().unwrap()
                    }
                    None => break,
                };
                let mut compiler = Compiler::new();
                let func = match compiler.compile(&line) {
                    Ok(func) => func,
                    Err(InterpretError::CompileError {
                        message,
                        line,
                        start,
                    }) => {
                        eprintln!(
                            "Compile error {:?} at line {} column {}",
                            message, line, start
                        );
                        break;
                    }
                    Err(InterpretError::RuntimeError) => unreachable!("Runtime error in compile"),
                };
                match vm.interpret(func) {
                    Ok(()) => (),
                    Err(InterpretError::RuntimeError) => {
                        eprintln!("Runtime error");
                        break;
                    }
                    Err(InterpretError::CompileError { .. }) => unreachable!("Compile error in interpret"),
                }
            }
        }
        _ => {
            println!("Usage: rlox [script]");
        }
    }
}
