use std::str::FromStr;

#[derive(Debug)]
pub struct Program {
    waypoints: Vec<Waypoint>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Program {
    #[must_use]
    pub fn distance(&self) -> u64 {
        Waypoint::Red.distance_to_next(self.waypoints[0])
            + self
                .waypoints
                .array_windows()
                .map(|&[from, to]| from.distance_to_next(to))
                .sum::<u64>()
    }
}

impl Waypoint {
    const fn index(self) -> u64 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }

    fn distance_to_next(self, next: Self) -> u64 {
        if self == next {
            return 6;
        }
        let a = self.index();
        let b = next.index();
        if a < b { b - a } else { 6 - a + b }
    }
}

impl FromStr for Program {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let waypoints = s.trim_end().chars().map(Waypoint::from).collect();
        Ok(Self { waypoints })
    }
}

impl From<char> for Waypoint {
    fn from(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => unreachable!(),
        }
    }
}
