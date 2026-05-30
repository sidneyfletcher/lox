use crate::types::OpCode;
use crate::vm::Chunk;

#[allow(dead_code)]
pub fn dissemble(chunk: &Chunk) {
    let mut offset = 0;
    while offset < chunk.len() {
        offset = dissemble_instruction(chunk, offset);
    }
}

pub fn dissemble_instruction(chunk: &Chunk, offset: usize) -> usize {
    let op = chunk.get_op(offset);
    let line = chunk.get_line(offset);
    if offset > 0 && line == chunk.get_line(offset - 1) {
        println!("{:04}    | {:?}", offset, op);
    } else {
        println!("{:04} {:04} {:?}", offset, line, op);
    }

    match op {
        OpCode::Return => offset + 1,
        OpCode::Constant => {
            let value = &chunk.get_constant(offset + 1);
            println!("{:04}    | {:?}", offset + 1, value);
            offset + 2
        }
        OpCode::Negate => offset + 1,
        OpCode::Add => offset + 1,
        OpCode::Subtract => offset + 1,
        OpCode::Multiply => offset + 1,
        OpCode::Divide => offset + 1,
        OpCode::False => offset + 1,
        OpCode::True => offset + 1,
        OpCode::Nil => offset + 1,
        OpCode::Equal => offset + 1,
        OpCode::Greater => offset + 1,
        OpCode::Less => offset + 1,
        OpCode::Not => offset + 1,
        OpCode::Print => offset + 1,
        OpCode::Pop => offset + 1,
        OpCode::DefineGlobal => {
            let symbol = chunk.get_constant(offset + 1);
            println!("{:04}    | {:?}", offset + 1, symbol);
            offset + 2
        }
        OpCode::GetGlobal => {
            let symbol = chunk.get_constant(offset + 1);
            println!("{:04}    | {:?}", offset + 1, symbol);
            offset + 2
        }
        OpCode::SetGlobal => {
            let symbol = chunk.get_constant(offset + 1);
            println!("{:04}    | {:?}", offset + 1, symbol);
            offset + 2
        }
    }
}
