#[derive(Debug)]
#[repr(u8)]
enum OpCode {
    Return,
    Constant,
    Unknown,
}

impl From<u8> for OpCode {
    fn from(byte: u8) -> Self {
        match byte {
            0 => OpCode::Return,
            1 => OpCode::Constant,
            _ => OpCode::Unknown,
        }
    }
}

#[derive(Debug, Clone)]
enum Value {
    Double(f64),
}

#[derive(Debug)]
struct Chunk {
    ops: Vec<u8>,
    constants: Vec<Value>,
    lines: Vec<u32>,
}

fn main() {
    let chunk = Chunk {
        ops: vec![OpCode::Return as u8, OpCode::Constant as u8, 0],
        constants: vec![Value::Double(1.2)],
        lines: vec![1, 1, 1],
    };
    dissemble(&chunk);
}

fn dissemble(chunk: &Chunk) {
    let mut offset = 0;
    while offset < chunk.ops.len() {
        offset = dissemble_instruction(chunk, offset);
    }
}

fn dissemble_instruction(chunk: &Chunk, offset: usize) -> usize {
    let op = OpCode::from(chunk.ops[offset]);
    let line = chunk.lines[offset];
    print!("{:04} ", offset);
    if offset > 0 && chunk.lines[offset] == chunk.lines[offset - 1] {
        print!("   | ");
    } else {
        print!("{:04} ", line);
    }
    println!("{:?}", op);

    match op {
        OpCode::Return => offset + 1,
        OpCode::Constant => {
            let value = &chunk.constants[chunk.ops[offset + 1] as usize];
            println!("{:04}    | {:?}", offset + 1, value);
            offset + 2
        },
        OpCode::Unknown => panic!("Unknown opcode"),
    }
}