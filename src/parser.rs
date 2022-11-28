use crate::types::Chunk;
use crate::types::OpCode;

pub fn compile<'a>(source: 'a str, tokens: impl Iterator<Item = Token<'a>>) -> Result<Chunk, CompileError> {
    let mut compiler = Compiler::new();
    let mut previous = Token::Eof(0)
    for token in tokens {
        previous = compiler.compile(source, token, previous)?;
    }
    return Ok(compiler.chunk);
}

pub struct Compiler {
    chunk: Chunk,
}

impl Compiler {
    fn compile<'a>(&mut self, source: 'a str, current: Token<'a>, previous: Token<'a>) {
        return current;
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Precedence {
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

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Associativity {
    Left,
    Right,
}

struct ParseRule {
    prefix: Option<fn(&mut Parser<'_>) -> Result<(), ParseError>>,
    infix: Option<fn(&mut Parser<'_>) -> Result<(), ParseError>>,
    precedence: Precedence,
    associativity: Associativity,
}