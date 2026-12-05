use anyhow::{Error, anyhow};

use hack::Solver;

use crate::puter::{executor::Executor, parsers::parse_memory};

pub const DAY5_SOLVER: Solver = Solver { part1, part2 };

pub fn part1(input: &str) -> Result<String, Error> {
    let (_, memory) = parse_memory(input).map_err(|e| anyhow!("{e}"))?;

    let mut exec = Executor::new(memory, Some(1));
    exec.run_until_end(0)?;
    let output = exec.output().ok_or_else(|| anyhow!("expected output"))?;

    Ok(output.to_string())
}

pub fn part2(input: &str) -> Result<String, Error> {
    let (_, memory) = parse_memory(input).map_err(|e| anyhow!("{e}"))?;

    let mut exec = Executor::new(memory, Some(5));
    exec.run_until_end(0)?;
    let output = exec.output().ok_or_else(|| anyhow!("expected output"))?;

    Ok(output.to_string())
}
