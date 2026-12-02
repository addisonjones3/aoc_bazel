use anyhow::{Error, anyhow};

use hack::Solver;

use crate::day2::robit::{ColorTrack, parse_program};

pub const DAY2_SOLVER: Solver = Solver { part1, part2 };

pub fn part1(input: &str) -> Result<String, Error> {
    let (_, program) = parse_program(input).map_err(|e| anyhow!("{e}"))?;
    let (_, pattern) = parse_program("roygbv").map_err(|e| anyhow!("{e}"))?;

    let ct = ColorTrack::new(pattern);

    let program_dist = ct.run_program(&program)?;

    Ok(format!("{program_dist}"))
}

pub fn part2(input: &str) -> Result<String, Error> {
    let (_, program) = parse_program(input).map_err(|e| anyhow!("{e}"))?;
    let (_, pattern) = parse_program("roygbv").map_err(|e| anyhow!("{e}"))?;

    let ct = ColorTrack::new(pattern);
    let new_prog = ct.maximize_program_distance(program);

    let program_dist = ct.run_program(&new_prog)?;

    Ok(format!("{program_dist}"))
}
