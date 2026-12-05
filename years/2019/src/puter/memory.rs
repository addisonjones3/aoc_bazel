use crate::puter::instruction::Param;

use std::fmt::Display;

#[derive(Debug)]
pub enum MemoryError {
    NoValuesAtMemoryRange(usize, usize),
    NoValueAtMemoryIndex(usize),
    MemoryConversionError(std::num::TryFromIntError),
    IndexOutOfMemoryRange(usize),
    ImmediateModeForPositionalOnlyInstruction,
}

impl std::error::Error for MemoryError {}

impl Display for MemoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    items: Vec<i32>,
}

impl Memory {
    pub fn new(items: Vec<i32>) -> Self {
        Self { items }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn state(&self) -> &Vec<i32> {
        &self.items
    }

    pub fn set_value_at(&mut self, pos: usize, val: i32) -> Result<(), MemoryError> {
        let mem_val = self
            .items
            .get_mut(pos)
            .ok_or(MemoryError::NoValueAtMemoryIndex(pos))?;
        *mem_val = val;
        Ok(())
    }

    pub fn read_value_at(&self, index: usize) -> Result<i32, MemoryError> {
        Ok(self
            .items
            .get(index)
            .copied()
            .ok_or(MemoryError::NoValueAtMemoryIndex(index)))?
    }

    pub fn resolve(&self, param: Param) -> Result<i32, MemoryError> {
        match param {
            Param::Positional(i) => self.read_value_at(i as usize),
            Param::Immediate(v) => Ok(v),
        }
    }

    pub fn check_addr(&self, i: usize) -> Result<(), MemoryError> {
        if i < self.items.len() {
            Ok(())
        } else {
            Err(MemoryError::IndexOutOfMemoryRange(i))
        }
    }

    pub fn read_values_from(&self, begin: usize, end: usize) -> Result<Vec<i32>, MemoryError> {
        let items = (begin..end)
            .into_iter()
            .map(|i| self.items.get(i).copied())
            .collect::<Option<Vec<_>>>()
            .ok_or(MemoryError::NoValuesAtMemoryRange(begin, end))?;
        Ok(items)
    }

    pub fn add(&mut self, p1: Param, p2: Param, dest_reg: usize) -> Result<(), MemoryError> {
        let p1_val = self.get_param_val(p1)?;
        let p2_val = self.get_param_val(p2)?;

        self.set_value_at(dest_reg, p1_val + p2_val)
    }

    pub fn prod(&mut self, p1: Param, p2: Param, dest_reg: usize) -> Result<(), MemoryError> {
        let p1_val = self.get_param_val(p1)?;
        let p2_val = self.get_param_val(p2)?;

        self.set_value_at(dest_reg, p1_val * p2_val)
    }

    fn get_param_val(&self, p: Param) -> Result<i32, MemoryError> {
        match p {
            Param::Positional(i) => self.read_value_at(i as usize),
            Param::Immediate(val) => Ok(val),
        }
    }
}
