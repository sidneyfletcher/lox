use crate::types::Token;
use std::str::Chars;

pub fn scan<'a>(source: &'a str) -> impl Iterator<Item = Token<'a>> + 'a {
    let scanner = Scanner {
        slice: source,
        iterator: source.chars(), 
        line: 1,
    };
    return scanner;
}

struct Scanner<'a> {
    slice: &'a str, // this contains source up to the previous position
    iterator: Chars<'a>,
    line: usize,
}

impl<'a> Scanner<'a> {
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
        // create a new iterator that starts at the current position
        match self.slice.chars().nth(1) {
            Some(c) => return c,
            None => return '\0',
        }
    }

    fn peek_next(&mut self) -> char {
        // create a new iterator that starts at the next next position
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
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.advance();
            offset += 1;
        }
        if self.is_at_end() {
            return Token::UnterminatedString { line: self.line };
        }
        // The closing ".
        self.advance();
        offset += 1;

        let value = &slice[1..offset-1];
        Token::String {
            line: self.line,
            value: value,
        }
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
        Token::Number {
            line: self.line,
            value: value.parse::<f64>().expect("Invalid number"),
        }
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
            "and" => Token::And { line: self.line },
            "class" => Token::Class { line: self.line },
            "else" => Token::Else { line: self.line },
            "false" => Token::False { line: self.line },
            "for" => Token::For { line: self.line },
            "fun" => Token::Fun { line: self.line },
            "if" => Token::If { line: self.line },
            "nil" => Token::Nil { line: self.line },
            "or" => Token::Or { line: self.line },
            "print" => Token::Print { line: self.line },
            "return" => Token::Return { line: self.line },
            "super" => Token::Super { line: self.line },
            "this" => Token::This { line: self.line },
            "true" => Token::True { line: self.line },
            "var" => Token::Var { line: self.line },
            "while" => Token::While { line: self.line },
            _ => Token::Identifier {
                line: self.line,
                value: text,
            },
        };
    }
}

impl<'a> Iterator for Scanner<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        // ensure that we add an EOF token at the end
        if self.is_at_end() {
            return None;
        }

        let token = match self.advance() {
            '(' => Token::LeftParen { line: self.line },
            ')' => Token::RightParen { line: self.line },
            '{' => Token::LeftBrace { line: self.line },
            '}' => Token::RightBrace { line: self.line },
            ',' => Token::Comma { line: self.line },
            '.' => Token::Dot { line: self.line },
            '-' => Token::Minus { line: self.line },
            '+' => Token::Plus { line: self.line },
            ';' => Token::Semicolon { line: self.line },
            '*' => Token::Star { line: self.line },
            '!' => {
                if self.match_char('=') {
                    Token::BangEqual { line: self.line }
                } else {
                    Token::Bang { line: self.line }
                }
            }
            '=' => {
                if self.match_char('=') {
                    Token::EqualEqual { line: self.line }
                } else {
                    Token::Equal { line: self.line }
                }
            }
            '<' => {
                if self.match_char('=') {
                    Token::LessEqual { line: self.line }
                } else {
                    Token::Less { line: self.line }
                }
            }
            '>' => {
                if self.match_char('=') {
                    Token::GreaterEqual { line: self.line }
                } else {
                    Token::Greater { line: self.line }
                }
            }
            '/' => {
                if self.match_char('/') {
                    // A comment goes until the end of the line.
                    while self.peek() != '"' && !self.is_at_end() {
                        self.advance();
                    }
                    return self.next();
                } else {
                    Token::Slash { line: self.line }
                }
            }
            '\0' => Token::Eof { line: self.line },
            ' ' | '\r' | '\t' => {
                return self.next();
            }
            '\n' => {
                self.line += 1;
                return self.next();
            }
            '"' => self.string(),
            c if c.is_digit(10) => self.number(),
            c if c.is_alphabetic() => self.identifier(),
            c => {
                return Some(Token::UnexpectedCharacter {
                    line: self.line,
                    value: c,
                })
            }
        };
        return Some(token);
    }
}
