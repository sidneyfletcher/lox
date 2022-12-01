use crate::types::Token;
use crate::types::TokenKind;
use std::str::Chars;

#[allow(dead_code)]
pub fn scan<'a>(source: &'a str) -> impl Iterator<Item = Token<'a>> + 'a {
    return Scanner::new(source);
}

pub(crate) struct Scanner<'a> {
    slice: &'a str, // this contains source up to the previous position
    iterator: Chars<'a>,
    line: usize,
    start: usize,
}

impl<'a> Scanner<'a> {
    pub(crate) fn new(source: &'a str) -> Scanner<'a> {
        Scanner {
            slice: source,
            iterator: source.chars(),
            line: 1,
            start: 0,
        }
    }

    fn is_at_end(&mut self) -> bool {
        return self.slice.is_empty();
    }

    fn advance(&mut self) -> char {
        self.slice = self.iterator.as_str();
        self.start += 1;
        match self.iterator.next() {
            Some(c) => return c,
            None => return '\0',
        }
    }

    fn peek(&mut self) -> char {
        // create a new iterator that starts at the previous position
        match self.slice.chars().nth(1) {
            Some(c) => return c,
            None => return '\0',
        }
    }

    fn peek_next(&mut self) -> char {
        // create a new iterator that starts at the previous position
        match self.slice.chars().nth(2) {
            Some(c) => return c,
            None => return '\0',
        }
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() != expected {
            return false;
        }
        self.advance();
        return true;
    }

    fn multi_token(&mut self, kind: TokenKind<'a>, start: usize) -> Token<'a> {
        return Token::new(kind, self.line, start);
    }

    fn token(&self, kind: TokenKind<'a>) -> Token<'a> {
        return Token::new(kind, self.line, self.start - 1);
    }

    fn string(&mut self) -> Token<'a> {
        let slice = self.slice;
        let start = self.start - 1;
        while self.peek() != '"' && !self.is_at_end() {
            if self.advance() == '\n' {}
        }
        if self.is_at_end() {
            return Token::new(TokenKind::UnterminatedString, self.line, start);
        }
        // The closing ".
        self.advance();

        let offset = self.start - start;
        let value = &slice[0..offset];
        return Token::new(TokenKind::String(value), self.line, start);
    }

    fn number(&mut self) -> Token<'a> {
        let slice = self.slice;
        let start = self.start - 1;
        while self.peek().is_digit(10) {
            self.advance();
        }
        if self.peek() == '.' && self.peek_next().is_digit(10) {
            // Consume the "."
            self.advance();
            while self.peek().is_digit(10) {
                self.advance();
            }
        }

        let offset = self.start - start;
        let value = &slice[..offset];
        return Token::new(TokenKind::Number(value), self.line, start);
    }

    fn identifier(&mut self) -> Token<'a> {
        let slice = self.slice;
        let start = self.start - 1;
        while self.peek().is_alphanumeric() {
            self.advance();
        }
        let offset = self.start - start;
        let text = &slice[0..offset];
        return match text {
            "and" => self.multi_token(TokenKind::And, start),
            "class" => self.multi_token(TokenKind::Class, start),
            "else" => self.multi_token(TokenKind::Else, start),
            "false" => self.multi_token(TokenKind::False, start),
            "for" => self.multi_token(TokenKind::For, start),
            "fun" => self.multi_token(TokenKind::Fun, start),
            "if" => self.multi_token(TokenKind::If, start),
            "nil" => self.multi_token(TokenKind::Nil, start),
            "or" => self.multi_token(TokenKind::Or, start),
            "print" => self.multi_token(TokenKind::Print, start),
            "return" => self.multi_token(TokenKind::Return, start),
            "super" => self.multi_token(TokenKind::Super, start),
            "this" => self.multi_token(TokenKind::This, start),
            "true" => self.multi_token(TokenKind::True, start),
            "var" => self.multi_token(TokenKind::Var, start),
            "while" => self.multi_token(TokenKind::While, start),
            _ => self.multi_token(TokenKind::Identifier(text), start),
        };
    }
}

impl<'a> Iterator for Scanner<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_at_end() {
            return None;
        }

        let token = match self.advance() {
            '(' => self.token(TokenKind::LeftParen),
            ')' => self.token(TokenKind::RightParen),
            '{' => self.token(TokenKind::LeftBrace),
            '}' => self.token(TokenKind::RightBrace),
            ',' => self.token(TokenKind::Comma),
            '.' => self.token(TokenKind::Dot),
            '-' => self.token(TokenKind::Minus),
            '+' => self.token(TokenKind::Plus),
            ';' => self.token(TokenKind::Semicolon),
            '*' => self.token(TokenKind::Star),
            '!' => {
                if self.match_char('=') {
                    self.multi_token(TokenKind::BangEqual, self.start - 2)
                } else {
                    self.token(TokenKind::Bang)
                }
            }
            '=' => {
                if self.match_char('=') {
                    self.multi_token(TokenKind::EqualEqual, self.start - 2)
                } else {
                    self.token(TokenKind::Equal)
                }
            }
            '<' => {
                if self.match_char('=') {
                    self.multi_token(TokenKind::LessEqual, self.start - 2)
                } else {
                    self.token(TokenKind::Less)
                }
            }
            '>' => {
                if self.match_char('=') {
                    self.multi_token(TokenKind::GreaterEqual, self.start - 2)
                } else {
                    self.token(TokenKind::Greater)
                }
            }
            '/' => {
                if self.match_char('/') {
                    // A comment goes until the end of the line.
                    while self.peek() != '\r' && self.peek() != '\n' && !self.is_at_end() {
                        self.advance();
                    }
                    return self.next();
                } else {
                    self.token(TokenKind::Slash)
                }
            }
            ' ' | '\r' | '\t' => {
                return self.next();
            }
            '\n' => {
                self.line += 1;
                return self.next();
            }
            '\0' => self.token(TokenKind::Eof),
            '"' => self.string(),
            c if c.is_digit(10) => self.number(),
            c if c.is_alphabetic() => self.identifier(),
            c => self.token(TokenKind::UnexpectedCharacter(c)),
        };
        return Some(token);
    }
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
