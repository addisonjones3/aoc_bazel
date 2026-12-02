use anyhow::{Error, anyhow};

use hack::Solver;

use crate::day4::password::{count_passwords_from_range, parse_range};

pub const DAY4_SOLVER: Solver = Solver { part1, part2 };

pub fn part1(input: &str) -> Result<String, Error> {
    let (_, (from, to)) = parse_range(input).map_err(|e| anyhow!("{e}"))?;
    let password_count = count_passwords_from_range(from, to, false);

    Ok(format!("{password_count}"))
}

pub fn part2(input: &str) -> Result<String, Error> {
    let (_, (from, to)) = parse_range(input).map_err(|e| anyhow!("{e}"))?;
    let password_count = count_passwords_from_range(from, to, true);

    Ok(format!("{password_count}"))
}
