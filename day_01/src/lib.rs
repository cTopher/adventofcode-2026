use crate::model::ContainerIds;
use std::fs;
use std::str::FromStr;

mod model;

#[must_use]
pub fn input() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")).unwrap()
}

#[must_use]
pub fn part_1(input: &str) -> u32 {
    let Ok(ids) = ContainerIds::from_str(input);
    ids.solve()
}

#[must_use]
pub const fn part_2(_input: &str) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example_1() {
        assert_eq!(part_1(EXAMPLE), 186_276);
    }

    #[test]
    fn example_2() {
        assert_eq!(part_2(EXAMPLE), 0);
    }
}
