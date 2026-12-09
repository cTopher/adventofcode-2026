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
    pub fn distance(&self) -> usize {
        let mut position = Waypoint::Red;
        let mut distance = 0;
        for &waypoint in &self.waypoints {
            distance += position.distance_to_next(waypoint);
            position = waypoint;
        }
        distance
    }

    #[must_use]
    pub fn rearranged_distance(&self) -> usize {
        let mut position = Waypoint::Red;
        let mut distance = 0;
        for waypoint in [
            Waypoint::Red,
            Waypoint::Violet,
            Waypoint::Blue,
            Waypoint::Green,
            Waypoint::Yellow,
            Waypoint::Orange,
        ] {
            let count = self.waypoints.iter().filter(|&&p| p == waypoint).count();
            if count == 0 {
                continue;
            }
            distance += position.distance_to_next(waypoint);
            distance += (count - 1) * 6;
            position = waypoint;
        }
        distance
    }
}

impl Waypoint {
    const fn index(self) -> usize {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }

    fn distance_to_next(self, next: Self) -> usize {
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
        let waypoints = s.trim_end().bytes().map(Waypoint::from).collect();
        Ok(Self { waypoints })
    }
}

impl From<u8> for Waypoint {
    fn from(b: u8) -> Self {
        match b {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => panic!("Invalid waypoint: {}", b.escape_ascii()),
        }
    }
}
