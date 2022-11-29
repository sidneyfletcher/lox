use crate::types::Token;
use crate::types::TokenKind;
use std::str::Chars;

pub fn scan<'a>(source: &'a str) -> impl Iterator<Item = Token<'a>> + 'a {
    return Scanner::new(source);
}

pub(crate) struct Scanner<'a> {
    slice: &'a str, // this contains source up to the previous position
    iterator: Chars<'a>,
    line: usize,
}

impl<'a> Scanner<'a> {
    pub(crate) fn new(source: &'a str) -> Scanner<'a> {
        Scanner {
            slice: source,
            iterator: source.chars(),
            line: 1,
        }
    }

    fn is_at_end(&mut self) -> bool {
        return self.slice.is_empty();
    }

    fn advance(&mut self) -> char {
        self.slice = self.iterator.as_str();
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

    fn string(&mut self) -> Token<'a> {
        let slice = self.slice;
        let mut offset = 1;
        while self.peek() != '"' && !self.is_at_end() {
            if self.advance() == '\n' {
                self.line += 1;
            }
            offset += 1;
        }
        if self.is_at_end() {
            return Token::new(TokenKind::UnterminatedString, self.line);
        }
        // The closing ".
        self.advance();
        offset += 1;

        let value = &slice[1..offset - 1];
        return Token::new(TokenKind::String(value), self.line);
    }

    fn number(&mut self) -> Token<'a> {
        let slice = self.slice;
        let mut offset = 1;
        while self.peek().is_digit(10) {
            self.advance();
            offset += 1;
        }
        if self.peek() == '.' && self.peek_next().is_digit(10) {
            // Consume the "."
            self.advance();
            offset += 1;
            while self.peek().is_digit(10) {
                self.advance();
                offset += 1;
            }
        }

        let value = &slice[..offset];
        let num = value.parse::<f64>().expect("Invalid number");
        return Token::new(TokenKind::Number(num), self.line);
    }

    fn identifier(&mut self) -> Token<'a> {
        let slice = self.slice;
        let mut offset = 1;
        while self.peek().is_alphanumeric() {
            self.advance();
            offset += 1;
        }
        let text = &slice[0..offset];
        return match text {
            "and" => Token::new(TokenKind::And, self.line),
            "class" => Token::new(TokenKind::Class, self.line),
            "else" => Token::new(TokenKind::Else, self.line),
            "false" => Token::new(TokenKind::False, self.line),
            "for" => Token::new(TokenKind::For, self.line),
            "fun" => Token::new(TokenKind::Fun, self.line),
            "if" => Token::new(TokenKind::If, self.line),
            "nil" => Token::new(TokenKind::Nil, self.line),
            "or" => Token::new(TokenKind::Or, self.line),
            "print" => Token::new(TokenKind::Print, self.line),
            "return" => Token::new(TokenKind::Return, self.line),
            "super" => Token::new(TokenKind::Super, self.line),
            "this" => Token::new(TokenKind::This, self.line),
            "true" => Token::new(TokenKind::True, self.line),
            "var" => Token::new(TokenKind::Var, self.line),
            "while" => Token::new(TokenKind::While, self.line),
            _ => Token::new(TokenKind::Identifier(text), self.line),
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
            '(' => Token::new(TokenKind::LeftParen, self.line),
            ')' => Token::new(TokenKind::RightParen, self.line),
            '{' => Token::new(TokenKind::LeftBrace, self.line),
            '}' => Token::new(TokenKind::RightBrace, self.line),
            ',' => Token::new(TokenKind::Comma, self.line),
            '.' => Token::new(TokenKind::Dot, self.line),
            '-' => Token::new(TokenKind::Minus, self.line),
            '+' => Token::new(TokenKind::Plus, self.line),
            ';' => Token::new(TokenKind::Semicolon, self.line),
            '*' => Token::new(TokenKind::Star, self.line),
            '!' => {
                if self.match_char('=') {
                    Token::new(TokenKind::BangEqual, self.line)
                } else {
                    Token::new(TokenKind::Bang, self.line)
                }
            }
            '=' => {
                if self.match_char('=') {
                    Token::new(TokenKind::EqualEqual, self.line)
                } else {
                    Token::new(TokenKind::Equal, self.line)
                }
            }
            '<' => {
                if self.match_char('=') {
                    Token::new(TokenKind::LessEqual, self.line)
                } else {
                    Token::new(TokenKind::Less, self.line)
                }
            }
            '>' => {
                if self.match_char('=') {
                    Token::new(TokenKind::GreaterEqual, self.line)
                } else {
                    Token::new(TokenKind::Greater, self.line)
                }
            }
            '/' => {
                if self.match_char('/') {
                    // A comment goes until the end of the line.
                    while self.peek() != '\0' && self.peek() != '\n' {
                        self.advance();
                    }
                    return self.next();
                } else {
                    Token::new(TokenKind::Slash, self.line)
                }
            }
            ' ' | '\r' | '\t' => return self.next(),
            '\n' => {
                self.line += 1;
                return self.next();
            }
            '\0' => Token::new(TokenKind::Eof, self.line),
            '"' => self.string(),
            c if c.is_digit(10) => self.number(),
            c if c.is_alphabetic() => self.identifier(),
            c => Token::new(TokenKind::UnexpectedCharacter(c), self.line),
        };
        return Some(token);
    }
}
