pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod parsers;
pub mod puter;

use hack::Solver;

pub const SOLVERS: &[Solver] = &[
    day1::solve::DAY1_SOLVER,
    day2::solve::DAY2_SOLVER,
    day3::solve::DAY3_SOLVER,
    day4::solve::DAY4_SOLVER,
    day5::solve::DAY5_SOLVER,
];
