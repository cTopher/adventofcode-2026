use std::str::FromStr;

pub struct Puzzle;

impl FromStr for Puzzle {
    type Err = !;
    fn from_str(_s: &str) -> Result<Self, !> {
        Ok(Self)
    }
}
