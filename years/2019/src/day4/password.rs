use nom::{
    IResult, Parser, bytes::complete::tag, character::complete::u32 as parse_u32,
    sequence::separated_pair,
};

pub fn parse_range(input: &str) -> IResult<&str, (u32, u32)> {
    separated_pair(parse_u32, tag("-"), parse_u32).parse(input)
}

pub fn count_passwords_from_range(from: u32, to: u32, needs_pair: bool) -> u32 {
    let mut digits: Vec<u8> = from
        .to_string()
        .chars()
        .map(|c| c.to_digit(10).unwrap() as u8)
        .collect();
    let to_digits: Vec<u8> = to
        .to_string()
        .chars()
        .map(|c| c.to_digit(10).unwrap() as u8)
        .collect();

    let mut count_passwords = 0;

    while digits != to_digits {
        let mut is_ascending = true;
        let mut has_dupe = false;
        let mut too_many_dupes = false;
        let mut peek_digits = digits.iter().peekable();
        if let Some(mut last) = peek_digits.next() {
            loop {
                let mut dupe_count: u32 = 1;
                while peek_digits.next_if_eq(&last).is_some() {
                    dupe_count += 1;
                }

                if needs_pair && !has_dupe {
                    has_dupe = dupe_count == 2;
                } else if dupe_count > 1 {
                    has_dupe = true;
                }

                match peek_digits.next_if(|&d| d >= last) {
                    Some(d) => last = d,
                    None => break,
                }
            }
        }

        let is_ascending = peek_digits.peek().is_none();

        if is_ascending && has_dupe && !too_many_dupes {
            count_passwords += 1;
        };

        let next_val: u32 = digits.iter().fold(0_u32, |acc, d| acc * 10 + (*d as u32)) + 1;
        digits = next_val
            .to_string()
            .chars()
            .map(|c| c.to_digit(10).unwrap() as u8)
            .collect();
    }

    count_passwords
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_valid_passwords() {
        let pws = count_passwords_from_range(111, 300, false);
        assert_eq!(pws, 32);
    }

    // 140 too low
}
