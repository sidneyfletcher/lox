mod scanner;
mod types;
mod vm;

use crate::types::OpCode;
use crate::types::Value;
use crate::vm::InterpretResult;

fn main() {
    let mut chunk = vm::Chunk::new();
    chunk.write_constant(Value::Double(1.2), 1);
    chunk.write_constant(Value::Double(3.4), 1);
    chunk.write(OpCode::Add, 1);
    chunk.write(OpCode::Negate, 1);
    chunk.write_constant(Value::Double(4.6), 1);
    chunk.write(OpCode::Divide, 1);
    chunk.write(OpCode::Return, 1);

    let mut vm = vm::VM::new(&chunk);
    let result = vm.interpret();
    match result {
        InterpretResult::Ok(val) => println!("Ok {:?}", val),
        InterpretResult::CompileError => println!("Compile error"),
        InterpretResult::RuntimeError => println!("Runtime error"),
    }
}

// unit tests for Scanner

#[cfg(test)]
mod tests {
    use crate::scanner::scan;
    use crate::types::Token;

    #[test]
    fn test_scan_tokens() {
        let tokens: Vec<Token> = scan("var a = 1.2;").collect();
        assert_eq!(tokens.len(), 6);
        assert_eq!(tokens[0], Token::Var { line: 1 });
        assert_eq!(
            tokens[1],
            Token::Identifier {
                line: 1,
                value: "a"
            }
        );
        assert_eq!(tokens[2], Token::Equal { line: 1 });
        assert_eq!(
            tokens[3],
            Token::Number {
                line: 1,
                value: 1.2
            }
        );
        assert_eq!(tokens[4], Token::Semicolon { line: 1 });
        assert_eq!(tokens[5], Token::Eof { line: 1 });
    }

    #[test]
    fn test_scan_tokens2() {
        let tokens: Vec<Token> = scan("var a = 1.2; var b = 3.4;").collect();
        assert_eq!(tokens.len(), 11);
        assert_eq!(tokens[0], Token::Var { line: 1 });
        assert_eq!(
            tokens[1],
            Token::Identifier {
                line: 1,
                value: "a"
            }
        );
        assert_eq!(tokens[2], Token::Equal { line: 1 });
        assert_eq!(
            tokens[3],
            Token::Number {
                line: 1,
                value: 1.2
            }
        );
        assert_eq!(tokens[4], Token::Semicolon { line: 1 });
        assert_eq!(tokens[5], Token::Var { line: 1 });
        assert_eq!(
            tokens[6],
            Token::Identifier {
                line: 1,
                value: "b"
            }
        );
        assert_eq!(tokens[7], Token::Equal { line: 1 });
        assert_eq!(
            tokens[8],
            Token::Number {
                line: 1,
                value: 3.4
            }
        );
        assert_eq!(tokens[9], Token::Semicolon { line: 1 });
        assert_eq!(tokens[10], Token::Eof { line: 1 });
    }

    #[test]
    fn test_string_scanner() {
        let tokens: Vec<Token> = scan("\"hello\"").collect();
        assert_eq!(tokens.len(), 2);
        assert_eq!(
            tokens[0],
            Token::String {
                line: 1,
                value: "hello"
            }
        );
        assert_eq!(tokens[1], Token::Eof { line: 1 });
    }

    #[test]
    fn test_scan_tokens3() {
        let tokens: Vec<Token> = scan("a <= 1; var c = a + b;").collect();
        println!("{:?}", tokens);
        assert_eq!(tokens.len(), 12);
        assert_eq!(
            tokens[0],
            Token::Identifier {
                line: 1,
                value: "a"
            }
        );
        assert_eq!(tokens[1], Token::LessEqual { line: 1 });
        assert_eq!(
            tokens[2],
            Token::Number {
                line: 1,
                value: 1.0
            }
        );
        assert_eq!(tokens[3], Token::Semicolon { line: 1 });
        assert_eq!(tokens[4], Token::Var { line: 1 });
        assert_eq!(
            tokens[5],
            Token::Identifier {
                line: 1,
                value: "c"
            }
        );
        assert_eq!(tokens[6], Token::Equal { line: 1 });
        assert_eq!(
            tokens[7],
            Token::Identifier {
                line: 1,
                value: "a"
            }
        );
        assert_eq!(tokens[8], Token::Plus { line: 1 });
        assert_eq!(
            tokens[9],
            Token::Identifier {
                line: 1,
                value: "b"
            }
        );
        assert_eq!(tokens[10], Token::Semicolon { line: 1 });
        assert_eq!(tokens[11], Token::Eof { line: 1 });

    }

    // #[test]
    // fn test_compiler() {
    //     let tokens = scan("var a = 1.2; var b = 3.4;"));
    //     let chunk = compile(&tokens);
    //     assert_eq!(chunk.code.len(), 10);
    //     assert_eq!(chunk.constants.len(), 2);
    //     assert_eq!(chunk.constants[0], Value::Double(1.2));
    //     assert_eq!(chunk.constants[1], Value::Double(3.4));
    // }
}
