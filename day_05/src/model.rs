use std::str::FromStr;

pub struct Microwave {
    buttons: Vec<Button>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Microwave {
    #[must_use]
    pub fn reachable_numbers_in_3_presses(&self) -> usize {
        const UNREACHABLE: u8 = u8::MAX;
        let mut depth = vec![UNREACHABLE; 1000];
        depth[0] = 0;
        for button in &self.buttons {
            let number = button.apply(0);
            if depth[number] <= 1 {
                continue;
            }
            depth[number] = 1;
            for button in &self.buttons {
                let number = button.apply(number);
                if depth[number] <= 2 {
                    continue;
                }
                depth[number] = 2;
                for button in &self.buttons {
                    let number = button.apply(number);
                    depth[number] = depth[number].min(3);
                }
            }
        }
        depth
            .iter()
            .enumerate()
            .filter(|&(_, &d)| d != UNREACHABLE)
            .map(|(n, _)| n)
            .sum()
    }

    #[must_use]
    pub fn all_reachable_numbers(&self) -> usize {
        let mut reachable = vec![false; 10000];
        reachable[0] = true;
        let mut numbers = vec![0];
        while let Some(number) = numbers.pop() {
            for button in &self.buttons {
                let number = button.apply(number);
                if !reachable[number] {
                    reachable[number] = true;
                    numbers.push(number);
                }
            }
        }
        reachable
            .iter()
            .enumerate()
            .filter(|&(_, &b)| b)
            .map(|(n, _)| n)
            .sum()
    }
}

impl Button {
    pub const fn apply(self, number: usize) -> usize {
        match self {
            Self::Append(a) => Self::append(number, a),
            Self::Multiply(a) => Self::multiply(number, a),
            Self::Divide(a) => Self::divide(number, a),
            Self::Replace(a, b) => Self::replace(number, a, b),
            Self::Octal => Self::octal(number),
            Self::Backspace => Self::backspace(number),
        }
    }

    const fn append(number: usize, a: u8) -> usize {
        if number < 1000 {
            number * 10 + a as usize
        } else {
            number
        }
    }

    const fn multiply(number: usize, a: u8) -> usize {
        let result = number * a as usize;
        if result > 9999 { number } else { result }
    }

    const fn divide(number: usize, a: u8) -> usize {
        number / a as usize
    }

    const fn replace(mut number: usize, a: u8, b: u8) -> usize {
        let a = a as usize;
        let b = b as usize;
        let mut result = 0;
        let mut place = 1;
        loop {
            let digit = number % 10;
            result += place * if digit == a { b } else { digit };
            number /= 10;
            if number == 0 {
                return result;
            }
            place *= 10;
        }
    }

    const fn octal(mut number: usize) -> usize {
        if number >= 4096 {
            return number;
        }
        let mut result = 0;
        let mut place = 1;
        loop {
            result += (number % 8) * place;
            number /= 8;
            if number == 0 {
                return result;
            }
            place *= 10;
        }
    }

    const fn backspace(number: usize) -> usize {
        number / 10
    }
}

impl FromStr for Microwave {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        let buttons = s
            .split_whitespace()
            .map(|s| {
                let Ok(button) = s.parse();
                button
            })
            .collect();
        Ok(Self { buttons })
    }
}

impl FromStr for Button {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, !> {
        const fn digit(byte: u8) -> u8 {
            byte - b'0'
        }
        Ok(match s.as_bytes() {
            &[b'[', d, b']'] => Self::Append(digit(d)),
            &[b'[', b'*', d, b']'] => Self::Multiply(digit(d)),
            &[b'[', b'/', d, b']'] => Self::Divide(digit(d)),
            &[b'[', a, b'-', b'>', b, b']'] => Self::Replace(digit(a), digit(b)),
            b"[oct]" => Self::Octal,
            b"[bksp]" => Self::Backspace,
            _ => panic!("Invalid microwave button: {s}"),
        })
    }
}
