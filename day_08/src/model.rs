use std::str::FromStr;

pub struct Pass {
    seed: String,
    password_start: usize,
    password_length: usize,
}

impl Pass {
    pub const fn use_strict_protocol(&mut self) {
        self.password_start += 100_000_000_000_000;
    }

    #[must_use]
    pub fn password(&self) -> String {
        (self.password_start..self.password_start + self.password_length)
            .map(|pos| self.char(pos))
            .collect()
    }

    fn char(&self, mut pos: usize) -> char {
        while pos > self.seed.len() {
            let step = usize::isqrt(8 * (pos - self.seed.len()) - 7).div_ceil(2);
            let len_at_step = (step * (step + 1)) / 2 + self.seed.len();
            pos = step + len_at_step - pos;
        }
        self.seed.as_bytes()[pos - 1].into()
    }
}

impl FromStr for Pass {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let mut lines = s.lines();
        let seed = lines
            .next()
            .unwrap()
            .strip_prefix("Seed: ")
            .unwrap()
            .to_owned();
        let password_start = lines
            .next()
            .unwrap()
            .trim_prefix("Password start: ")
            .parse()
            .unwrap();
        let password_length = lines
            .next()
            .unwrap()
            .trim_prefix("Password length: ")
            .parse()
            .unwrap();
        Ok(Self {
            seed,
            password_start,
            password_length,
        })
    }
}
