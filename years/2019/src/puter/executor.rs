use crate::puter::{
    PuterError,
    instruction::{
        BinaryKind, EmptyKind, Instruction, InstructionData, OpCode, OpKind, Param, UnaryKind,
        param_kinds_from,
    },
    memory::Memory,
};
use anyhow::anyhow;

#[derive(Debug, PartialEq, Eq)]
pub struct Executor {
    memory: Memory,
    instruction_pointer: usize,
    input: Option<i32>,
    output: Option<i32>,
}

impl Executor {
    pub fn new(memory: Memory, input: Option<i32>) -> Executor {
        Self {
            memory,
            instruction_pointer: 0,
            input,
            output: None,
        }
    }

    pub fn output(&self) -> Option<i32> {
        self.output
    }

    pub fn memory_state(&self) -> &Vec<i32> {
        self.memory.state()
    }

    pub fn set_instruction_addr(&mut self, i: usize) -> Result<(), PuterError> {
        match self.memory.check_addr(i) {
            Ok(_) => {
                if i > self.memory.len() {
                    return Err(PuterError::TargetInstructionPositionOutOfMemoryBounds);
                }
                self.instruction_pointer = i;
                Ok(())
            }
            Err(e) => Err(PuterError::MemoryError(e)),
        }
    }

    pub fn advance_instruction_addr(&mut self, places: usize) -> Result<(), PuterError> {
        let curr_addr = self.instruction_pointer;
        match self.memory.check_addr(curr_addr) {
            Ok(_) => {
                let target_addr = curr_addr + places;
                if target_addr > self.memory.len() {
                    return Err(PuterError::TargetInstructionPositionOutOfMemoryBounds);
                }
                self.instruction_pointer = curr_addr + places;
                Ok(())
            }
            Err(e) => Err(PuterError::MemoryError(e)),
        }
    }

    pub fn read_instruction_at(&self, instruction_index: usize) -> Result<Instruction, PuterError> {
        let op_code_val = self.memory.read_value_at(instruction_index)?;

        let op_code_val =
            u32::try_from(op_code_val).map_err(|e| PuterError::Uncategorized(anyhow!("{e}")))?;
        let op_code = OpCode::try_from(op_code_val)?;
        let instr_vals = self
            .memory
            .read_values_from(instruction_index, instruction_index + 1 + op_code.arity())?;

        Ok(Instruction::try_from(instr_vals.as_slice())?)
    }

    pub fn read_id_at(&self, instruction_index: usize) -> Result<InstructionData, PuterError> {
        let op_code_full = self.memory.read_value_at(instruction_index)?;
        let op_code_val =
            u32::try_from(op_code_full).map_err(|e| PuterError::Uncategorized(anyhow!("{e}")))?;

        let op_kind = OpKind::try_from(&op_code_val)?;
        let param_kinds = param_kinds_from(&op_code_val)?;

        let end_mem_index = match op_kind {
            OpKind::Empty(_) => {
                return Ok(InstructionData::Empty {
                    op: EmptyKind::EndProgram,
                });
            }
            ref other => other.arity() + instruction_index + 1,
        };

        let mem_vals = self
            .memory
            .read_values_from(instruction_index + 1, end_mem_index)?;

        let params = param_kinds
            .into_iter()
            .zip(mem_vals.iter().copied())
            .map(Param::try_from)
            .collect::<Result<Vec<Param>, _>>()?;

        Ok(InstructionData::try_from((op_kind, params.as_slice()))?)
    }

    pub fn set_value_at(&mut self, pos: usize, val: i32) -> Result<(), PuterError> {
        self.memory.set_value_at(pos, val)?;
        Ok(())
    }

    pub fn apply_id(&mut self, id: InstructionData) -> Result<(), PuterError> {
        match id {
            InstructionData::Unary { op, value } => match op {
                UnaryKind::SetInput => {
                    let input = self
                        .input
                        .ok_or_else(|| PuterError::InputInstructionReceivedWithoutInput)?;

                    let i = match value {
                        Param::Positional(i) => i,
                        Param::Immediate(i) => u32::try_from(i)
                            .map_err(|e| PuterError::Uncategorized(anyhow!("{e}")))?,
                    };
                    self.memory.set_value_at(i as usize, input)?;
                    self.advance_instruction_addr(id.kind().arity() + 1)?
                }
                UnaryKind::Output => {
                    let val = self.memory.resolve(value)?;
                    self.output = Some(val);
                    self.advance_instruction_addr(id.kind().arity() + 1)?
                }
            },
            InstructionData::Binary { op, values } => {
                let v1 = self.memory.resolve(values[0])?;
                let v2 = self.memory.resolve(values[1])?;
                let v2 =
                    usize::try_from(v2).map_err(|e| PuterError::Uncategorized(anyhow!("{e}")))?;
                let should_jump = v1.ne(&0);
                match (should_jump, op) {
                    (true, BinaryKind::JumpIfTrue) => self.set_instruction_addr(v2)?,
                    (false, BinaryKind::JumpIfFalse) => self.set_instruction_addr(v2)?,
                    _ => self.advance_instruction_addr(id.kind().arity() + 1)?,
                }
            }
            InstructionData::BinaryDest {
                op,
                values,
                dest_reg,
            } => {
                let v1 = self.memory.resolve(values[0])?;
                let v2 = self.memory.resolve(values[1])?;
                let val = op.apply(v1, v2);
                self.memory.set_value_at(dest_reg, val)?;
                self.advance_instruction_addr(id.kind().arity() + 1)?
            }
            InstructionData::Empty { .. } => {}
            InstructionData::UnaryDest { .. } => {}
        }
        Ok(())
    }

    pub fn apply_instruction(&mut self, instr: Instruction) -> Result<(), PuterError> {
        let _ = match instr {
            Instruction::Add { p1, p2, dest_reg } => self.memory.add(p1, p2, dest_reg),
            Instruction::Multiply { p1, p2, dest_reg } => self.memory.prod(p1, p2, dest_reg),
            Instruction::EndProgram => Ok(()),
            Instruction::SetInput { p1 } => {
                let input = self
                    .input
                    .ok_or_else(|| PuterError::InputInstructionReceivedWithoutInput)?;
                Ok(self.memory.set_value_at(p1, input)?)
            }
            Instruction::Output { p1 } => {
                let output = self.memory.read_value_at(p1)?;
                self.output = Some(output);
                Ok(())
            }
            _ => todo!(),
        };

        Ok(())
    }

    pub fn read_value_at(&self, index: usize) -> Result<i32, PuterError> {
        Ok(self.memory.read_value_at(index)?)
    }

    pub fn read_values_from(&self, begin: usize, end: usize) -> Result<Vec<i32>, PuterError> {
        Ok(self.memory.read_values_from(begin, end)?)
    }

    pub fn run_until_end(&mut self, start_pos: usize) -> Result<(), PuterError> {
        self.instruction_pointer = start_pos;

        while self.instruction_pointer <= self.memory.len() {
            let id = self.read_id_at(self.instruction_pointer)?;
            if let InstructionData::Empty { op } = id {
                match op {
                    EmptyKind::EndProgram => return Ok(()),
                }
            }
            self.apply_id(id)?;
        }

        unreachable!()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    const DAY2_MEMORY_1: [i32; 12] = [1, 9, 10, 3, 2, 3, 11, 0, 99, 30, 40, 50];
    const DAY5_MEMORY_1: [i32; 5] = [1002, 4, 3, 4, 33];
    const DAY5_COMPARE_TO_8: [i32; 47] = [
        3, 21, 1008, 21, 8, 20, 1005, 20, 22, 107, 8, 21, 20, 1006, 20, 31, //
        1106, 0, 36, 98, 0, 0, 1002, 21, 125, 20, 4, 20, 1105, 1, 46, 104, //
        999, 1105, 1, 46, 1101, 1000, 1, 20, 4, 20, 1105, 1, 46, 98, 99,
    ];

    #[rstest]
    #[case::positional_1(DAY2_MEMORY_1.to_vec(), 3500, 0)]
    fn test_exec_run_full(#[case] program: Vec<i32>, #[case] want: i32, #[case] at_index: usize) {
        let mut exec = Executor::new(Memory::new(program), None);
        exec.run_until_end(at_index).unwrap();
        let got = exec.read_value_at(at_index).unwrap();
        assert_eq!(want, got);
    }

    #[rstest]
    #[case::immediate_1(DAY5_MEMORY_1.to_vec(), 99, 4)]
    fn test_exec_run_single(#[case] program: Vec<i32>, #[case] want: i32, #[case] at_index: usize) {
        let mut exec = Executor::new(Memory::new(program), None);
        let instr = exec.read_instruction_at(0).unwrap();
        exec.apply_instruction(instr).unwrap();
        let got = exec.read_value_at(at_index).unwrap();
        assert_eq!(want, got);
    }

    #[rstest]
    #[case::below_8(DAY5_COMPARE_TO_8.to_vec(), 7, 999)]
    #[case::far_below_8(DAY5_COMPARE_TO_8.to_vec(), -5, 999)]
    #[case::equal_8(DAY5_COMPARE_TO_8.to_vec(), 8, 1000)]
    #[case::above_8(DAY5_COMPARE_TO_8.to_vec(), 9, 1001)]
    #[case::far_above_8(DAY5_COMPARE_TO_8.to_vec(), 100, 1001)]
    fn test_exec_run_output(#[case] program: Vec<i32>, #[case] input: i32, #[case] want: i32) {
        let mut exec = Executor::new(Memory::new(program), Some(input));
        exec.run_until_end(0).unwrap();
        assert_eq!(Some(want), exec.output());
    }
}
