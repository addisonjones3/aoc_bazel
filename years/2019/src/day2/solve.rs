use anyhow::Error;

use hack::Solver;

use crate::puter::{executor::Executor, parsers::parse_executor};

pub const DAY2_SOLVER: Solver = Solver { part1, part2 };

pub fn part1(input: &str) -> Result<String, Error> {
    let (_, mut exec) = parse_executor(input).expect("could not parse memory");
    exec.set_value_at(1, 12)?;
    exec.set_value_at(2, 2)?;
    exec.run_until_end(0, None)?;

    let val_at_0 = exec.read_value_at(0)?;
    Ok(format!("{val_at_0}"))
}

const DAY_2_GOAL_NUMBER: usize = 19690720;

pub fn part2(input: &str) -> Result<String, Error> {
    let (_, mut exec) = parse_executor(input).expect("could not parse memory");
    let mem_copy = exec.memory.clone();
    exec.run_until_end(0, None)?;
    let initial_run_val_at_0 = exec.read_value_at(0)?;

    let mut exec = Executor::new(mem_copy.clone(), None);
    exec.set_value_at(1, 1)?;
    exec.run_until_end(0, None)?;
    let val_1_1 = exec.read_value_at(0)?;
    let reg_1_incr_amt = val_1_1 - initial_run_val_at_0;
    eprintln!("reg 1 incr amt: {reg_1_incr_amt}");

    let mut exec = Executor::new(mem_copy.clone(), None);
    exec.set_value_at(2, 1)?;
    exec.run_until_end(0, None)?;
    let val_2_1 = exec.read_value_at(0)?;
    let reg_2_incr_amt = val_2_1 - initial_run_val_at_0;
    eprintln!("reg 1 incr amt: {reg_2_incr_amt}");

    let noun_count = DAY_2_GOAL_NUMBER / reg_1_incr_amt;
    let noun_val = 100 * noun_count;
    eprintln!("noun_val: {noun_val}");

    let mut exec = Executor::new(mem_copy.clone(), None);
    exec.set_value_at(1, noun_count)?;
    exec.run_until_end(0, None)?;

    let first_3_after = exec.read_values_at(0, 3)?;
    eprintln!("{first_3_after:?}");

    let final_at_0 = exec.read_value_at(0)?;
    let verb_val = DAY_2_GOAL_NUMBER - final_at_0;

    let mut final_exec = Executor::new(mem_copy.clone(), None);
    final_exec.set_value_at(1, noun_count)?;
    final_exec.set_value_at(2, verb_val)?;
    final_exec.run_until_end(0, None)?;

    let final_at_0 = final_exec.read_value_at(0)?;
    eprintln!("{final_at_0}");

    let answer_val = (100 * noun_count) + verb_val;

    Ok(format!("{answer_val}"))
}
