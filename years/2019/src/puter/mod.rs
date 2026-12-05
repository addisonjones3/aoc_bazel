pub mod executor;
pub mod instruction;
pub mod memory;
pub mod parsers;

use anyhow::{Error, anyhow};
use instruction::InstructionError;
use memory::MemoryError;
use std::fmt::Display;

#[derive(Debug)]
pub enum PuterError {
    Uncategorized(Error),
    BadInstructionRead(Error),
    InvalidInstructionValue(usize),
    InvalidOpCodeValue(u32),
    InvalidParamType,
    NoValueAtMemoryIndex(usize),
    NoValuesAtMemoryRange,
    InvalidParams(Error),
    InputProvidedButNoFirstInstruction,
    InputInstructionReceivedWithoutInput,
    TooFewParamsForOpCode,
    InvalidPositionalParam,
    TargetInstructionPositionOutOfMemoryBounds,
    MemoryError(MemoryError),
    InstructionError(InstructionError),
}

impl std::error::Error for PuterError {}

impl Display for PuterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl From<MemoryError> for PuterError {
    fn from(e: MemoryError) -> Self {
        Self::MemoryError(e)
    }
}

impl From<InstructionError> for PuterError {
    fn from(e: InstructionError) -> Self {
        Self::InstructionError(e)
    }
}
