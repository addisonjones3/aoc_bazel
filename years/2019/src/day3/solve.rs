use anyhow::{Error, anyhow};

use hack::Solver;

use crate::day3::wire::{
    closest_coord, lowest_intersection_wire_distance, manhattan_distance, parse_wires,
};

pub const DAY3_SOLVER: Solver = Solver { part1, part2 };

pub fn part1(input: &str) -> Result<String, Error> {
    let (_, wires) = parse_wires(input).map_err(|e| anyhow!("{e}"))?;

    let wire_intersections = wires[0].interset(&wires[1]);
    let min_coord =
        closest_coord(0, 0, &wire_intersections).ok_or(anyhow!("wire list was empty"))?;
    let man_dist = manhattan_distance(0, 0, min_coord);
    Ok(format!("{man_dist}"))
}

pub fn part2(input: &str) -> Result<String, Error> {
    let (_, wires) = parse_wires(input).map_err(|e| anyhow!("{e}"))?;

    let wire_dist =
        lowest_intersection_wire_distance(&wires[0], &wires[1]).expect("should get dist");
    Ok(format!("{wire_dist}"))
}
