use super::value::Value;

pub type Register = u8;

#[derive(Debug, Clone)]
pub enum Instruction {
    // Memory operations
    LoadConst { dest: Register, value: Value },
    Move { dest: Register, src: Register },
    Load { dest: Register, address: Register },
    Store { address: Register, src: Register },

    // Arithmetic operations
    Add { dest: Register, src1: Register, src2: Register },
    Sub { dest: Register, src1: Register, src2: Register },
    Mul { dest: Register, src1: Register, src2: Register },
    Div { dest: Register, src1: Register, src2: Register },
    Mod { dest: Register, src1: Register, src2: Register },

    // Unary arithmetic
    Neg { dest: Register, src: Register },

    // Comparison operations
    Eq { dest: Register, src1: Register, src2: Register },
    Ne { dest: Register, src1: Register, src2: Register },
    Lt { dest: Register, src1: Register, src2: Register },
    Le { dest: Register, src1: Register, src2: Register },
    Gt { dest: Register, src1: Register, src2: Register },
    Ge { dest: Register, src1: Register, src2: Register },

    // Logical operations
    And { dest: Register, src1: Register, src2: Register },
    Or { dest: Register, src1: Register, src2: Register },
    Not { dest: Register, src: Register },

    // Control flow
    Jump { offset: i32 },
    JumpIf { condition: Register, offset: i32 },
    JumpIfNot { condition: Register, offset: i32 },
    Call { dest: Register, func: Register, args: Vec<Register> },
    Return { value: Register },

    // Special
    Halt,
}

impl Instruction {
    pub fn registers_read(&self) -> Vec<Register> {
        match self {
            Instruction::LoadConst { .. } => vec![],
            Instruction::Move { src, .. } => vec![*src],
            Instruction::Load { address, .. } => vec![*address],
            Instruction::Store { address, src } => vec![*address, *src],
            Instruction::Add { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Sub { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Mul { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Div { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Mod { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Neg { src, .. } => vec![*src],
            Instruction::Eq { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Ne { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Lt { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Le { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Gt { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Ge { src1, src2, .. } => vec![*src1, *src2],
            Instruction::And { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Or { src1, src2, .. } => vec![*src1, *src2],
            Instruction::Not { src, .. } => vec![*src],
            Instruction::Jump { .. } => vec![],
            Instruction::JumpIf { condition, .. } => vec![*condition],
            Instruction::JumpIfNot { condition, .. } => vec![*condition],
            Instruction::Call { func, args, .. } => {
                let mut regs = vec![*func];
                regs.extend(args);
                regs
            }
            Instruction::Return { value } => vec![*value],
            Instruction::Halt => vec![],
        }
    }

    pub fn register_written(&self) -> Option<Register> {
        match self {
            Instruction::LoadConst { dest, .. } => Some(*dest),
            Instruction::Move { dest, .. } => Some(*dest),
            Instruction::Load { dest, .. } => Some(*dest),
            Instruction::Add { dest, .. } => Some(*dest),
            Instruction::Sub { dest, .. } => Some(*dest),
            Instruction::Mul { dest, .. } => Some(*dest),
            Instruction::Div { dest, .. } => Some(*dest),
            Instruction::Mod { dest, .. } => Some(*dest),
            Instruction::Neg { dest, .. } => Some(*dest),
            Instruction::Eq { dest, .. } => Some(*dest),
            Instruction::Ne { dest, .. } => Some(*dest),
            Instruction::Lt { dest, .. } => Some(*dest),
            Instruction::Le { dest, .. } => Some(*dest),
            Instruction::Gt { dest, .. } => Some(*dest),
            Instruction::Ge { dest, .. } => Some(*dest),
            Instruction::And { dest, .. } => Some(*dest),
            Instruction::Or { dest, .. } => Some(*dest),
            Instruction::Not { dest, .. } => Some(*dest),
            Instruction::Call { dest, .. } => Some(*dest),
            _ => None,
        }
    }
}