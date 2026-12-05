use std::cmp::Reverse;
use std::str::FromStr;

pub struct ContainerIds {
    ids: Vec<u32>,
}

impl ContainerIds {
    pub fn solve(&self) -> u32 {
        let mut counts: [(u32, u32); 1000] =
            std::array::from_fn(|i| (u32::try_from(i).unwrap(), 0));
        for id in &self.ids {
            counts[*id as usize].1 += 1;
        }
        let (top, _, _) = counts.select_nth_unstable_by_key(3, |&(_, count)| Reverse(count));
        top.iter().map(|&(id, _)| id).product()
    }
}

impl FromStr for ContainerIds {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let ids = s.lines().map(|line| line.parse().unwrap()).collect();
        Ok(Self { ids })
    }
}
