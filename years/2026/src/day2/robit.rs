use itertools::{Itertools, repeat_n};
use std::collections::{BTreeMap, HashMap};

use anyhow::{Error, anyhow};
use nom::{IResult, Parser, character::complete::anychar, combinator::map_res, multi::many0};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(anyhow!("{value} not a valid color instruction")),
        }
    }
}

pub struct ColorTrack {
    pattern: BTreeMap<Color, usize>,
}

impl ColorTrack {
    pub fn new(pattern: Vec<Color>) -> Self {
        let color_index_map: BTreeMap<Color, usize> =
            pattern.iter().enumerate().map(|(i, c)| (*c, i)).collect();
        Self {
            pattern: color_index_map,
        }
    }

    pub fn distance(&self, from: Color, to: Color) -> Option<u8> {
        let i_from: i32 = self
            .pattern
            .get(&from)
            .and_then(|i| i32::try_from(*i).ok())?;
        let i_to: i32 = self.pattern.get(&to).and_then(|i| i32::try_from(*i).ok())?;

        if from == to {
            Some(self.pattern.len() as u8)
        } else {
            Some(
                (i_to - i_from)
                    .rem_euclid(self.pattern.len() as i32)
                    .try_into()
                    .unwrap(),
            )
        }
    }

    pub fn run_program(&self, program: &Vec<Color>) -> Result<usize, Error> {
        let mut program = program.to_owned();
        let (first_color, _) = self
            .pattern
            .first_key_value()
            .ok_or(anyhow!("no first entry in pattern"))?;
        program.insert(0, *first_color);
        program
            .array_windows::<2>()
            .try_fold(0_usize, |acc, &[from, to]| {
                let dist = self
                    .distance(from, to)
                    .ok_or(anyhow!("could not get dist"))?;
                Ok(acc + dist as usize)
            })
    }

    pub fn maximize_program_distance(&self, program: Vec<Color>) -> Vec<Color> {
        let mut color_counts = program.into_iter().counts();

        let mut curr_color = self.pattern.first_key_value().map(|(c, _)| *c).unwrap();
        let mut new_prog: Vec<Color> = Vec::new();

        while !color_counts.is_empty() {
            let (next_farthest_color, count) =
                self.farthest_color(curr_color, &mut color_counts).unwrap();

            curr_color = next_farthest_color;
            new_prog.extend(repeat_n(next_farthest_color, count));

            eprintln!("new {color_counts:?}");
        }

        new_prog
    }

    pub fn farthest_color(
        &self,
        from: Color,
        color_counts: &mut HashMap<Color, usize>,
    ) -> Option<(Color, usize)> {
        let (color, _) = color_counts
            .keys()
            .map(|c| {
                let dist = self.distance(from, *c).unwrap();
                (*c, dist as usize)
            })
            .max_by_key(|(_, dist)| *dist)?;
        color_counts.remove_entry(&color)
    }
}

pub fn parse_program(input: &str) -> IResult<&str, Vec<Color>> {
    many0(map_res(anychar, Color::try_from)).parse(input)
}

#[cfg(test)]
mod test {

    use super::*;

    fn new_basic_color_track() -> ColorTrack {
        ColorTrack::new(BASIC_PATTERN_COLORS.to_vec())
    }

    const BASIC_PROGRAM: &str = "obbvb";
    const BASIC_PROGRAM_COLORS: [Color; 5] = [
        Color::Orange,
        Color::Blue,
        Color::Blue,
        Color::Violet,
        Color::Blue,
    ];

    const BASIC_PATTERN_COLORS: [Color; 6] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];

    const PART2_EXAMPLE_PROG: [Color; 6] = [
        Color::Red,
        Color::Yellow,
        Color::Blue,
        Color::Red,
        Color::Yellow,
        Color::Blue,
    ];

    #[test]
    fn test_parse_program() {
        let (_, got_colors) = parse_program(BASIC_PROGRAM).expect("should parse colors");
        assert_eq!(got_colors, BASIC_PROGRAM_COLORS);
    }

    #[test]
    fn test_color_dist() {
        let ct = new_basic_color_track();

        let r_to_o = ct.distance(Color::Red, Color::Orange).unwrap();
        assert_eq!(1, r_to_o);
        let v_to_r = ct.distance(Color::Violet, Color::Red).unwrap();
        assert_eq!(1, v_to_r);
    }

    #[test]
    fn test_program_dist() {
        let ct = new_basic_color_track();
        let dist = ct.run_program(&BASIC_PROGRAM_COLORS.to_vec()).unwrap();
        assert_eq!(dist, 16);
    }

    #[test]
    fn test_max_prog_dist() {
        let ct = new_basic_color_track();
        let new_prog = ct.maximize_program_distance(PART2_EXAMPLE_PROG.to_vec());
        let new_prog_dist = ct.run_program(&new_prog).unwrap();
        assert_eq!(new_prog_dist, 32);
    }
}
