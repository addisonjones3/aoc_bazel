use std::collections::HashSet;

use anyhow::{Error, anyhow};
use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{alphanumeric1, line_ending},
    combinator::map_res,
    multi::{separated_list0, separated_list1},
};

#[derive(Debug, PartialOrd, Ord, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coord {
    pub x: i32,
    pub y: i32,
}

impl Coord {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wire {
    pub coords: HashSet<Coord>,
    pub runs: Vec<Run>,
    pub end: (i32, i32),
}

impl Wire {
    pub fn new(runs: Vec<Run>) -> Self {
        let mut coords = HashSet::new();
        let mut last_coord: Coord = Coord { x: 0, y: 0 };

        for run in runs.iter() {
            run.coords_from_coord(last_coord)
                .iter()
                .map(|c| {
                    coords.insert(*c);
                    last_coord = *c;
                })
                .collect()
        }

        Self {
            runs,
            coords,
            end: (last_coord.x, last_coord.y),
        }
    }

    pub fn interset(&self, other: &Wire) -> Vec<Coord> {
        self.coords.intersection(&other.coords).copied().collect()
    }

    // pub fn distance_to_coord(&self, coord: Coord) -> Result<usize, Error> {
    pub fn distance_to_coord(&self, coord: &Coord) -> Result<usize, Error> {
        let mut dist: usize = 0;
        let mut last_coord: Coord = Coord { x: 0, y: 0 };

        for run in self.runs.iter() {
            if run
                .coords_from_coord(last_coord)
                .iter()
                .find(|c| {
                    dist += 1;
                    last_coord = **c;
                    // **c == coord
                    *c == coord
                })
                .is_some()
            {
                return Ok(dist);
            }
        }

        Err(anyhow!("coord {coord:?} not on wire"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run {
    Up(usize),
    Down(usize),
    Left(usize),
    Right(usize),
}

impl TryFrom<&str> for Run {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut value_chars = value.chars();
        let direction = value_chars
            .next()
            .ok_or_else(|| anyhow!("no first member of run str"))?;
        let length: usize = String::from_iter(value_chars).parse::<usize>()?;
        match direction {
            'U' => Ok(Run::Up(length)),
            'D' => Ok(Run::Down(length)),
            'R' => Ok(Run::Right(length)),
            'L' => Ok(Run::Left(length)),
            _ => Err(anyhow!("invalid direction {direction}")),
        }
    }
}

impl Run {
    pub fn coords_from_coord(&self, from_coord: Coord) -> Vec<Coord> {
        let ((dx, dy), len): ((i32, i32), usize) = match self {
            Run::Up(len) => ((0, 1), *len),
            Run::Down(len) => ((0, -1), *len),
            Run::Left(len) => ((-1, 0), *len),
            Run::Right(len) => ((1, 0), *len),
        };

        (1..=len as i32)
            .map(|i| Coord::new(from_coord.x + dx * i, from_coord.y + dy * i))
            .collect()
    }
}

pub fn manhattan_distance(x: i32, y: i32, coord: &Coord) -> usize {
    (coord.x.abs_diff(x) + coord.y.abs_diff(y)) as usize
}

pub fn closest_coord(x: i32, y: i32, coords: &[Coord]) -> Option<&Coord> {
    coords
        .iter()
        .min_by_key(|&coord| manhattan_distance(x, y, coord))
}

pub fn lowest_intersection_wire_distance(wire1: &Wire, wire2: &Wire) -> Result<usize, Error> {
    let intersections = wire1.interset(wire2);

    let lowest_dist: usize = 999_999;

    intersections.iter().try_fold(lowest_dist, |acc, coord| {
        let wire1_dist = wire1.distance_to_coord(coord)?;
        let wire2_dist = wire2.distance_to_coord(coord)?;
        if wire1_dist + wire2_dist < acc {
            Ok(wire1_dist + wire2_dist)
        } else {
            Ok(acc)
        }
    })
}

pub fn parse_wires(input: &str) -> IResult<&str, Vec<Wire>> {
    separated_list0(line_ending, parse_runs)
        .map(|run_lines| run_lines.into_iter().map(Wire::new).collect())
        .parse(input)
}

fn parse_runs(input: &str) -> IResult<&str, Vec<Run>> {
    separated_list1(tag(","), parse_run).parse(input)
}

fn parse_run(input: &str) -> IResult<&str, Run> {
    map_res(alphanumeric1, Run::try_from).parse(input)
}

#[cfg(test)]
mod test {
    use super::*;

    const BASIC_RUNS: [Run; 4] = [Run::Right(8), Run::Up(5), Run::Left(5), Run::Down(3)];
    const BASIC_RUN_STR: &str = "R8,U5,L5,D3";
    const BASIC_WIRES_STR: &str = "R8,U5,L5,D3
U7,R6,D4,L4";

    #[test]
    fn test_parse_runs() {
        let (_, runs) = parse_runs(BASIC_RUN_STR).expect("couldn't parse run");
        assert_eq!(runs, BASIC_RUNS);
    }

    #[test]
    fn test_parse_wires() {
        let (_, wires) = parse_wires(BASIC_WIRES_STR).expect("couldn't parse wires");
        assert_eq!(wires.len(), 2);
    }

    #[test]
    fn test_run_from_str() {
        let got = Run::try_from("R8").expect("couldn't parse R8");
        assert_eq!(Run::Right(8), got);
    }

    #[test]
    fn test_run_wire() {
        let w = Wire::new(vec![Run::Right(8)]);
        assert_eq!(w.end, (8, 0));
    }

    #[test]
    fn test_run_full_wire() {
        let (_, got_w) = parse_wires(BASIC_RUN_STR).expect("should parse single wire");
        assert_eq!(got_w[0].end, (3, 2));
    }

    #[test]
    fn test_wire_dist() {
        let (_, got_w) = parse_wires(BASIC_RUN_STR).expect("should parse single wire");
        let dist = got_w[0]
            .distance_to_coord(&Coord { x: 3, y: 3 })
            .expect("should be on wire");
        assert_eq!(dist, 20);
    }

    #[test]
    fn test_lowest_wire_dist() {
        let (_, got_wires) = parse_wires(BASIC_WIRES_STR).expect("should parse single wire");
        let dist = lowest_intersection_wire_distance(&got_wires[0], &got_wires[1])
            .expect("should get dist");

        assert_eq!(dist, 30);
    }

    #[test]
    fn test_run_all_wires() {
        let expected_ends = [(3, 2), (2, 3)];
        let (_, got_wires) = parse_wires(BASIC_WIRES_STR).expect("should parse single wire");

        assert_eq!([got_wires[0].end, got_wires[1].end], expected_ends);
    }

    #[test]
    fn test_wire_intersections() {
        let expected_intersection = [Coord { x: 6, y: 5 }, Coord { x: 3, y: 3 }];
        let (_, got_wires) = parse_wires(BASIC_WIRES_STR).expect("should parse single wire");

        let got_intersection: Vec<Coord> = got_wires[0]
            .coords
            .intersection(&got_wires[1].coords)
            .copied()
            .collect();
        assert_eq!(expected_intersection, got_intersection.as_slice());
    }

    #[test]
    fn test_min_manhattan_dist() {
        let (_, got_wires) = parse_wires(BASIC_WIRES_STR).expect("should parse single wire");

        let got_intersection = got_wires[0].interset(&got_wires[1]);
        let got_coord = closest_coord(0, 0, &got_intersection).expect("should return some coord");
        assert_eq!(6, manhattan_distance(0, 0, got_coord));
    }
}
