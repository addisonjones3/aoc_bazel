use crate::puter::PuterError;
use anyhow::anyhow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    Add,
    Multiply,
    SetInput,
    Output,
    EndProgram,
}

impl OpCode {
    pub const fn arity(self) -> usize {
        match self {
            Self::Multiply | Self::Add => 3,
            Self::SetInput | Self::Output => 1,
            Self::EndProgram => 0,
        }
    }
}

impl TryFrom<u32> for OpCode {
    type Error = PuterError;

    fn try_from(v: u32) -> Result<Self, Self::Error> {
        match v {
            1 => Ok(Self::Add),
            2 => Ok(Self::Multiply),
            3 => Ok(Self::SetInput),
            4 => Ok(Self::Output),
            99 => Ok(Self::EndProgram),
            _ => Err(PuterError::InvalidOpCodeValue(v)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Param {
    Positional(u32),
    Immediate(i32),
}

impl Param {
    pub fn address(self) -> Result<usize, PuterError> {
        match self {
            Self::Positional(n) => Ok(n as usize),
            Self::Immediate(_) => Err(PuterError::InvalidPositionalParam),
        }
    }
}

impl TryFrom<(u32, i32)> for Param {
    type Error = PuterError;

    fn try_from((param_type_val, val): (u32, i32)) -> Result<Self, Self::Error> {
        match param_type_val {
            0 => {
                let u_val =
                    u32::try_from(val).map_err(|e| PuterError::Uncategorized(anyhow!("{e}")))?;
                Ok(Self::Positional(u_val))
            }
            1 => Ok(Self::Immediate(val)),
            _ => Err(PuterError::InvalidParamType),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstructionNew {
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
    EndProgram,
}

impl InstructionNew {
    pub fn code(self) -> OpCode {
        match self {
            InstructionNew::Add { .. } => OpCode::Add,
            InstructionNew::Multiply { .. } => OpCode::Multiply,
            InstructionNew::SetInput { .. } => OpCode::SetInput,
            InstructionNew::Output { .. } => OpCode::Output,
            InstructionNew::EndProgram => OpCode::EndProgram,
        }
    }
}

impl TryFrom<&[i32]> for InstructionNew {
    type Error = PuterError;

    fn try_from(vals: &[i32]) -> Result<Self, Self::Error> {
        let first = vals
            .first()
            .ok_or_else(|| PuterError::Uncategorized(anyhow!("no first member of input values")))?;

        let n = u32::try_from(*first).map_err(|e| PuterError::Uncategorized(anyhow!("{e}")))?;

        // since we're manually creating this, we can do the reverse manually
        let instruction_digits: [u32; 4] = [n % 100, n / 100 % 10, n / 1000 % 10, n / 10000 % 10];

        let op_code = OpCode::try_from(instruction_digits[0])?;
        let operands = vals
            .get(1..1 + op_code.arity())
            .ok_or(PuterError::TooFewParamsForOpCode)?;

        let param_list = instruction_digits[1..]
            .iter()
            .zip(operands.iter())
            .map(|(a, b)| Param::try_from((*a, *b)))
            .collect::<Result<Vec<Param>, _>>()?;

        match (op_code, param_list.iter().as_slice()) {
            (OpCode::Add, [p1, p2, dest_reg]) => Ok(Self::Add {
                p1: *p1,
                p2: *p2,
                dest_reg: dest_reg.address()?,
            }),
            (OpCode::Multiply, [p1, p2, dest_reg]) => Ok(Self::Multiply {
                p1: *p1,
                p2: *p2,
                dest_reg: dest_reg.address()?,
            }),
            (OpCode::SetInput, [p1]) => Ok(Self::SetInput { p1: p1.address()? }),
            (OpCode::Output, [p1]) => Ok(Self::Output { p1: p1.address()? }),
            (OpCode::EndProgram, []) => Ok(Self::EndProgram),
            (_, invalid_params) => Err(PuterError::Uncategorized(anyhow!(
                "params {invalid_params:?} for op_code {op_code:?} not supported"
            ))),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::simple_add(
        &[1, 4, 4, 30],
        InstructionNew::Add {
            p1: Param::Positional(4),
            p2: Param::Positional(4),
            dest_reg: 30,
        },
    )]
    #[case::mult_with_immediate(
        &[1002, 4, 3, 4],
        InstructionNew::Multiply {
            p1: Param::Positional(4),
            p2: Param::Immediate(3),
            dest_reg: 4,
        },
    )]
    #[case::mult_with_immediate(
        &[1102, 4, 3, 4],
        InstructionNew::Multiply {
            p1: Param::Immediate(4),
            p2: Param::Immediate(3),
            dest_reg: 4,
        },
    )]
    #[case::end_program_instruction(
        &[99],
        InstructionNew::EndProgram,
    )]
    #[case::end_program_with_addl_instruction(
        &[99, 1, 1, 1],
        InstructionNew::EndProgram,
    )]
    fn test_instr(#[case] vals: &[i32], #[case] want: InstructionNew) {
        let got = InstructionNew::try_from(vals).unwrap();
        assert_eq!(want, got);
    }
}
