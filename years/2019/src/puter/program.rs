use std::{
    fmt::Display,
    ops::{Add, Mul},
};

use anyhow::{Error, anyhow};

#[derive(Debug)]
pub enum PuterError {
    BadInstructionRead(Error),
    InvalidInstructionValue(usize),
    NoValueAtMemoryIndex(usize),
    NoValuesAtMemoryRange,
    InvalidParams(Error),
    InputProvidedButNotFirstInstruction,
}

impl Display for PuterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for PuterError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Sum(Params),
    Mult(Params),
    Input(usize),
    Ouput(usize),
    EndProgram,
}

impl TryFrom<&[usize]> for Instruction {
    type Error = PuterError;

    fn try_from(vals: &[usize]) -> Result<Self, Self::Error> {
        let instr_type_val = vals[0];
        match instr_type_val {
            1 => {
                let op_vals = Params::try_from(&vals[1..])?;
                Ok(Instruction::Sum(op_vals))
            }
            2 => {
                let op_vals = Params::try_from(&vals[1..])?;
                Ok(Instruction::Mult(op_vals))
            }
            99 => Ok(Instruction::EndProgram),
            _ => Err(PuterError::InvalidInstructionValue(instr_type_val)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Params {
    pub val_1: usize,
    pub val_2: usize,
    pub target_pos: usize,
}

impl TryFrom<&[usize]> for Params {
    type Error = PuterError;

    fn try_from(values: &[usize]) -> Result<Self, Self::Error> {
        match values {
            [val_1, val_2, target_pos] => Ok(Self {
                val_1: *val_1,
                val_2: *val_2,
                target_pos: *target_pos,
            }),
            _ => Err(PuterError::InvalidParams(anyhow!(
                "could not create Params from {values:?}"
            ))),
        }
    }
}

#[derive(Debug)]
pub struct Executor {
    pub memory: Vec<usize>,
    instruction_pointer: usize,
}

impl Executor {
    pub fn new(mem_vals: Vec<usize>) -> Executor {
        Self {
            memory: mem_vals,
            instruction_pointer: 0,
        }
    }

    pub fn read_instruction_at(
        &self,
        instruction_index: usize,
    ) -> Result<(Instruction, usize), PuterError> {
        let instr_num = self
            .memory
            .get(instruction_index)
            .ok_or(PuterError::NoValueAtMemoryIndex(instruction_index))?;

        let mut next_instruction_pointer = 0;
        let instr_vals = match instr_num {
            1 | 2 => {
                next_instruction_pointer += instruction_index + 4;
                self.read_values_at(instruction_index, instruction_index + 4)?
            }
            99 => return Ok((Instruction::EndProgram, instruction_index + 1)),
            _ => unreachable!(),
        };

        match Instruction::try_from(instr_vals.as_slice()) {
            Ok(i) => Ok((i, next_instruction_pointer)),
            Err(e) => Err(e),
        }
    }

    pub fn set_value_at(&mut self, pos: usize, val: usize) -> Result<(), PuterError> {
        let mem_val = self
            .memory
            .get_mut(pos)
            .ok_or(PuterError::NoValueAtMemoryIndex(pos))?;
        *mem_val = val;
        Ok(())
    }

    pub fn apply_instruction(&mut self, instr: Instruction) -> Result<(), PuterError> {
        let (new_val, target_pos) = match instr {
            Instruction::Sum(op_vals) => {
                let val_1 = self.read_value_at(op_vals.val_1)?;
                let val_2 = self.read_value_at(op_vals.val_2)?;
                (val_1.add(val_2), op_vals.target_pos)
            }
            Instruction::Mult(op_vals) => {
                let val_1 = self.read_value_at(op_vals.val_1)?;
                let val_2 = self.read_value_at(op_vals.val_2)?;
                (val_1.mul(val_2), op_vals.target_pos)
            }
            Instruction::EndProgram => return Ok(()),
            _ => todo!(),
        };

        let target_val = self
            .memory
            .get_mut(target_pos)
            .ok_or(PuterError::NoValueAtMemoryIndex(target_pos))?;

        *target_val = new_val;

        Ok(())
    }

    pub fn read_and_apply_instrution(
        &mut self,
        instruction_index: usize,
    ) -> Result<usize, PuterError> {
        let (instr, next_pos) = self.read_instruction_at(instruction_index)?;
        self.apply_instruction(instr)?;
        Ok(next_pos)
    }

    pub fn read_value_at(&self, index: usize) -> Result<usize, PuterError> {
        Ok(self
            .memory
            .get(index)
            .copied()
            .ok_or(PuterError::NoValuesAtMemoryRange))?
    }

    pub fn read_values_at(&self, begin: usize, end: usize) -> Result<Vec<usize>, PuterError> {
        Ok((begin..end)
            .into_iter()
            .map(|i| self.memory.get(i).copied())
            .collect::<Option<_>>()
            .ok_or(PuterError::NoValuesAtMemoryRange))?
    }

    pub fn run_until_end(
        &mut self,
        start_pos: usize,
        input: Option<usize>,
    ) -> Result<(), PuterError> {
        self.instruction_pointer = start_pos;

        if let Some(i) = input {
            let (instr, next_pos) = self.read_instruction_at(self.instruction_pointer)?;
            if let Instruction::Input(target_pos) = instr {
                self.set_value_at(target_pos, i)?;
            } else {
                return Err(PuterError::InputProvidedButNotFirstInstruction);
            }
            self.instruction_pointer = next_pos;
        }

        while self.instruction_pointer <= self.memory.len() {
            let (instr, next_pos) = self.read_instruction_at(self.instruction_pointer)?;

            if let Instruction::EndProgram = instr {
                return Ok(());
            }

            self.apply_instruction(instr)?;
            self.instruction_pointer = next_pos;
        }

        unreachable!()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const INSTR_1: Instruction = Instruction::Sum(Params {
        val_1: 9,
        val_2: 10,
        target_pos: 3,
    });

    fn simple_exec() -> Executor {
        Executor::new(vec![0, 0, 2, 3])
    }

    fn full_exec() -> Executor {
        Executor::new(vec![1, 9, 10, 3, 2, 3, 11, 0, 99, 30, 40, 50])
    }

    const FULL_EXEC_OUTPUT: [usize; 12] = [3500, 9, 10, 70, 2, 3, 11, 0, 99, 30, 40, 50];

    #[test]
    fn test_execute_add() {
        let mut exec = simple_exec();
        let op_vals = Params {
            val_1: 2,
            val_2: 3,
            target_pos: 0,
        };

        exec.apply_instruction(Instruction::Sum(op_vals))
            .expect("should apply");

        let add_val = exec.read_value_at(0).expect("should get value");

        assert_eq!(add_val, 5);

        exec.apply_instruction(Instruction::Mult(op_vals))
            .expect("should apply");

        let mult_val = exec.read_value_at(0).expect("should get value");

        assert_eq!(mult_val, 6);
    }

    #[test]
    fn test_read_and_apply_instruction() {
        let mut exec = full_exec();

        let (instr_1, next_pos) = exec.read_instruction_at(0).expect("expected instruction");
        assert_eq!(instr_1, INSTR_1);
        assert_eq!(next_pos, 4);

        exec.apply_instruction(instr_1)
            .expect("expected apply success");

        let new_val = exec.read_value_at(3).expect("couldn't get new val");
        assert_eq!(new_val, 70);
    }

    #[test]
    fn test_run_until_end() {
        let mut exec = full_exec();
        exec.run_until_end(0, None).expect("puter should run");

        assert_eq!(exec.memory, FULL_EXEC_OUTPUT);
    }
}
