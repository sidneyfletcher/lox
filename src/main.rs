mod compiler;
mod gc;
mod parser;
mod scanner;
mod types;
mod vm;

use std::env;
use std::io;
use std::io::prelude::*;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args[..] {
        [_, ref file] => {
            let mut file = std::fs::File::open(file).unwrap();
            let mut source = String::new();
            file.read_to_string(&mut source).unwrap();
            let chunk = compiler::compile(&source).unwrap();
            vm::interpret(chunk);
        }
        [_] => {
            let stdin = io::stdin();
            let mut lines = stdin.lock().lines();
            loop {
                print!("> ");
                io::stdout().flush().unwrap();
                let line = match lines.next() {
                    Some(line) => line.unwrap(),
                    None => break,
                };
                let chunk = compiler::compile(&line).unwrap();
                vm::interpret(chunk);
            }
        }
        _ => {
            println!("Usage: rlox [script]");
        }
    }
}
