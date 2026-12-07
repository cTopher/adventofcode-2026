pub use crate::model::*;
use std::fs;

mod model;

#[must_use]
pub fn input() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap()
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    let Ok(program) = input.parse::<Program>();
    program.distance()
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    let Ok(program) = input.parse::<Program>();
    program.rearranged_distance()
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
        assert_eq!(part_2("rybryb"), 32);
        assert_eq!(part_2("vrvbvg"), 33);
        assert_eq!(part_2("groovyyoyo"), 55);
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn part_1_answer() {
        assert_eq!(part_1(&input()), 3415);
    }

    #[test]
    fn part_2_answer() {
        assert_eq!(part_2(&input()), 5467);
    }
}
