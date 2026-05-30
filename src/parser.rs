use crate::compiler::Compiler;
use crate::error::CompileError;
use crate::error::InterpretError;
use crate::scanner::Token;
use crate::scanner::TokenKind;

type ParserResult = Result<(), InterpretError>;

pub(crate) trait Parser {
    fn program(&mut self) -> ParserResult;
    fn declaration(&mut self) -> ParserResult;
    fn statement(&mut self) -> ParserResult;
    fn expression(&mut self) -> ParserResult;
}

impl Parser for Compiler<'_> {
    // program -> declaration* EOF ;
    fn program(&mut self) -> ParserResult {
        while !self.peek().matches(TokenKind::Eof) {
            self.declaration()?;
        }
        self.end()
    }

    // declaration    → classDecl | funDecl | varDecl | statement ;
    fn declaration(&mut self) -> ParserResult {
        match self.peek() {
            TokenKind::Class => self.class_declaration(),
            TokenKind::Fun => self.function_declaration(),
            TokenKind::Var => self.var_declaration(),
            _ => self.statement(),
        }
    }

    // statement -> expr_stmt | print_stmt | block | while_stmt | if_stmt | return_stmt ;
    fn statement(&mut self) -> ParserResult {
        match self.peek() {
            TokenKind::Print => self.print_statement(),
            TokenKind::LeftBrace => self.block(),
            TokenKind::If => self.if_statement(),
            TokenKind::While => self.while_statement(),
            TokenKind::Return => self.return_statement(),
            TokenKind::For => self.for_statement(),
            _ => self.expression_statement(),
        }
    }

    fn expression(&mut self) -> ParserResult {
        self.expression_with_precedence(Precedence::Assignment)
    }
}

impl<'src> Compiler<'src> {
    fn next(&mut self) -> Token<'src> {
        self.scanner.next().unwrap()
    }

    fn peek(&mut self) -> &TokenKind<'src> {
        self.scanner.peek().unwrap()
    }

    pub fn end(&mut self) -> ParserResult {
        let token = self.next();
        if token.kind() != &TokenKind::Eof {
            panic!("Expect end of expression.");
        }
        self.emit_return();
        Ok(())
    }

    // consume the current token if it matches kind, otherwise return an error
    pub fn consume(&mut self, kind: TokenKind<'src>, message: CompileError) -> ParserResult {
        if self.peek().matches(kind) {
            self.next();
            Ok(())
        } else {
            self.error(message)
        }
    }

    // classDecl → "class" IDENTIFIER ( "<" IDENTIFIER )? "{" function* "}" ;
    fn class_declaration(&mut self) -> ParserResult {
        todo!("class");
    }

    // funDecl → "fun" function ;
    fn function_declaration(&mut self) -> ParserResult {
        println!("function declaration");
        if self.peek().matches(TokenKind::Fun) {
            self.next();
        }

        self.begin_scope();
        let token = self.next();
        println!("token: {:?}", token);
        let name = match token.kind() {
            TokenKind::Identifier(name) => *name,
            _ => return self.error(CompileError::MissingVariableName),
        };
        self.define_variable(name)?;
        self.start_frame(name);
        self.consume(TokenKind::LeftParen, CompileError::ExpectLeftParen)?;

        // parameterList
        let mut arity = 0;
        if !self.peek().matches(TokenKind::RightParen) {
            loop {
                arity += 1;
                if arity > 255 {
                    return self.error(CompileError::TooManyArguments);
                }

                // Compile the parameter's name.
                let token = self.next();
                let name = match token.kind() {
                    TokenKind::Identifier(name) => name,
                    _ => return self.error(CompileError::MissingVariableName),
                };
                self.define_variable(name)?;

                if !self.peek().matches(TokenKind::Comma) {
                    break;
                }
                self.next();
            }
        }
        self.consume(TokenKind::RightParen, CompileError::ExpectRightParen)?;
        self.consume(TokenKind::LeftBrace, CompileError::ExpectLeftBrace)?;
        self.block()?;

        self.end_scope();
        self.end_frame(arity);
        Ok(())
    }

    // varDecl → "var" IDENTIFIER ( "=" expression )? ";" ;
    fn var_declaration(&mut self) -> ParserResult {
        self.next(); // consume var

        let token = self.next();
        let name = match token.kind() {
            TokenKind::Identifier(name) => name,
            _ => return self.error(CompileError::MissingVariableName),
        };

        if self.peek().matches(TokenKind::Equal) {
            self.next();
            self.expression()?;
        } else {
            self.emit_nil();
        }

        self.consume(TokenKind::Semicolon, CompileError::ExpectSemicolon)?;

        self.define_variable(name)?;
        self.mark_initialized();

        Ok(())
    }

    // print_stmt -> "print" expression ";"
    pub fn print_statement(&mut self) -> ParserResult {
        self.next(); // consume print
        self.expression()?;
        self.consume(TokenKind::Semicolon, CompileError::ExpectSemicolon)?;
        self.emit_print();
        Ok(())
    }

    // expr_stmt -> expression ";"
    pub fn expression_statement(&mut self) -> ParserResult {
        self.expression()?;
        self.consume(TokenKind::Semicolon, CompileError::ExpectSemicolon)?;
        self.emit_pop();
        Ok(())
    }

    // TODO: figure out how to better factor this into compiler/parser
    // if_stmt -> "if" "(" expression ")" statement ( "else" statement )?
    pub fn if_statement(&mut self) -> ParserResult {
        self.next(); // consume if
        self.consume(TokenKind::LeftParen, CompileError::ExpectLeftParen)?;

        // condition
        self.expression()?;
        self.consume(TokenKind::RightParen, CompileError::ExpectRightParen)?;

        // then branch
        let then_jump = self.start_jump_if_false();
        // if we don't jump, pop the condition
        self.emit_pop();
        // compile the then branch
        self.statement()?;
        // jump over the else branch
        let else_jump = self.start_jump();

        // else branch
        self.end_jump(then_jump);
        // where we jump if FALSE
        self.emit_pop();

        // compile the else branch
        if self.peek().matches(TokenKind::Else) {
            self.next();
            self.statement()?;
        }

        // where we jump if TRUE
        self.end_jump(else_jump);

        Ok(())
    }

    // block          → "{" declaration* "}" ;
    fn block(&mut self) -> ParserResult {
        self.begin_scope();
        self.next(); // consume {
        while match self.peek() {
            TokenKind::RightBrace => false,
            TokenKind::Eof => false,
            _ => true,
        } {
            self.declaration()?;
        }
        self.consume(TokenKind::RightBrace, CompileError::ExpectRightBrace)?;
        self.end_scope();
        Ok(())
    }

    // while_stmt -> "while" "(" expression ")" statement
    fn while_statement(&mut self) -> ParserResult {
        self.next(); // consume while

        // condition
        let condition = self.current_chunk().len();
        self.consume(TokenKind::LeftParen, CompileError::ExpectLeftParen)?;
        self.expression()?;
        self.consume(TokenKind::RightParen, CompileError::ExpectRightParen)?;

        // jump out of the loop if the condition is false
        let exit_jump = self.start_jump_if_false();
        // pop the condition
        self.emit_pop();
        // compile the body
        self.statement()?;
        // jump back to the condition
        self.emit_loop(condition);

        // where we jump if FALSE
        self.end_jump(exit_jump);
        // pop the condition
        self.emit_pop();
        Ok(())
    }

    // for_stmt -> "for" "(" ( varDecl | expr_stmt | ";" ) expression? ";" expression? ")" statement
    fn for_statement(&mut self) -> ParserResult {
        self.begin_scope();

        // initializer
        self.consume(TokenKind::LeftParen, CompileError::ExpectLeftParen)?;
        match self.peek() {
            TokenKind::Semicolon => {
                self.next(); // no initializer
            }
            TokenKind::Var => {
                self.next(); // consume var
                self.var_declaration()?;
            }
            _ => {
                self.expression_statement()?;
            }
        }

        // condition
        let mut condition = self.current_chunk().len();
        let exit_jump = if self.peek().matches(TokenKind::Semicolon) {
            self.next(); // no condition
            None
        } else {
            self.expression()?;
            self.consume(TokenKind::Semicolon, CompileError::ExpectSemicolon)?;
            let exit_jump = self.start_jump_if_false();
            self.emit_pop();
            Some(exit_jump)
        };

        if self.peek().matches(TokenKind::RightParen) {
            self.next(); // no increment
        } else {
            let body_jump = self.start_jump();
            let increment_start = self.current_chunk().len();
            self.expression()?;
            self.emit_pop();
            self.consume(TokenKind::RightParen, CompileError::ExpectRightParen)?;
            self.emit_loop(condition);
            condition = increment_start;
            self.end_jump(body_jump);
        }

        self.statement()?;
        self.emit_loop(condition);

        if let Some(exit_jump) = exit_jump {
            self.end_jump(exit_jump);
            self.emit_pop();
        }

        self.end_scope();
        Ok(())
    }

    fn argument_list(&mut self) -> ParserResult {
        let mut arg_count = 0;
        if !self.peek().matches(TokenKind::RightParen) {
            loop {
                self.expression()?;
                if arg_count == 255 {
                    return self.error(CompileError::TooManyArguments);
                }
                arg_count += 1;
                if !self.peek().matches(TokenKind::Comma) {
                    break;
                }
                self.next(); // consume comma
            }
        }
        self.consume(TokenKind::RightParen, CompileError::ExpectRightParen)?;
        self.emit_call(arg_count);
        Ok(())
    }

    fn return_statement(&mut self) -> ParserResult {
        self.next(); // consume return
        if self.peek().matches(TokenKind::Semicolon) {
            self.emit_nil();
            self.emit_return();
        } else {
            self.expression()?;
            self.consume(TokenKind::Semicolon, CompileError::ExpectSemicolon)?;
            self.emit_return();
        }
        Ok(())
    }

    // A Pratt parser deals with left recursion by throwing a loop into the recursive descent.
    // So we parse 1 + 2 * 3 with an iterative loop, continuing until we hit one with higher precedence.
    fn expression_with_precedence(&mut self, precedence: Precedence) -> ParserResult {
        let can_assign = precedence <= Precedence::Assignment;

        match self.peek() {
            TokenKind::LeftParen => {
                self.next(); // consume (
                self.expression()?;
                self.consume(TokenKind::RightParen, CompileError::ExpectRightParen)?;
            }
            TokenKind::Minus | TokenKind::Bang => {
                let token = self.next();
                self.expression_with_precedence(Precedence::Unary)?;
                self.emit_unary_op(token.kind());
            }
            TokenKind::Number(_)
            | TokenKind::String(_)
            | TokenKind::True
            | TokenKind::False
            | TokenKind::Nil => {
                let token = self.next();
                self.emit_literal(token.kind())?;
            }
            TokenKind::Identifier(_) => {
                let token = self.next();
                if let TokenKind::Identifier(name) = token.kind() {
                    if can_assign && self.peek().matches(TokenKind::Equal) {
                        self.next();
                        self.expression()?;
                        self.set_variable(name)?;
                    } else {
                        self.get_variable(name)?;
                    }
                } else {
                    unreachable!("identifier token should have identifier kind");
                }
            }
            token if token.is_error() => {
                self.next();
                return self.error(CompileError::LexicalError);
            }
            _ => {
                return self.error(CompileError::InvalidExpression);
            }
        }

        loop {
            let left = match self.peek() {
                TokenKind::Plus
                | TokenKind::Minus
                | TokenKind::Slash
                | TokenKind::Star
                | TokenKind::EqualEqual
                | TokenKind::BangEqual
                | TokenKind::Greater
                | TokenKind::GreaterEqual
                | TokenKind::Less
                | TokenKind::LessEqual => {
                    let token = self.next();
                    let (_left, right) = self.infix_precedence(token.kind());
                    self.expression_with_precedence(right)?;
                    self.emit_binary_op(token.kind());
                    right
                }
                TokenKind::And => {
                    let token = self.next();
                    let (_left, right) = self.infix_precedence(token.kind());
                    let offset = self.start_jump_if_false();
                    self.emit_pop();
                    self.expression_with_precedence(right)?;
                    self.end_jump(offset);
                    right
                }
                TokenKind::Or => {
                    let token = self.next();
                    let (_left, right) = self.infix_precedence(token.kind());
                    let else_jump = self.start_jump_if_false();
                    let end_jump = self.start_jump();
                    self.end_jump(else_jump);
                    self.emit_pop();
                    self.expression_with_precedence(right)?;
                    self.end_jump(end_jump);
                    right
                }
                TokenKind::LeftParen => {
                    self.next(); // consume (
                    self.argument_list()?;
                    self.consume(TokenKind::RightParen, CompileError::ExpectRightParen)?;
                    Precedence::Call
                }
                _ => Precedence::None,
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
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Precedence {
    None,
    Assignment, // =
    Or,         // or
    And,        // and
    Equality,   // == !=
    Comparison, // < > <= >=
    Term,       // + -
    Factor,     // * /
    Unary,      // ! -
    Call,       // . ()
    Primary,
}

mod tests {
    use super::*;
    use crate::scanner::{self, Scanner};
    use crate::types::OpCode;

    #[test]
    fn test_expression_parse() {
        let scanner = Scanner::new("1 + 2 * 3");
        let mut compiler = Compiler::with_scanner(scanner);
        compiler.expression().expect("Failed to parse expression.");
        compiler.end().expect("Failed to end compilation.");
        let chunk = compiler.current_chunk();
        chunk.dissemble("test_expression_parse");
        assert_eq!(chunk.len(), 9);
        assert_eq!(chunk[0], OpCode::Constant as u8);
        assert_eq!(chunk[1], 0); // 1
        assert_eq!(chunk[2], OpCode::Constant as u8);
        assert_eq!(chunk[3], 1); // 2
        assert_eq!(chunk[4], OpCode::Constant as u8);
        assert_eq!(chunk[5], 2); // 3
        assert_eq!(chunk[6], OpCode::Multiply as u8);
        assert_eq!(chunk[7], OpCode::Add as u8);
        assert_eq!(chunk[8], OpCode::Return as u8);
    }

    #[test]
    fn test_expression_parse_with_paren() {
        let scanner = Scanner::new("(1 + 2) * 3");
        let mut compiler = Compiler::with_scanner(scanner);
        compiler.expression().expect("Failed to parse expression.");
        compiler.end().expect("Failed to end compilation.");
        let chunk = compiler.current_chunk();
        chunk.dissemble("test_expression_parse_with_paren");
        assert_eq!(chunk.len(), 9);
        assert_eq!(chunk[0], OpCode::Constant as u8);
        assert_eq!(chunk[1], 0); // 1
        assert_eq!(chunk[2], OpCode::Constant as u8);
        assert_eq!(chunk[3], 1); // 2
        assert_eq!(chunk[4], OpCode::Add as u8);
        assert_eq!(chunk[5], OpCode::Constant as u8);
        assert_eq!(chunk[6], 2); // 3
        assert_eq!(chunk[7], OpCode::Multiply as u8);
        assert_eq!(chunk[8], OpCode::Return as u8);
    }

    #[test]
    fn test_function_decl() {
        let scanner = Scanner::new("fun foo() { return 1; }");
        let mut compiler = Compiler::with_scanner(scanner);
        compiler
            .declaration()
            .expect("Failed to parse declaration.");
        compiler.end().expect("Failed to end compilation.");
        let chunk = compiler.current_chunk();
        chunk.dissemble("test_function_decl");
        assert_eq!(chunk.len(), 4);
        // assert_eq!(chunk[0], OpCode::Constant as u8);
        // assert_eq!(chunk[1], 0); // 1
        // assert_eq!(chunk[2], OpCode::Return as u8);
        // assert_eq!(chunk[3], OpCode::Constant as u8);
        // assert_eq!(chunk[4], 1); // 0
        // assert_eq!(chunk[5], OpCode::Constant as u8);
        // assert_eq!(chunk[6], 2); // 1
        // assert_eq!(chunk[7], OpCode::Closure as u8);
        // assert_eq!(chunk[8], 0); // 0
        // assert_eq!(chunk[9], OpCode::Return as u8);
    }
}
