use crate::puter::memory::Memory;
use nom::{
    IResult, Parser, bytes::complete::tag, character::complete::i32 as parse_i32,
    multi::separated_list1,
};

pub fn parse_memory(input: &str) -> IResult<&str, Memory> {
    separated_list1(tag(","), parse_i32)
        .map(Memory::new)
        .parse(input)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::puter::executor::Executor;

    const FULL_PROG_STR: &str = "1,9,10,3,2,3,11,0,99,30,40,50";
    const FULL_MEMORY: [i32; 12] = [1, 9, 10, 3, 2, 3, 11, 0, 99, 30, 40, 50];

    #[test]
    fn test_parse_executor() {
        let res: IResult<&str, Vec<i32>> =
            separated_list1(tag(","), parse_i32).parse(FULL_PROG_STR);
        let (_, memvec) = res.expect("nope");
        let (_, memory) = parse_memory(FULL_PROG_STR).expect("can't parse program");
        let exec = Executor::new(memory, None);
        assert_eq!(exec.memory_state(), &memvec);
        let first_instr_vals = exec.read_values_from(0, 4).unwrap();
        dbg!(first_instr_vals);
    }

    #[test]
    fn test_parse_memory() {
        let (_, got_mem) = parse_memory(FULL_PROG_STR).unwrap();
        assert_eq!(got_mem.state(), &FULL_MEMORY);
    }
}
