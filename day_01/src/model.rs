use std::cmp::Reverse;
use std::str::FromStr;

pub struct ContainerIds {
    ids: Vec<u32>,
}

impl ContainerIds {
    pub fn most_common_ids(&self) -> u32 {
        let mut counts = [0u32; 1000];
        for &id in &self.ids {
            counts[id as usize] += 1;
        }
        let mut ids: Vec<u32> = (0..1000).collect();
        ids.select_nth_unstable_by_key(2, |&id| Reverse(counts[id as usize]));
        ids[..3].iter().product()
    }

    pub fn least_common_id(&self) -> u32 {
        let mut counts = [0u32; 1000];
        for &id in &self.ids {
            counts[id as usize] += 1;
        }
        let mut ids: Vec<u32> = (0..1000).collect();
        ids.select_nth_unstable_by_key(2, |&id| {
            let count = counts[id as usize];
            if count > 0 { count } else { u32::MAX }
        });
        ids[..3].iter().product()
    }
}

impl FromStr for ContainerIds {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let ids = s.lines().map(|line| line.parse().unwrap()).collect();
        Ok(Self { ids })
    }
}
