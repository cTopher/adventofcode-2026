use grid::{Grid, Position};
use std::cmp;
use std::str::FromStr;

pub struct Map {
    grid: Grid<Tile>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Tile {
    Tree,
    Ground,
}

impl Map {
    #[must_use]
    pub fn squares(&self) -> usize {
        self.grid
            .positions()
            .map(|pos| self.count_squares(pos))
            .sum()
    }

    fn count_squares(&self, pos: Position) -> usize {
        if !self.is_tree(pos) {
            return 0;
        }
        let Position { x, y } = pos;
        let size_limit = self.grid.width() - cmp::max(x, y);
        (1..size_limit)
            .filter(|size| {
                self.is_tree(Position { x: x + size, y })
                    && self.is_tree(Position { x, y: y + size })
                    && self.is_tree(Position {
                        x: x + size,
                        y: y + size,
                    })
            })
            .count()
    }

    #[must_use]
    pub fn rotated_squares(&self) -> usize {
        self.grid
            .positions()
            .map(|pos| self.count_rotated_squares(pos))
            .sum()
    }

    fn count_rotated_squares(&self, pos: Position) -> usize {
        if !self.is_tree(pos) {
            return 0;
        }
        let Position { x, y } = pos;
        let width = self.grid.width();
        let size_limit = width - y;
        (1..size_limit)
            .map(|size| {
                let rot_min = (x + size + 1).saturating_sub(width);
                let rot_max = cmp::min(x, size - 1);
                (rot_min..=rot_max)
                    .filter(|rot| {
                        self.is_tree(Position {
                            x: x + size - rot,
                            y: y + rot,
                        }) && self.is_tree(Position {
                            x: x + size - rot - rot,
                            y: y + size,
                        }) && self.is_tree(Position {
                            x: x - rot,
                            y: y + size - rot,
                        })
                    })
                    .count()
            })
            .sum()
    }

    fn is_tree(&self, pos: Position) -> bool {
        self.grid[pos] == Tile::Tree
    }
}

impl FromStr for Map {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let Ok(grid) = s.parse();
        Ok(Self { grid })
    }
}

impl From<u8> for Tile {
    fn from(b: u8) -> Self {
        match b {
            b'#' => Self::Tree,
            b'.' => Self::Ground,
            _ => panic!("Invalid tile: {}", b.escape_ascii()),
        }
    }
}
