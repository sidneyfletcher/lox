use crate::types::Value;

struct ErrorReporter {
    errors: Vec<CompileError>,
}

impl ErrorReporter {
    pub fn new() -> Self {
        return ErrorReporter { errors: vec![] };
    }

    pub fn report(&mut self, error: CompileError) {
        self.errors.push(error);
    }

    pub fn has_errors(&self) -> bool {
        return self.errors.len() > 0;
    }
}

// we don't separate compile and runtime errors here

#[derive(Debug, PartialEq)]
pub enum LoxError {
    LexicalError,
    InvalidLiteral,
    ExpectSemicolon,
    InvalidNumber,
    MissingVariableName,
    DuplicateVariable,
    TooManyLocals,
    InvalidExpression,
    ExpectLeftParen,
    ExpectRightParen,
    ExpectLeftBrace,
    ExpectRightBrace,
    TooManyArguments,
    RuntimeError,
    TypeError,
    ArityError,
    StackOverflow,   
}

pub type CompileError = LoxError;

#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub struct  InterpretError {
    pub error: LoxError,
    pub line: usize,
    pub start: usize,
}

pub type InterpretResult = Result<Value, InterpretError>;

