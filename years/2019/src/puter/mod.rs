pub mod executor;
pub mod instruction;
pub mod memory;
pub mod parsers;

use anyhow::Error;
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
    InputProvidedButNotFirstInstruction,
    TooFewParamsForOpCode,
    InvalidPositionalParam,
}

impl std::error::Error for PuterError {}

impl Display for PuterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
