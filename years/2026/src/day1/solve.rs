use itertools::Itertools;

use anyhow::Error;

use hack::Solver;
pub const DAY1_SOLVER: Solver = Solver { part1, part2 };

pub fn part1(input: &str) -> Result<String, Error> {
    let most_common_counts_product = input
        .lines()
        .filter_map(|num| num.parse::<u32>().ok())
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, count)| std::cmp::Reverse(count))
        .map(|(num, _)| num)
        .take(3)
        .product::<u32>();

    Ok(format!("{most_common_counts_product:?}"))
}

pub fn part2(input: &str) -> Result<String, Error> {
    let least_common_counts_product = input
        .lines()
        .filter_map(|num| num.parse::<u32>().ok())
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, count)| count)
        .map(|(num, _)| num)
        .take(3)
        .product::<u32>();

    Ok(format!("{least_common_counts_product:?}"))
}
