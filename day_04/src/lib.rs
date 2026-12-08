pub use crate::model::*;
use std::fs;

mod model;

#[must_use]
pub fn input() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap()
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    let Ok(container) = input.parse::<ShippingContainer>();
    container.instructions()
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    let Ok(barcode) = input.parse::<Barcode>();
    barcode.instructions()
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE_1: &str = include_str!("../example1.txt");
    const EXAMPLE_2: &str = include_str!("../example2.txt");

    #[test]
    fn example_1() {
        assert_eq!(part_1(EXAMPLE_1), 16);
    }

    #[test]
    fn example_2() {
        assert_eq!(part_2(EXAMPLE_2), 16);
    }

    #[test]
    fn part_1_answer() {
        assert_eq!(part_1(&input()), 7990);
    }

    #[test]
    fn part_2_answer() {
        assert_eq!(part_2(&input()), 1729);
    }
}
