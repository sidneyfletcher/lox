use crate::compiler::Compiler;
use crate::scanner::Scanner;
use crate::types::CompileError;
use crate::types::OpCode;
use crate::types::Precedence;
use crate::types::Token;
use crate::types::TokenKind;
use crate::types::Value;

use std::iter::Peekable;

pub struct Parser<'a> {
    scanner: Peekable<Scanner<'a>>,
    pub compiler: Compiler,
}

type ParseFn<'a> = fn(&mut Parser<'a>, bool) -> Result<(), CompileError>;
struct ParseRule<'a> {
    prefix: Option<ParseFn<'a>>,
    infix: Option<ParseFn<'a>>,
    precedence: Precedence,
}

impl<'a> From<&TokenKind<'a>> for ParseRule<'a> {
    fn from(token: &TokenKind<'a>) -> Self {
        match token {
            TokenKind::LeftParen => ParseRule {
                prefix: Some(Parser::grouping),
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
                prefix: Some(Parser::unary),
                infix: Some(Parser::binary),
                precedence: Precedence::Term,
            },
            TokenKind::Plus => ParseRule {
                prefix: None,
                infix: Some(Parser::binary),
                precedence: Precedence::Term,
            },
            TokenKind::Semicolon => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Slash => ParseRule {
                prefix: None,
                infix: Some(Parser::binary),
                precedence: Precedence::Factor,
            },
            TokenKind::Star => ParseRule {
                prefix: None,
                infix: Some(Parser::binary),
                precedence: Precedence::Factor,
            },
            TokenKind::Bang => ParseRule {
                prefix: Some(Parser::unary),
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::BangEqual => ParseRule {
                prefix: None,
                infix: Some(Parser::binary),
                precedence: Precedence::Equality,
            },
            TokenKind::Equal => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::EqualEqual => ParseRule {
                prefix: None,
                infix: Some(Parser::binary),
                precedence: Precedence::Equality,
            },
            TokenKind::Greater => ParseRule {
                prefix: None,
                infix: Some(Parser::binary),
                precedence: Precedence::Comparison,
            },
            TokenKind::GreaterEqual => ParseRule {
                prefix: None,
                infix: Some(Parser::binary),
                precedence: Precedence::Comparison,
            },
            TokenKind::Less => ParseRule {
                prefix: None,
                infix: Some(Parser::binary),
                precedence: Precedence::Comparison,
            },
            TokenKind::LessEqual => ParseRule {
                prefix: None,
                infix: Some(Parser::binary),
                precedence: Precedence::Comparison,
            },
            TokenKind::Identifier(_) => ParseRule {
                prefix: None,
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::String(_) => ParseRule {
                prefix: Some(Parser::string),
                infix: None,
                precedence: Precedence::None,
            },
            TokenKind::Number(_) => ParseRule {
                prefix: Some(Parser::number),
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
                prefix: Some(Parser::literal),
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
                prefix: Some(Parser::literal),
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
                prefix: Some(Parser::literal),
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

impl<'a> Parser<'a> {
    pub fn new(source: &'a str) -> Parser<'a> {
        let scanner = Scanner::new(source).peekable();
        let compiler = Compiler::new();
        Parser { scanner, compiler }
    }

    fn next(&mut self) -> Token<'a> {
        let token = self.scanner.next().unwrap();

        self.compiler.line = token.line();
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
        self.compiler.end();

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

    pub fn expression(&mut self) -> Result<(), CompileError> {
        println!("expression");
        self.parse_precedence(Precedence::Assignment)?;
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
            self.compiler.emit_constant(Value::Number(*value));
            Ok(())
        } else {
            Err(self.error("Expected number. "))
        }
    }

    fn string<'s>(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let token = self.next();
        if let TokenKind::String(value) = token.kind() {

            self.compiler.emit_string(value);
            Ok(())
        } else {
            Err(self.error("Expected string."))
        }
    }

    fn literal<'s>(&mut self, _can_assign: bool) -> Result<(), CompileError> {
        let token = self.next();
        match token.kind() {
            TokenKind::False => self.compiler.emit_op(OpCode::False),
            TokenKind::Nil => self.compiler.emit_op(OpCode::Nil),
            TokenKind::True => self.compiler.emit_op(OpCode::True),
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
            TokenKind::Minus => self.compiler.emit_op(OpCode::Negate),
            TokenKind::Bang => self.compiler.emit_op(OpCode::Not),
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
            TokenKind::Plus => self.compiler.emit_op(OpCode::Add),
            TokenKind::Minus => self.compiler.emit_op(OpCode::Subtract),
            TokenKind::Star => self.compiler.emit_op(OpCode::Multiply),
            TokenKind::Slash => self.compiler.emit_op(OpCode::Divide),
            TokenKind::EqualEqual => self.compiler.emit_op(OpCode::Equal),
            TokenKind::BangEqual => {
                self.compiler.emit_op(OpCode::Equal);
                self.compiler.emit_op(OpCode::Not)
            }
            TokenKind::Greater => self.compiler.emit_op(OpCode::Greater),
            TokenKind::GreaterEqual => {
                self.compiler.emit_op(OpCode::Less);
                self.compiler.emit_op(OpCode::Not)
            }
            TokenKind::Less => self.compiler.emit_op(OpCode::Less),
            TokenKind::LessEqual => {
                self.compiler.emit_op(OpCode::Greater);
                self.compiler.emit_op(OpCode::Not)
            }
            _ => return Err(self.error("Expected binary operator.")),
        }
        Ok(())
    }
}
