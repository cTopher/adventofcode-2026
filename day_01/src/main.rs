use crate::model::ContainerIds;
use std::fs;
use std::str::FromStr;

mod model;

fn main() {
    let input = fs::read_to_string("day_01/input.txt").unwrap();
    println!("Answer 1: {}", part_1(&input));
    println!("Answer 2: {}", part_2(&input));
}

fn part_1(input: &str) -> u32 {
    let Ok(ids) = ContainerIds::from_str(input);
    ids.solve()
}

const fn part_2(_input: &str) -> u32 {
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
