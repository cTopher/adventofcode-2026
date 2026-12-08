pub use crate::model::*;
use std::fs;

mod model;

#[must_use]
pub fn input() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap()
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    let Ok(map) = input.parse::<Map>();
    map.squares()
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    let Ok(map) = input.parse::<Map>();
    map.rotated_squares()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_example_1() {
        assert_eq!(part_1(include_str!("../tests/1_1a.txt")), 1);
        assert_eq!(part_1(include_str!("../tests/1_1b.txt")), 1);
        assert_eq!(part_1(include_str!("../tests/1_1c.txt")), 1);
        assert_eq!(part_1(include_str!("../tests/1_1d.txt")), 1);
    }

    #[test]
    fn part_1_example_2() {
        assert_eq!(part_1(include_str!("../tests/1_2a.txt")), 2);
        assert_eq!(part_1(include_str!("../tests/1_2b.txt")), 2);
        assert_eq!(part_1(include_str!("../tests/1_2c.txt")), 2);
        assert_eq!(part_1(include_str!("../tests/1_2d.txt")), 2);
    }

    #[test]
    fn part_1_example_5() {
        assert_eq!(part_1(include_str!("../tests/1_5.txt")), 5);
    }

    #[test]
    fn part_1_example_30() {
        assert_eq!(part_1(include_str!("../tests/1_30.txt")), 30);
    }

    #[test]
    fn part_1_answer() {
        assert_eq!(part_1(&input()), 402);
    }

    #[test]
    fn part_2_example_1() {
        assert_eq!(part_2(include_str!("../tests/2_1a.txt")), 1);
        assert_eq!(part_2(include_str!("../tests/2_1b.txt")), 1);
        assert_eq!(part_2(include_str!("../tests/2_1c.txt")), 1);
        assert_eq!(part_2(include_str!("../tests/2_1d.txt")), 1);
    }

    #[test]
    fn part_2_example_6() {
        assert_eq!(part_2(include_str!("../tests/2_6a.txt")), 6);
        assert_eq!(part_2(include_str!("../tests/2_6b.txt")), 6);
    }

    #[test]
    fn part_2_example_5() {
        assert_eq!(part_2(include_str!("../tests/2_5.txt")), 5);
    }

    #[test]
    fn part_2_example_196() {
        assert_eq!(part_2(include_str!("../tests/2_196.txt")), 196);
    }

    #[test]
    fn part_2_answer() {
        assert_eq!(part_2(&input()), 1929);
    }
}
