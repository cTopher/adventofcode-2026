pub use crate::model::*;
use std::fs;

mod model;

#[must_use]
pub fn input() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap()
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    let Ok(microwave) = input.parse::<Microwave>();
    microwave.reachable_numbers_in_3_presses()
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    let Ok(microwave) = input.parse::<Microwave>();
    microwave.all_reachable_numbers()
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example_1() {
        assert_eq!(part_1(EXAMPLE), 4268);
    }

    #[test]
    fn example_2() {
        assert_eq!(part_2(EXAMPLE), 35_332_647);
    }

    #[test]
    fn part_1_answer() {
        assert_eq!(part_1(&input()), 17952);
    }

    #[test]
    fn part_2_answer() {
        assert_eq!(part_2(&input()), 41_269_647);
    }
}
