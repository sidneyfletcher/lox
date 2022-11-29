mod compiler;
mod dis;
mod parser;
mod scanner;
mod types;
mod vm;

use std::io;
use std::env;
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
                match vm::interpret(chunk) {
                    types::InterpretResult::Ok(a) => println!("{}", a),
                    types::InterpretResult::CompileError(e) => println!("{:?}", e),
                    types::InterpretResult::RuntimeError => println!("runtime error"),
                }
            }
        }
        _ => {
            println!("Usage: rlox [script]");
        }
    }
}

// unit tests for Scanner

#[cfg(test)]
mod tests {
    use string_interner::StringInterner;

    use crate::compiler::compile;
    use crate::scanner::scan;
    use crate::types::InterpretResult;
    use crate::types::OpCode;
    use crate::types::Token;
    use crate::types::TokenKind;
    use crate::types::Value;
    use crate::vm::Chunk;
    use crate::vm;

    #[test]
    fn test_vm_simple() {
        let mut chunk = Chunk::new();
        chunk.write_constant(Value::Number(1.2), 1);
        chunk.write_constant(Value::Number(3.4), 1);
        chunk.write_op(OpCode::Add, 1);
        chunk.write_op(OpCode::Negate, 1);
        chunk.write_constant(Value::Number(4.6), 1);
        chunk.write_op(OpCode::Divide, 1);
        chunk.write_op(OpCode::Return, 1);

        let result = vm::interpret(chunk);
        assert_eq!(result, InterpretResult::Ok(Value::Number(-1.0)));
    }

    #[test]
    fn test_scan_tokens() {
        let tokens: Vec<Token> = scan("var a = 1.2;").collect();
        assert_eq!(tokens.len(), 6);
        assert_eq!(tokens[0].kind(), TokenKind::Var);
        assert_eq!(tokens[1].kind(), TokenKind::Identifier("a"));
        assert_eq!(tokens[2].kind(), TokenKind::Equal);
        assert_eq!(tokens[3].kind(), TokenKind::Number(1.2));
        assert_eq!(tokens[4].kind(), TokenKind::Semicolon);
        assert_eq!(tokens[5].kind(), TokenKind::Eof);
    }

    #[test]
    fn test_scan_tokens2() {
        let tokens: Vec<Token> = scan("var a = 1.2; var b = 3.4;").collect();
        assert_eq!(tokens.len(), 11);
        assert_eq!(tokens[0].kind(), TokenKind::Var);
        assert_eq!(tokens[1].kind(), TokenKind::Identifier("a"));
        assert_eq!(tokens[2].kind(), TokenKind::Equal);
        assert_eq!(tokens[3].kind(), TokenKind::Number(1.2));
        assert_eq!(tokens[4].kind(), TokenKind::Semicolon);
        assert_eq!(tokens[5].kind(), TokenKind::Var);
        assert_eq!(tokens[6].kind(), TokenKind::Identifier("b"));
        assert_eq!(tokens[7].kind(), TokenKind::Equal);
        assert_eq!(tokens[8].kind(), TokenKind::Number(3.4));
        assert_eq!(tokens[9].kind(), TokenKind::Semicolon);
        assert_eq!(tokens[10].kind(), TokenKind::Eof);
    }

    #[test]
    fn test_string_scanner() {
        let tokens: Vec<Token> = scan("\"hello\"").collect();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind(), TokenKind::String("hello"));
        assert_eq!(tokens[1].kind(), TokenKind::Eof);
    }

    #[test]
    fn test_scan_tokens3() {
        let tokens: Vec<Token> = scan("a <= 1; var c = a + b;").collect();
        println!("{:?}", tokens);
        assert_eq!(tokens.len(), 12);
        assert_eq!(tokens[0].kind(), TokenKind::Identifier("a"));
        assert_eq!(tokens[1].kind(), TokenKind::LessEqual);
        assert_eq!(tokens[2].kind(), TokenKind::Number(1.0));
        assert_eq!(tokens[3].kind(), TokenKind::Semicolon);
        assert_eq!(tokens[4].kind(), TokenKind::Var);
        assert_eq!(tokens[5].kind(), TokenKind::Identifier("c"));
        assert_eq!(tokens[6].kind(), TokenKind::Equal);
        assert_eq!(tokens[7].kind(), TokenKind::Identifier("a"));
        assert_eq!(tokens[8].kind(), TokenKind::Plus);
        assert_eq!(tokens[9].kind(), TokenKind::Identifier("b"));
        assert_eq!(tokens[10].kind(), TokenKind::Semicolon);
        assert_eq!(tokens[11].kind(), TokenKind::Eof);
    }

    #[test]
    fn test_compiler() {
        let source = "3 + 2";
        let chunk = compile(source).expect("compile failed");
        assert_eq!(chunk.len(), 6);
        assert_eq!(chunk[0], OpCode::Constant as u8);
        assert_eq!(chunk[1], 0);
        assert_eq!(chunk[2], OpCode::Constant as u8);
        assert_eq!(chunk[3], 1);
        assert_eq!(chunk[4], OpCode::Add as u8);
        assert_eq!(chunk[5], OpCode::Return as u8);
        let constants = chunk.constants();
        assert_eq!(constants.len(), 2);
        assert_eq!(constants[0], Value::Number(3.0));
        assert_eq!(constants[1], Value::Number(2.0));
    }
}
