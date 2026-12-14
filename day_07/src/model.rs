use coordinate::{Coordinates, Delta};
use std::collections::HashMap;
use std::str::FromStr;

pub struct LocationInstructions {
    instructions: HashMap<String, Instruction>,
}

enum Instruction {
    At(Coordinates),
    From(String, Delta),
    Between(String, String),
}

impl LocationInstructions {
    #[must_use]
    pub fn find_shovel(&self) -> Coordinates {
        self.find("SHOVEL", &mut HashMap::new())
    }

    fn find<'a>(&'a self, name: &'a str, known: &mut HashMap<&'a str, Coordinates>) -> Coordinates {
        if let Some(&coords) = known.get(name) {
            coords
        } else {
            let coords = match &self.instructions[name] {
                &Instruction::At(coords) => coords,
                Instruction::From(x, delta) => self.find(x, known) + *delta,
                Instruction::Between(x, y) => {
                    let x = self.find(x, known);
                    let y = self.find(y, known);
                    Coordinates::midpoint(x, y)
                }
            };
            known.insert(name, coords);
            coords
        }
    }
}

impl FromStr for LocationInstructions {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let instructions = s
            .lines()
            .map(|line| {
                let (location, instruction) = line.split_once(" is ").unwrap();
                let location = location.to_owned();
                let Ok(instruction) = instruction.parse();
                (location, instruction)
            })
            .collect();
        Ok(Self { instructions })
    }
}

impl FromStr for Instruction {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        Ok(if let Some(coordinate) = s.strip_prefix("at ") {
            Self::At(coordinate.parse()?)
        } else if let Some((delta, location)) = s.split_once(" from ") {
            Self::From(location.to_owned(), delta.parse().unwrap())
        } else {
            let (x, y) = s
                .strip_prefix("between ")
                .unwrap()
                .split_once(" and ")
                .unwrap();
            Self::Between(x.to_owned(), y.to_owned())
        })
    }
}
