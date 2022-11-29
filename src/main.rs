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
                vm::interpret(chunk);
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
    use crate::compiler::compile;
    use crate::dis::dissemble;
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
        assert_eq!(result, InterpretResult::Ok);
    }

    #[test]
    fn test_scan_tokens() {
        let tokens: Vec<Token> = scan("var a = 1.2;").collect();
        assert_eq!(tokens.len(), 6);
        assert_eq!(tokens[0].kind(), TokenKind::Var);
        assert_eq!(tokens[1].kind(), TokenKind::Identifier("a"));
        assert_eq!(tokens[2].kind(), TokenKind::Equal);
        assert_eq!(tokens[3].kind(), TokenKind::Number("1.2"));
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
        assert_eq!(tokens[3].kind(), TokenKind::Number("1.2"));
        assert_eq!(tokens[4].kind(), TokenKind::Semicolon);
        assert_eq!(tokens[5].kind(), TokenKind::Var);
        assert_eq!(tokens[6].kind(), TokenKind::Identifier("b"));
        assert_eq!(tokens[7].kind(), TokenKind::Equal);
        assert_eq!(tokens[8].kind(), TokenKind::Number("3.4"));
        assert_eq!(tokens[9].kind(), TokenKind::Semicolon);
        assert_eq!(tokens[10].kind(), TokenKind::Eof);
    }

    #[test]
    fn test_string_scanner() {
        let tokens: Vec<Token> = scan("\"hello\"").collect();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind(), TokenKind::String("\"hello\""));
        assert_eq!(tokens[1].kind(), TokenKind::Eof);
    }

    #[test]
    fn test_scan_tokens3() {
        let tokens: Vec<Token> = scan("a <= 1; var c = a + b;").collect();
        println!("{:?}", tokens);
        assert_eq!(tokens.len(), 12);
        assert_eq!(tokens[0].kind(), TokenKind::Identifier("a"));
        assert_eq!(tokens[1].kind(), TokenKind::LessEqual);
        assert_eq!(tokens[2].kind(), TokenKind::Number("1"));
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
        let source = "3 + 2;";
        let chunk = compile(source).expect("compile failed");
        assert_eq!(chunk.len(), 7);
        assert_eq!(chunk[0], OpCode::Constant as u8);
        assert_eq!(chunk[1], 0);
        assert_eq!(chunk[2], OpCode::Constant as u8);
        assert_eq!(chunk[3], 1);
        assert_eq!(chunk[4], OpCode::Add as u8);
        assert_eq!(chunk[5], OpCode::Pop as u8);
        assert_eq!(chunk[6], OpCode::Return as u8);
        let constants = chunk.constants();
        assert_eq!(constants.len(), 2);
        assert_eq!(constants[0], Value::Number(3.0));
        assert_eq!(constants[1], Value::Number(2.0));
    }

    #[test]
    fn test_print_compiler() {
        let source = "print 3 + 2;";
        let chunk = compile(source).expect("compile failed");
        assert_eq!(chunk.len(), 7);
        assert_eq!(chunk[0], OpCode::Constant as u8);
        assert_eq!(chunk[1], 0);
        assert_eq!(chunk[2], OpCode::Constant as u8);
        assert_eq!(chunk[3], 1);
        assert_eq!(chunk[4], OpCode::Add as u8);
        assert_eq!(chunk[5], OpCode::Print as u8);
        assert_eq!(chunk[6], OpCode::Return as u8);
        let constants = chunk.constants();
        assert_eq!(constants.len(), 2);
        assert_eq!(constants[0], Value::Number(3.0));
        assert_eq!(constants[1], Value::Number(2.0));
    }

    #[test]
    fn test_assigment() {
        let source = "var a; a = 2; print a;";
        let tokens: Vec<Token> = scan(source).collect();
        println!("{:?}", tokens);
        let chunk = compile(source).expect("compile failed");
        dissemble(&chunk);
        assert_eq!(chunk.len(), 16);
        assert_eq!(chunk[0], OpCode::Constant as u8);
        assert_eq!(chunk[1], 0);
        assert_eq!(chunk[2], OpCode::Constant as u8);
        assert_eq!(chunk[3], 1);
        assert_eq!(chunk[4], OpCode::DefineGlobal as u8);
        assert_eq!(chunk[5], 1);
        assert_eq!(chunk[4], OpCode::Constant as u8);
        assert_eq!(chunk[5], 1);
        assert_eq!(chunk[6], OpCode::SetGlobal as u8);
        assert_eq!(chunk[7], 0);
        assert_eq!(chunk[8], OpCode::Constant as u8);
        assert_eq!(chunk[9], 2);
        assert_eq!(chunk[10], OpCode::SetGlobal as u8);
        assert_eq!(chunk[11], 0);
        assert_eq!(chunk[12], OpCode::GetGlobal as u8);
        assert_eq!(chunk[13], 0);
        assert_eq!(chunk[14], OpCode::Pop as u8);
        assert_eq!(chunk[15], OpCode::Return as u8);

        let constants = chunk.constants();
        assert_eq!(constants.len(), 2);
        assert_eq!(constants[0], Value::Number(1.0));
        assert_eq!(constants[1], Value::Number(2.0));
    }
}
