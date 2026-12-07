use crate::Position;
use std::ops::Index;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
}

impl<T> Grid<T> {
    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> usize {
        self.cells.len() / self.width
    }

    const fn index(&self, pos: Position) -> usize {
        pos.y * self.width + pos.x
    }

    pub fn positions(&self) -> impl Iterator<Item = Position> {
        (0..self.height()).flat_map(move |y| (0..self.width).map(move |x| Position { x, y }))
    }
}

impl<T> Index<Position> for Grid<T> {
    type Output = T;

    fn index(&self, pos: Position) -> &T {
        &self.cells[self.index(pos)]
    }
}

impl<T: From<char>> FromStr for Grid<T> {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, !> {
        let mut lines = s.lines();
        let mut cells = Vec::with_capacity(s.len());
        cells.extend(lines.next().unwrap_or_default().chars().map(T::from));
        let width = cells.len();
        cells.extend(lines.flat_map(str::chars).map(T::from));
        Ok(Self { cells, width })
    }
}
