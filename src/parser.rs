use crate::compiler::Compiler;
use crate::scanner::Scanner;
use crate::types::CompileError;
use crate::types::OpCode;
use crate::types::Precedence;
use crate::types::Token;
use crate::types::TokenKind;
use crate::types::Value;

pub(crate) trait Parser {
    fn end(&mut self) -> Result<(), CompileError>;
    fn program(&mut self) -> Result<(), CompileError>;
}

impl Parser for Compiler<'_> {
    // program -> declaration* EOF ;
    fn program(&mut self) -> Result<(), CompileError> {
        while !self.peek().matches(TokenKind::Eof) {
            self.declaration()?;
        }
        self.end()
    }

    fn end(&mut self) -> Result<(), CompileError> {
        let token = self.next();
        if token.kind() != &TokenKind::Eof {
            return Err(self.error("Expect end of expression."));
        }
        self.emit_op(OpCode::Return);

        Ok(())
    }
}

impl<'a> Compiler<'a> {
    fn next(&mut self) -> Token<'a> {
        let token = self.scanner.next().unwrap();
        println!("token: {:?}", token);
        self.line = token.line();
        token
    }

    fn peek(&mut self) -> &TokenKind<'a> {
        let token = self.scanner.peek().unwrap();
        &token.kind()
    }

    fn error(&self, message: &str) -> CompileError {
        CompileError::ParseError(message.into())
    }

    pub fn end(&mut self) -> Result<(), CompileError> {
        let token = self.next();
        if token.kind() != &TokenKind::Eof {
            return Err(self.error("Expect end of expression."));
        }
        self.emit_op(OpCode::Return);
        Ok(())
    }

    // consume the current token if it matches kind, otherwise return an error
    pub fn consume(&mut self, kind: TokenKind<'a>, message: &str) -> Result<(), CompileError> {
        if self.peek().matches(kind) {
            self.next();
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    // declaration    → classDecl | funDecl | varDecl | statement ;
    pub fn declaration(&mut self) -> Result<(), CompileError> {
        match self.peek() {
            TokenKind::Class => self.class_declaration(),
            TokenKind::Fun => self.function_declaration(),
            TokenKind::Var => self.var_declaration(),
            _ => self.statement(),
        }
    }

    // classDecl → "class" IDENTIFIER ( "<" IDENTIFIER )? "{" function* "}" ;
    fn class_declaration(&mut self) -> Result<(), CompileError> {
        todo!("class");
    }

    // funDecl → "fun" function ;
    fn function_declaration(&mut self) -> Result<(), CompileError> {
        todo!("function");
    }

    // varDecl → "var" IDENTIFIER ( "=" expression )? ";" ;
    fn var_declaration(&mut self) -> Result<(), CompileError> {
        self.consume(TokenKind::Var, "Expect 'var' keyword.")?;

        let global = self.parse_variable("Expect variable name.")?;

        if self.peek().matches(TokenKind::Equal) {
            self.next();
            self.expression()?;
        } else {
            self.emit_op(OpCode::Nil);
        }

        self.consume(
            TokenKind::Semicolon,
            "Expect ';' after variable declaration.",
        )?;

        self.emit_op(OpCode::DefineGlobal);
        self.emit_ref(global);

        Ok(())
    }

    fn parse_variable(&mut self, message: &str) -> Result<u8, CompileError> {
        match self.next().kind() {
            TokenKind::Identifier(name) => Ok(self.emit_string(name)),
            _ => Err(self.error(message)),
        }
    }

    fn variable(&mut self, can_assign: bool) -> Result<(), CompileError> {
        let name = self.parse_variable("Expect variable name.")?;
        if can_assign && self.peek().matches(TokenKind::Equal) {
            self.next();
            self.expression()?;
            self.emit_op(OpCode::SetGlobal);
            self.emit_ref(name);
        } else {
            self.emit_op(OpCode::GetGlobal);
            self.emit_ref(name);
        }
        Ok(())
    }

    // statement -> expr_stmt | print_stmt
    fn statement(&mut self) -> Result<(), CompileError> {
        match self.peek() {
            TokenKind::Print => self.print_statement(),
            _ => self.expression_statement(),
        }
    }

    // print_stmt -> "print" expression ";"
    pub fn print_statement(&mut self) -> Result<(), CompileError> {
        self.next(); // consume print
        self.expression()?;
        self.consume(TokenKind::Semicolon, "Expect ';' after value.")?;
        self.emit_op(OpCode::Print);
        Ok(())
    }

    // expr_stmt -> expression ";"
    pub fn expression_statement(&mut self) -> Result<(), CompileError> {
        self.expression()?;
        self.consume(TokenKind::Semicolon, "Expect ';' after value.")?;
        self.emit_op(OpCode::Pop);
        Ok(())
    }

    fn expression(&mut self) -> Result<(), CompileError> {
        println!("expression");
        self.expression_with_precedence(Precedence::Assignment)
    }

    // A Pratt parser deals with left recursion by throwing a loop into the recursive descent.
    // So we parse 1 + 2 * 3 with a loop, checking which one has higher precedence.
    fn expression_with_precedence(&mut self, precedence: Precedence) -> Result<(), CompileError> {
        let can_assign = precedence <= Precedence::Assignment;
        match self.peek() {
            TokenKind::LeftParen => {
                self.next(); // consume '('
                self.expression()?;
                self.consume(TokenKind::RightParen, "Expect ')' after expression.")?;
            }
            TokenKind::Minus | TokenKind::Bang => {
                self.unary(can_assign)?;
            }
            TokenKind::Number(_) => {
                self.number(can_assign)?;
            }
            TokenKind::String(_) => {
                self.string(can_assign)?;
            }
            TokenKind::Identifier(_) => {
                self.variable(can_assign)?;
            }
            TokenKind::True | TokenKind::False | TokenKind::Nil => {
                self.literal(can_assign)?;
            }
            _ => {
                return Err(self.error("Expect expression."));
            }
        }

        loop {
            let (left, _right) = match self.peek() {
                TokenKind::Plus | TokenKind::Minus => {
                    self.binary(can_assign)?;
                    // just use a dummy TokenKind to avoid borrow
                    self.infix_precedence(&TokenKind::Plus)
                }
                TokenKind::Slash | TokenKind::Star => {
                    self.binary(can_assign)?;
                    // just use a dummy TokenKind to avoid borrow
                    self.infix_precedence(&TokenKind::Slash)
                }
                TokenKind::EqualEqual
                | TokenKind::BangEqual
                | TokenKind::Greater
                | TokenKind::GreaterEqual
                | TokenKind::Less
                | TokenKind::LessEqual => {
                    self.comparison(can_assign)?;
                    // just use a dummy TokenKind to avoid borrow
                    self.infix_precedence(&TokenKind::EqualEqual)
                }
                _ => {
                    break;
                }
            };

            if left < precedence {
                break;
            }
        }
        Ok(())
    }

    fn infix_precedence(&self, kind: &TokenKind) -> (Precedence, Precedence) {
        match kind {
            TokenKind::EqualEqual
            | TokenKind::BangEqual
            | TokenKind::Greater
            | TokenKind::GreaterEqual
            | TokenKind::Less
            | TokenKind::LessEqual => (Precedence::Equality, Precedence::Comparison),
            TokenKind::Plus | TokenKind::Minus => (Precedence::Term, Precedence::Factor),
            TokenKind::Star | TokenKind::Slash => (Precedence::Factor, Precedence::Unary),
            _ => (Precedence::None, Precedence::None),
        }
    }

    // number -> NUMBER
    fn number<'s>(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let token = self.next();
        if let TokenKind::Number(literal) = token.kind() {
            let value = literal.parse::<f64>().expect("Invalid number literal");
            self.emit_constant(Value::Number(value));
            Ok(())
        } else {
            Err(self.error("Expected number. "))
        }
    }

    // string -> STRING
    fn string<'s>(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let token = self.next();
        if let TokenKind::String(value) = token.kind() {
            self.emit_string(&value[1..value.len() - 1]);
            Ok(())
        } else {
            Err(self.error("Expected string."))
        }
    }

    // literal -> "nil" | "true" | "false"
    fn literal<'s>(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let token = self.next();
        match token.kind() {
            TokenKind::False => self.emit_op(OpCode::False),
            TokenKind::Nil => self.emit_op(OpCode::Nil),
            TokenKind::True => self.emit_op(OpCode::True),
            _ => return Err(self.error("Expected literal.")),
        }
        Ok(())
    }

    fn unary(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let token = self.next();
        self.expression_with_precedence(Precedence::Unary)?;
        match token.kind() {
            TokenKind::Minus => self.emit_op(OpCode::Negate),
            TokenKind::Bang => self.emit_op(OpCode::Not),
            _ => return Err(self.error("Expected unary operator.")),
        }
        Ok(())
    }

    fn binary(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let token = self.next();
        let (_left, right) = self.infix_precedence(token.kind());
        self.expression_with_precedence(right)?;
        match token.kind() {
            TokenKind::Plus => self.emit_op(OpCode::Add),
            TokenKind::Minus => self.emit_op(OpCode::Subtract),
            TokenKind::Star => self.emit_op(OpCode::Multiply),
            TokenKind::Slash => self.emit_op(OpCode::Divide),
            TokenKind::EqualEqual => self.emit_op(OpCode::Equal),
            TokenKind::BangEqual => {
                self.emit_op(OpCode::Equal);
                self.emit_op(OpCode::Not)
            }
            TokenKind::Greater => self.emit_op(OpCode::Greater),
            TokenKind::GreaterEqual => {
                self.emit_op(OpCode::Less);
                self.emit_op(OpCode::Not)
            }
            TokenKind::Less => self.emit_op(OpCode::Less),
            TokenKind::LessEqual => {
                self.emit_op(OpCode::Greater);
                self.emit_op(OpCode::Not)
            }
            _ => return Err(self.error("Expected binary operator.")),
        }
        Ok(())
    }

    fn comparison(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let operator = self.next();
        let (_left, right) = self.infix_precedence(operator.kind());
        self.expression_with_precedence(right)?;
        match operator.kind() {
            TokenKind::EqualEqual => self.emit_op(OpCode::Equal),
            TokenKind::BangEqual => {
                self.emit_op(OpCode::Equal);
                self.emit_op(OpCode::Not);
            }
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
            _ => unreachable!(),
        }
        Ok(())
    }
}

#[test]
fn test_expression_parse() {
    let scanner = Scanner::new("1 + 2 * 3").peekable();
    let mut compiler = Compiler::new(scanner);
    compiler.expression().expect("Failed to parse expression.");
    compiler.end().expect("Failed to end compilation.");
    // assert_eq!(compiler.chunk.code, vec![OpCode::Constant(0), OpCode::Constant(1), OpCode::Multiply, OpCode::Constant(2), OpCode::Add]);
    // assert_eq!(chunk.constants, vec![Value::Number(1.0), Value::Number(2.0), Value::Number(3.0)]);
}
