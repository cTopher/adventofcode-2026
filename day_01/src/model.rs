use std::cmp::Reverse;
use std::str::FromStr;

pub struct ContainerIds {
    ids: Vec<u16>,
}

impl ContainerIds {
    pub fn most_common_ids(&mut self) -> u64 {
        let mut counts = self.counts();
        counts.select_nth_unstable_by_key(2, |&(_, count)| Reverse(count));
        counts[..3].iter().map(|&(id, _)| u64::from(id)).product()
    }

    pub fn least_common_id(&mut self) -> u64 {
        self.ids.sort_unstable();
        let mut counts = self.counts();
        counts.select_nth_unstable_by_key(2, |&(_, count)| count);
        counts[..3].iter().map(|&(id, _)| u64::from(id)).product()
    }

    fn counts(&mut self) -> Vec<(u16, usize)> {
        self.ids.sort_unstable();
        self.ids
            .chunk_by(|a, b| a == b)
            .map(|ids| (ids[0], ids.len()))
            .collect()
    }
}

impl FromStr for ContainerIds {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let ids = s.lines().map(|line| line.parse().unwrap()).collect();
        Ok(Self { ids })
    }
}
