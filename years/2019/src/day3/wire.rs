use std::collections::{
    HashMap, HashSet,
    hash_map::Entry::{Occupied, Vacant},
};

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
    x: i32,
    y: i32,
}

impl Coord {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

// impl IdHashItem for Coord {
//     type Key<'a> = (&'a i32, &'a i32);

//     fn key(&self) -> Self::Key<'_> {
//         (&self.x, &self.y)
//     }

//     id_upcast!();
// }

#[derive(Debug, PartialEq, Eq)]
pub struct Wire {
    pub coords: HashSet<Coord>,
    pub runs: Vec<Run>,
}

impl Wire {
    pub fn new(runs: Vec<Run>) -> Self {
        Self {
            runs,
            coords: HashSet::new(),
        }
    }
}

pub struct WireMap {
    map: HashMap<Coord, usize>,
}

impl WireMap {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn map_wire(&mut self, wire: &Wire) -> Result<(i32, i32), Error> {
        let mut map_x: i32 = 0;
        let mut map_y: i32 = 0;

        for run in wire.runs.iter() {
            run.coords(map_x, map_y)
                .iter()
                .map(|c| {
                    match self.map.entry(*c) {
                        Occupied(mut c_found) => {
                            *c_found.get_mut() += 1;
                            eprintln!("intersection at {c:?}");
                        }
                        Vacant(c_vac) => {
                            c_vac.insert(1);
                        }
                    };
                    match run {
                        Run::Up(_) => map_y += 1,
                        Run::Down(_) => map_y -= 1,
                        Run::Left(_) => map_x -= 1,
                        Run::Right(_) => map_x += 1,
                    }
                })
                .collect()
        }

        Ok((map_x, map_y))
    }
}

impl Default for WireMap {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, PartialEq, Eq)]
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
            .ok_or(anyhow!("no first member of run str"))?;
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
    pub fn coords(&self, start_x: i32, start_y: i32) -> Vec<Coord> {
        let ((dx, dy), len): ((i32, i32), usize) = match self {
            Run::Up(len) => ((0, 1), *len),
            Run::Down(len) => ((0, -1), *len),
            Run::Left(len) => ((-1, 0), *len),
            Run::Right(len) => ((1, 0), *len),
        };

        (1..=len as i32)
            .map(|i| Coord::new(start_x + dx * i, start_y + dy * i))
            .collect()
    }
}

fn parse_wires(input: &str) -> IResult<&str, Vec<Wire>> {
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
        let mut map = WireMap::new();
        let w = Wire::new(vec![Run::Right(8)]);
        let got = map.map_wire(&w).expect("couldn't map wire");
        assert_eq!(got, (8, 0));
    }

    #[test]
    fn test_run_full_wire() {
        let mut map = WireMap::new();
        let (_, got_w) = parse_wires(BASIC_RUN_STR).expect("should parse single wire");
        let got = map.map_wire(&got_w[0]).expect("couldn't map wire");
        assert_eq!(got, (3, 2));
    }

    #[test]
    fn test_run_all_wires() {
        let mut map = WireMap::new();
        let expected_ends = [(3, 2), (2, 3)];
        let (_, got_wires) = parse_wires(BASIC_WIRES_STR).expect("should parse single wire");
        for (i, wire) in got_wires.iter().enumerate() {
            let got = map.map_wire(wire).expect("couldn't map wire");
            assert_eq!(got, expected_ends[i]);
        }

        let intersections: Vec<Coord> = map
            .map
            .iter()
            .filter_map(|(c, i)| match i > &1 {
                true => Some(*c),
                false => None,
            })
            .collect();
        eprintln!("{intersections:?}");
        panic!()
    }
}
