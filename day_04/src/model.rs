use std::str::FromStr;

pub struct ShippingContainer {
    barcodes: Vec<Barcode>,
}

pub struct Barcode {
    colors: Vec<Option<Color>>,
}

impl ShippingContainer {
    pub fn instructions(&self) -> usize {
        self.barcodes.iter().map(Barcode::instructions).sum()
    }
}

impl Barcode {
    #[must_use]
    pub fn instructions(&self) -> usize {
        let max = self.colors.len();
        (1..max)
            .find(|&size| self.has_instructions_size(size))
            .unwrap_or(max)
    }

    fn has_instructions_size(&self, size: usize) -> bool {
        (0..size).all(|i| all_equal(self.colors.iter().skip(i).step_by(size).flatten()))
    }
}

fn all_equal(mut iter: impl Iterator<Item = impl PartialEq>) -> bool {
    iter.next().is_none_or(|a| iter.all(|x| a == x))
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl FromStr for ShippingContainer {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let barcodes = s
            .lines()
            .map(|line| {
                let Ok(barcode) = line.parse();
                barcode
            })
            .collect();
        Ok(Self { barcodes })
    }
}

impl FromStr for Barcode {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let colors = s
            .bytes()
            .filter(|b| !b.is_ascii_whitespace())
            .map(|b| if b == b'?' { None } else { Some(b.into()) })
            .collect();
        Ok(Self { colors })
    }
}

impl From<u8> for Color {
    fn from(b: u8) -> Self {
        match b {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => panic!("Invalid color: {}", b.escape_ascii()),
        }
    }
}
