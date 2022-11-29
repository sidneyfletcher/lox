use crate::compiler::Compiler;
use crate::scanner::Scanner;
use crate::types::CompileError;
use crate::types::OpCode;
use crate::types::Precedence;
use crate::types::Token;
use crate::types::TokenKind;
use crate::types::Value;

pub(crate) trait Parser {
    fn expression(&mut self) -> Result<(), CompileError>;
    fn end(&mut self) -> Result<(), CompileError>;
}

type ParseFn<'a> = fn(&mut Compiler<'a>, bool) -> Result<(), CompileError>;
struct ParseRule<'a> {
    prefix: Option<ParseFn<'a>>,
    infix: Option<ParseFn<'a>>,
    precedence: Precedence,
}

impl<'a> From<&TokenKind<'a>> for ParseRule<'a> {
    fn from(token: &TokenKind<'a>) -> Self {
        match token {
            TokenKind::LeftParen => ParseRule {
                prefix: Some(Compiler::grouping),
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::RightParen => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::LeftBrace => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::RightBrace => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Comma => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Dot => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Minus => ParseRule {
                prefix: Some(Compiler::unary),
                infix: Some(Compiler::binary),
                precedence: Precedence::Term,
            },
            TokenKind::Plus => ParseRule {
                prefix: None,
                infix: Some(Compiler::binary),
                precedence: Precedence::Term,
            },
            TokenKind::Semicolon => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Slash => ParseRule {
                prefix: None,
                infix: Some(Compiler::binary),
                precedence: Precedence::Factor,
            },
            TokenKind::Star => ParseRule {
                prefix: None,
                infix: Some(Compiler::binary),
                precedence: Precedence::Factor,
            },
            TokenKind::Bang => ParseRule {
                prefix: Some(Compiler::unary),
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::BangEqual => ParseRule {
                prefix: None,
                infix: Some(Compiler::binary),
                precedence: Precedence::Equality,
            },
            TokenKind::Equal => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::EqualEqual => ParseRule {
                prefix: None,
                infix: Some(Compiler::binary),
                precedence: Precedence::Equality,
            },
            TokenKind::Greater => ParseRule {
                prefix: None,
                infix: Some(Compiler::binary),
                precedence: Precedence::Comparison,
            },
            TokenKind::GreaterEqual => ParseRule {
                prefix: None,
                infix: Some(Compiler::binary),
                precedence: Precedence::Comparison,
            },
            TokenKind::Less => ParseRule {
                prefix: None,
                infix: Some(Compiler::binary),
                precedence: Precedence::Comparison,
            },
            TokenKind::LessEqual => ParseRule {
                prefix: None,
                infix: Some(Compiler::binary),
                precedence: Precedence::Comparison,
            },
            TokenKind::Identifier(_) => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::String(_) => ParseRule {
                prefix: Some(Compiler::string),
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Number(_) => ParseRule {
                prefix: Some(Compiler::number),
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::And => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Class => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Else => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::False => ParseRule {
                prefix: Some(Compiler::literal),
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::For => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Fun => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::If => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Nil => ParseRule {
                prefix: Some(Compiler::literal),
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Or => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Print => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Return => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Super => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::This => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::True => ParseRule {
                prefix: Some(Compiler::literal),
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Var => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::While => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Eof => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::UnexpectedCharacter(_) => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::UnterminatedComment => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::UnterminatedString => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
        }
    }
}

impl Parser for Compiler<'_> {
    fn expression(&mut self) -> Result<(), CompileError> {
        println!("expression");
        self.parse_precedence(Precedence::Assignment)?;
        Ok(())
    }

    fn end(&mut self) -> Result<(), CompileError> {
        let token = self.next();
        if token.kind() != &TokenKind::Eof {
            return Err(self.error("Expect end of expression."));
        }
        // self.compiler.end();

        Ok(())
    }
}

impl<'a> Compiler<'a> {
    fn next(&mut self) -> Token<'a> {
        let token = self.scanner.next().unwrap();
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
        // self.compiler.end();
        Ok(())
    }

    pub fn consume(&mut self, kind: TokenKind<'a>, message: &str) -> Result<(), CompileError> {
        if self.peek().matches(kind) {
            self.next();
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    pub fn statement(&mut self) -> Result<(), CompileError> {
        if self.peek().matches(TokenKind::Print) {
            self.print_statement()
        } else {
            self.expression_statement()
        }
    }

    pub fn print_statement(&mut self) -> Result<(), CompileError> {
        self.next();
        self.expression()?;
        self.consume(TokenKind::Semicolon, "Expect ';' after value.")?;
        self.emit_op(OpCode::Print);
        Ok(())
    }

    pub fn expression_statement(&mut self) -> Result<(), CompileError> {
        self.expression()?;
        self.consume(TokenKind::Semicolon, "Expect ';' after value.")?;
        self.emit_op(OpCode::Pop);
        Ok(())
    }

    fn parse_precedence(&mut self, precedence: Precedence) -> Result<(), CompileError> {
        println!("parse_precedence");
        let can_assign = precedence <= Precedence::Assignment;
        let mut rule = ParseRule::from(self.peek());
        let prefix = rule
            .prefix
            .ok_or_else(|| self.error("Expect expression."))?;
        prefix(self, can_assign)?;
        rule = ParseRule::from(self.peek());

        while precedence <= rule.precedence {
            let infix = rule
                .infix
                .ok_or_else(|| self.error("Expect expression."))?;
            infix(self, can_assign)?;
            rule = ParseRule::from(self.peek());
        }

        Ok(())
    }

    fn number<'s>(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        println!("number");
        let token = self.next();
        if let TokenKind::Number(value) = token.kind() {
            self.emit_constant(Value::Number(*value));
            Ok(())
        } else {
            Err(self.error("Expected number. "))
        }
    }

    fn string<'s>(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let token = self.next();
        if let TokenKind::String(value) = token.kind() {
            self.emit_string(value);
            Ok(())
        } else {
            Err(self.error("Expected string."))
        }
    }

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

    fn grouping<'s>(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        println!("grouping");
        self.next(); // consume '('
        self.expression()?;
        self.consume(TokenKind::RightParen, "Expect ')' after expression.")?;
        Ok(())
    }

    fn unary(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let token = self.next();
        self.parse_precedence(Precedence::Unary)?;
        match token.kind() {
            TokenKind::Minus => self.emit_op(OpCode::Negate),
            TokenKind::Bang => self.emit_op(OpCode::Not),
            _ => return Err(self.error("Expected unary operator.")),
        }
        Ok(())
    }

    fn binary(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        println!("binary");
        let token = self.next();
        let rule = ParseRule::from(token.kind());
        self.parse_precedence(rule.precedence.increase())?;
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
}
