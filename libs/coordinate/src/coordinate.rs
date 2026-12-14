use crate::Delta;
use std::fmt;
use std::fmt::Formatter;
use std::ops::Add;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Coordinates {
    pub x: i64,
    pub y: i64,
}

impl Coordinates {
    #[must_use]
    pub const fn midpoint(a: Self, b: Self) -> Self {
        Self {
            x: i64::midpoint(a.x, b.x),
            y: i64::midpoint(a.y, b.y),
        }
    }
}

impl Add<Delta> for Coordinates {
    type Output = Self;
    fn add(self, d: Delta) -> Self {
        Self {
            x: self.x + d.x,
            y: self.y + d.y,
        }
    }
}

impl FromStr for Coordinates {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let (x, y) = s.split_once(',').unwrap();
        Ok(Self {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        })
    }
}

impl fmt::Display for Coordinates {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}
