pub use crate::model::*;
use std::fs;

mod model;

#[must_use]
pub fn input() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap()
}

#[must_use]
pub fn part_1(input: &str) -> String {
    let Ok(pass) = input.parse::<Pass>();
    pass.password()
}

#[must_use]
pub fn part_2(input: &str) -> String {
    let Ok(mut pass) = input.parse::<Pass>();
    pass.use_strict_protocol();
    pass.password()
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example_1() {
        assert_eq!(part_1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn example_2() {
        assert_eq!(part_2(EXAMPLE), "edebcaac");
    }

    #[test]
    fn part_1_answer() {
        assert_eq!(part_1(&input()), "pqrpnrkjpnhgkjpq");
    }

    #[test]
    fn part_2_answer() {
        assert_eq!(part_2(&input()), "rhgkkrnhgkjpqrhg");
    }
}
