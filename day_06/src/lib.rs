pub use crate::model::*;
use std::fs;

mod model;

#[must_use]
pub fn input() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap()
}

#[must_use]
pub fn part_1(input: &str) -> u16 {
    let Ok(manual) = input.parse::<InstructionManual>();
    manual.middle().id
}

#[must_use]
pub fn part_2(input: &str) -> u64 {
    let Ok(_) = input.parse::<InstructionManual>();
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example_1() {
        assert_eq!(part_1(EXAMPLE), 6);
    }

    #[test]
    fn example_2() {
        assert_eq!(part_2(EXAMPLE), 0);
    }

    #[test]
    fn part_1_answer() {
        assert_eq!(part_1(&input()), 600);
    }

    #[test]
    fn part_2_answer() {
        assert_eq!(part_2(&input()), 0);
    }
}
