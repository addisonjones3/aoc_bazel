use anyhow::{Error, anyhow};
use std::fmt::Display;

#[derive(Debug)]
pub enum InstructionError {
    Uncategorized(Error),
    BadInstructionRead(Error),
    InvalidInstructionValue(usize),
    InvalidOpCodeValue(u32),
    InvalidParamType(u32),
    NoValueAtMemoryIndex(usize),
    NoValuesAtMemoryRange,
    InvalidParams(Error),
    InputProvidedButNotFirstInstruction,
    TooFewParamsForOpCode,
    InvalidParamCountForOpKind,
    InvalidPositionalParam(i32),
}

impl std::error::Error for InstructionError {}

impl Display for InstructionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    Add,
    Multiply,
    SetInput,
    Output,
    JumpIfTrue,
    JumpIfFalse,
    LessThan,
    Equals,
    EndProgram,
}

impl OpCode {
    pub const fn arity(self) -> usize {
        match self {
            Self::Multiply | Self::Add | Self::LessThan | Self::Equals => 3,
            Self::JumpIfTrue | Self::JumpIfFalse => 2,
            Self::SetInput | Self::Output => 1,
            Self::EndProgram => 0,
        }
    }
}

impl TryFrom<u32> for OpCode {
    type Error = InstructionError;

    fn try_from(v: u32) -> Result<Self, Self::Error> {
        let v = v % 100;
        match v {
            1 => Ok(Self::Add),
            2 => Ok(Self::Multiply),
            3 => Ok(Self::SetInput),
            4 => Ok(Self::Output),
            5 => Ok(Self::JumpIfTrue),
            6 => Ok(Self::JumpIfFalse),
            7 => Ok(Self::LessThan),
            8 => Ok(Self::Equals),
            99 => Ok(Self::EndProgram),
            _ => Err(InstructionError::InvalidOpCodeValue(v)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    Positional,
    Immediate,
}

impl TryFrom<u32> for ParamKind {
    type Error = InstructionError;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Positional),
            1 => Ok(Self::Immediate),
            _ => Err(InstructionError::InvalidParamType(value)),
        }
    }
}

pub fn param_kinds_from(val: &u32) -> Result<Vec<ParamKind>, InstructionError> {
    let instruction_digits: [u32; 3] = [val / 100 % 10, val / 1000 % 10, val / 10000 % 10];
    instruction_digits
        .into_iter()
        .map(ParamKind::try_from)
        .collect::<Result<Vec<ParamKind>, InstructionError>>()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Param {
    Positional(u32),
    Immediate(i32),
}

impl Param {
    pub fn address(&self) -> Result<usize, InstructionError> {
        match self {
            Self::Positional(n) => Ok(*n as usize),
            Self::Immediate(i) => {
                if *i == 0_i32 {
                    return Ok(0);
                }
                Ok(*i as usize)
            }
        }
    }
}

impl TryFrom<(ParamKind, i32)> for Param {
    type Error = InstructionError;

    fn try_from((kind, val): (ParamKind, i32)) -> Result<Self, Self::Error> {
        match kind {
            ParamKind::Positional => {
                let u_val = u32::try_from(val)
                    .map_err(|e| InstructionError::Uncategorized(anyhow!("{e}")))?;
                Ok(Self::Positional(u_val))
            }
            ParamKind::Immediate => Ok(Self::Immediate(val)),
        }
    }
}

impl TryFrom<(u32, i32)> for Param {
    type Error = InstructionError;

    fn try_from((param_type_val, val): (u32, i32)) -> Result<Self, Self::Error> {
        match param_type_val {
            0 => {
                let u_val = u32::try_from(val)
                    .map_err(|e| InstructionError::Uncategorized(anyhow!("{e}")))?;
                Ok(Self::Positional(u_val))
            }
            1 => Ok(Self::Immediate(val)),
            _ => Err(InstructionError::InvalidParamType(param_type_val)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryDestKind {
    Add,
    Multiply,
    LessThan,
    Equals,
}

impl BinaryDestKind {
    pub fn apply(&self, v1: i32, v2: i32) -> i32 {
        match self {
            BinaryDestKind::Add => v1 + v2,
            BinaryDestKind::Multiply => v1 * v2,
            BinaryDestKind::LessThan => v1.lt(&v2) as i32,
            BinaryDestKind::Equals => v1.eq(&v2) as i32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryKind {
    JumpIfTrue,
    JumpIfFalse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryDestKind {
    // JumpIfTrue,
    // JumpIfFalse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryKind {
    SetInput,
    Output,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyKind {
    EndProgram,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    Unary(UnaryKind),
    UnaryDest(UnaryDestKind),
    Binary(BinaryKind),
    BinaryDest(BinaryDestKind),
    Empty(EmptyKind),
}

impl OpKind {
    pub const fn arity(&self) -> usize {
        match self {
            OpKind::BinaryDest(_) => 3,
            OpKind::Binary(_) => 2,
            OpKind::UnaryDest(_) => 2,
            OpKind::Unary(_) => 1,
            OpKind::Empty(_) => 0,
        }
    }
}

impl TryFrom<&u32> for OpKind {
    type Error = InstructionError;

    fn try_from(op_val: &u32) -> Result<Self, Self::Error> {
        let op_val = op_val % 100;
        match op_val {
            1 => Ok(Self::BinaryDest(BinaryDestKind::Add)),
            2 => Ok(Self::BinaryDest(BinaryDestKind::Multiply)),
            3 => Ok(Self::Unary(UnaryKind::SetInput)),
            4 => Ok(Self::Unary(UnaryKind::Output)),
            5 => Ok(Self::Binary(BinaryKind::JumpIfTrue)),
            6 => Ok(Self::Binary(BinaryKind::JumpIfFalse)),
            7 => Ok(Self::BinaryDest(BinaryDestKind::LessThan)),
            8 => Ok(Self::BinaryDest(BinaryDestKind::Equals)),
            99 => Ok(Self::Empty(EmptyKind::EndProgram)),
            _ => Err(InstructionError::InvalidOpCodeValue(op_val)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstructionData {
    Unary {
        op: UnaryKind,
        value: Param,
    },
    UnaryDest {
        op: UnaryDestKind,
        value: Param,
        dest_reg: usize,
    },
    Binary {
        op: BinaryKind,
        values: [Param; 2],
    },
    BinaryDest {
        op: BinaryDestKind,
        values: [Param; 2],
        dest_reg: usize,
    },
    Empty {
        op: EmptyKind,
    },
}

impl InstructionData {
    pub fn kind(&self) -> OpKind {
        match self {
            InstructionData::Unary { op, .. } => OpKind::Unary(*op),
            InstructionData::UnaryDest { op, .. } => OpKind::UnaryDest(*op),
            InstructionData::BinaryDest { op, .. } => OpKind::BinaryDest(*op),
            InstructionData::Binary { op, .. } => OpKind::Binary(*op),
            InstructionData::Empty { op } => OpKind::Empty(*op),
        }
    }
}

impl TryFrom<(OpKind, &[Param])> for InstructionData {
    type Error = InstructionError;

    fn try_from((op_kind, params): (OpKind, &[Param])) -> Result<Self, Self::Error> {
        match (op_kind, params) {
            (OpKind::BinaryDest(op), [p1, p2, dest_param]) => Ok(InstructionData::BinaryDest {
                op,
                values: [*p1, *p2],
                dest_reg: dest_param.address()?,
            }),
            (OpKind::Binary(op), [p1, p2]) => Ok(InstructionData::Binary {
                op,
                values: [*p1, *p2],
            }),
            (OpKind::UnaryDest(op), [p1, dest_param]) => Ok(InstructionData::UnaryDest {
                op,
                value: *p1,
                dest_reg: dest_param.address()?,
            }),
            (OpKind::Unary(op), [p1]) => Ok(InstructionData::Unary { op, value: *p1 }),
            (OpKind::Empty(op), []) => Ok(InstructionData::Empty { op }),
            _ => Err(InstructionError::InvalidParamCountForOpKind),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Add {
        p1: Param,
        p2: Param,
        dest_reg: usize,
    },
    Multiply {
        p1: Param,
        p2: Param,
        dest_reg: usize,
    },
    SetInput {
        p1: usize,
    },
    Output {
        p1: usize,
    },
    JumpIfTrue {
        p1: Param,
        p2: Param,
    },
    JumpIfFalse {
        p1: Param,
        p2: Param,
    },
    LessThan {
        p1: Param,
        p2: Param,
        dest_reg: usize,
    },
    Equals {
        p1: Param,
        p2: Param,
        dest_reg: usize,
    },
    EndProgram,
}

impl Instruction {
    pub fn code(&self) -> OpCode {
        match self {
            Instruction::Add { .. } => OpCode::Add,
            Instruction::Multiply { .. } => OpCode::Multiply,
            Instruction::SetInput { .. } => OpCode::SetInput,
            Instruction::Output { .. } => OpCode::Output,
            Instruction::JumpIfTrue { .. } => OpCode::JumpIfTrue,
            Instruction::JumpIfFalse { .. } => OpCode::JumpIfFalse,
            Instruction::LessThan { .. } => OpCode::LessThan,
            Instruction::Equals { .. } => OpCode::Equals,
            Instruction::EndProgram => OpCode::EndProgram,
        }
    }
}

impl TryFrom<&[i32]> for Instruction {
    type Error = InstructionError;

    fn try_from(vals: &[i32]) -> Result<Self, Self::Error> {
        let first = vals.first().ok_or_else(|| {
            InstructionError::Uncategorized(anyhow!("no first member of input values"))
        })?;

        let n =
            u32::try_from(*first).map_err(|e| InstructionError::Uncategorized(anyhow!("{e}")))?;

        // since we're manually creating this, we can do the reverse manually
        let instruction_digits: [u32; 4] = [n % 100, n / 100 % 10, n / 1000 % 10, n / 10000 % 10];

        let op_code = OpCode::try_from(instruction_digits[0])?;
        let operands = vals
            .get(1..1 + op_code.arity())
            .ok_or(InstructionError::TooFewParamsForOpCode)?;

        let param_list = instruction_digits[1..]
            .iter()
            .zip(operands.iter())
            .map(|(a, b)| Param::try_from((*a, *b)))
            .collect::<Result<Vec<Param>, _>>()?;

        let instruction = match (op_code, param_list.iter().as_slice()) {
            (OpCode::Add, [p1, p2, dest_reg]) => Self::Add {
                p1: *p1,
                p2: *p2,
                dest_reg: dest_reg.address()?,
            },
            (OpCode::Multiply, [p1, p2, dest_reg]) => Self::Multiply {
                p1: *p1,
                p2: *p2,
                dest_reg: dest_reg.address()?,
            },
            (OpCode::SetInput, [p1]) => Self::SetInput { p1: p1.address()? },
            (OpCode::Output, [p1]) => Self::Output { p1: p1.address()? },
            (OpCode::JumpIfTrue, [p1, p2]) => Self::JumpIfTrue { p1: *p1, p2: *p2 },
            (OpCode::JumpIfFalse, [p1, p2]) => Self::JumpIfFalse { p1: *p1, p2: *p2 },
            (OpCode::LessThan, [p1, p2, dest_reg]) => Self::LessThan {
                p1: *p1,
                p2: *p2,
                dest_reg: dest_reg.address()?,
            },
            (OpCode::Equals, [p1, p2, dest_reg]) => Self::Equals {
                p1: *p1,
                p2: *p2,
                dest_reg: dest_reg.address()?,
            },
            (OpCode::EndProgram, []) => Self::EndProgram,
            (_, invalid_params) => {
                return Err(InstructionError::Uncategorized(anyhow!(
                    "params {invalid_params:?} for op_code {op_code:?} not supported"
                )));
            }
        };

        Ok(instruction)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::simple_add(
        &[1, 4, 4, 30],
        Instruction::Add {
            p1: Param::Positional(4),
            p2: Param::Positional(4),
            dest_reg: 30,
        },
    )]
    #[case::mult_with_immediate(
        &[1002, 4, 3, 4],
        Instruction::Multiply {
            p1: Param::Positional(4),
            p2: Param::Immediate(3),
            dest_reg: 4,
        },
    )]
    #[case::mult_with_immediate(
        &[1102, 4, 3, 4],
        Instruction::Multiply {
            p1: Param::Immediate(4),
            p2: Param::Immediate(3),
            dest_reg: 4,
        },
    )]
    #[case::end_program_instruction(
        &[99],
        Instruction::EndProgram,
    )]
    #[case::end_program_with_addl_instruction(
        &[99, 1, 1, 1],
        Instruction::EndProgram,
    )]
    fn test_instr(#[case] vals: &[i32], #[case] want: Instruction) {
        let got = Instruction::try_from(vals).unwrap();
        assert_eq!(want, got);
    }

    #[rstest]
    #[case::simple_add(
        OpKind::BinaryDest(BinaryDestKind::Add),
        &[Param::Positional(4), Param::Positional(4), Param::Positional(30)],
        InstructionData::BinaryDest {
            op: BinaryDestKind::Add,
            values: [Param::Positional(4), Param::Positional(4)],
            dest_reg: 30,
        },
    )]
    #[case::mult_with_one_immediate(
        OpKind::BinaryDest(BinaryDestKind::Multiply),
        &[Param::Positional(4), Param::Immediate(3), Param::Positional(4)],
        InstructionData::BinaryDest {
            op: BinaryDestKind::Multiply,
            values: [Param::Positional(4), Param::Immediate(3)],
            dest_reg: 4,
        },
    )]
    #[case::mult_with_two_immediates(
        OpKind::BinaryDest(BinaryDestKind::Multiply),
        &[Param::Immediate(4), Param::Immediate(3), Param::Positional(4)],
        InstructionData::BinaryDest {
            op: BinaryDestKind::Multiply,
            values: [Param::Immediate(4), Param::Immediate(3)],
            dest_reg: 4,
        },
    )]
    #[case::end_program_instruction(
        OpKind::Empty(EmptyKind::EndProgram),
        &[],
        InstructionData::Empty {
            op: EmptyKind::EndProgram,
        },
    )]
    fn test_instr_data(
        #[case] op_kind: OpKind,
        #[case] params: &[Param],
        #[case] want: InstructionData,
    ) {
        let got = InstructionData::try_from((op_kind, params)).unwrap();
        assert_eq!(want, got);
    }

    #[rstest]
    #[case::mixed_pos_imm(
        1101,
        vec![ParamKind::Immediate, ParamKind::Immediate, ParamKind::Positional],
    )]
    fn test_param_kinds(#[case] num: u32, #[case] param_kinds: Vec<ParamKind>) {
        let got = param_kinds_from(&num).unwrap();
        assert_eq!(got, param_kinds);
    }
}
