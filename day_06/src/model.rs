use std::collections::VecDeque;
use std::fmt;
use std::str::FromStr;

pub struct InstructionManual {
    connections: Vec<Vec<Light>>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Light {
    pub id: u16,
}

impl InstructionManual {
    fn new(input: Vec<(Light, Vec<Light>)>) -> Self {
        let connections = Self::init_connections(input);
        Self { connections }
    }

    fn init_connections(input: Vec<(Light, Vec<Light>)>) -> Vec<Vec<Light>> {
        let len = input
            .iter()
            .flat_map(|(left, right)| std::iter::once(left).chain(right))
            .map(|light| light.index())
            .max()
            .unwrap()
            + 1;
        let mut connections = vec![Vec::new(); len];
        for (id1, ids) in input {
            for &id2 in &ids {
                connections[id2.index()].push(id1);
            }
            connections[id1.index()].extend(ids);
        }
        connections
    }

    fn connections(&self, light: Light) -> &[Light] {
        &self.connections[light.index()]
    }

    fn corners(&self) -> impl Iterator<Item = Light> {
        self.connections
            .iter()
            .enumerate()
            .filter(|(_, connections)| connections.len() == 2)
            .map(|(index, _)| Light::from_index(index))
    }

    #[must_use]
    pub fn middle(&self) -> Light {
        let mut visited = vec![false; self.connections.len()];
        let mut todo: VecDeque<_> = self.corners().collect();
        for light in &todo {
            visited[light.index()] = true;
        }
        let mut last = None;
        while let Some(light) = todo.pop_front() {
            last = Some(light);
            for &light in self.connections(light) {
                if !visited[light.index()] {
                    visited[light.index()] = true;
                    todo.push_back(light);
                }
            }
        }
        last.unwrap()
    }
}

impl From<u16> for Light {
    fn from(id: u16) -> Self {
        Self { id }
    }
}

impl Light {
    const fn index(self) -> usize {
        if self.id == 2026 { 0 } else { self.id as usize }
    }

    fn from_index(index: usize) -> Self {
        let id = if index == 0 {
            2026
        } else {
            index.try_into().unwrap()
        };
        Self { id }
    }
}

impl FromStr for InstructionManual {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let connections = s
            .lines()
            .map(|line| {
                let (left, right) = line.split_once('-').unwrap();
                let Ok(left) = left.parse();
                let Ok(right) = right.split(',').map(str::parse).collect();
                (left, right)
            })
            .collect();
        Ok(Self::new(connections))
    }
}

impl FromStr for Light {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let id = s.parse().unwrap();
        Ok(Self { id })
    }
}

impl fmt::Display for Light {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.id.fmt(f)
    }
}
