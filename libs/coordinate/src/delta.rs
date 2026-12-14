use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Delta {
    pub x: i64,
    pub y: i64,
}

impl FromStr for Delta {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let (x, y) = s.split_once(',').unwrap();
        Ok(Self {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        })
    }
}
