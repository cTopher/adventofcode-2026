pub use crate::model::*;
use std::fs;

mod model;

#[must_use]
pub fn input() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap()
}

#[must_use]
pub fn part_1(input: &str) -> u64 {
    let Ok(program) = input.parse::<Program>();
    program.distance()
}

#[must_use]
pub fn part_2(input: &str) -> u64 {
    let Ok(_) = input.parse::<Program>();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(part_1("obbvb"), 16);
        assert_eq!(part_1("roygbv"), 11);
        assert_eq!(part_1("vbgyor"), 30);
        assert_eq!(part_1("vvvvvv"), 35);
    }

    #[test]
    fn example_2() {
        assert_eq!(part_2(""), 0);
    }

    #[test]
    fn part_1_answer() {
        assert_eq!(part_1(&input()), 0);
    }

    #[test]
    fn part_2_answer() {
        assert_eq!(part_2(&input()), 0);
    }
}
