use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

#[derive(Debug, Clone, Copy)]
pub enum Operator {
    Bksp,
    Oct,
    Repl(u32, u32),
    Div(u32),
    Mult(u32),
    App(u32),
}

impl Operator {
    /// The number shown after pressing this button with `n` on the display.
    fn press(self, n: u32) -> u32 {
        match self {
            Operator::Bksp => n / 10,
            Operator::Oct => octal(n),
            Operator::Repl(x, y) => replace_digit(n, x, y),
            Operator::Div(x) => n / x,
            Operator::Mult(x) => n * x,
            Operator::App(x) => n * 10 + x,
        }
    }
}

impl FromStr for Operator {
    type Err = String;

    fn from_str(token: &str) -> Result<Self, Self::Err> {
        let digit = |b: u8| u32::from(b - b'0');
        let inner = token
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .ok_or_else(|| format!("Button not in brackets: {token}"))?;
        Ok(match *inner.as_bytes() {
            [b'o', b'c', b't'] => Operator::Oct,
            [b'b', b'k', b's', b'p'] => Operator::Bksp,
            [x @ b'0'..=b'9'] => Operator::App(digit(x)),
            [x @ b'0'..=b'9', b'-', b'>', y @ b'0'..=b'9'] => Operator::Repl(digit(x), digit(y)),
            [b'/', x @ b'0'..=b'9'] => Operator::Div(digit(x)),
            [b'*', x @ b'0'..=b'9'] => Operator::Mult(digit(x)),
            _ => return Err(format!("unknown button: {token}")),
        })
    }
}

fn octal(n: u32) -> u32 {
    format!("{n:o}")
        .parse()
        .expect("Must be parsable to a number.")
}

fn replace_digit(n: u32, x: u32, y: u32) -> u32 {
    n.to_string()
        .replace(&x.to_string(), &y.to_string())
        .parse()
        .expect("Must be parsable to a number.")
}

pub fn generator(input: &str) -> Vec<Operator> {
    input
        .split_whitespace()
        .map(|token| token.parse().expect("Every token should be a button"))
        .collect()
}

fn find_numbers(
    operations: &[Operator],
    start_number: u32,
    max_presses: Option<u32>,
    max_value: Option<u32>,
) -> HashSet<u32> {
    let mut seen = HashSet::new();
    seen.insert(start_number);
    let mut queue = VecDeque::new();
    queue.push_back((start_number, 0));
    while let Some((curr, presses)) = queue.pop_front() {
        if max_presses.is_some_and(|max_presses| presses == max_presses) {
            continue;
        }
        for op in operations {
            let new = op.press(curr);

            if let Some(max_value) = max_value
                && new > max_value
            {
                continue;
            }

            if seen.insert(new) {
                queue.push_back((new, presses + 1));
            }
        }
    }
    seen
}

pub fn part_1(input: &[Operator]) -> u32 {
    find_numbers(input, 0, Some(3), None).iter().sum()
}

pub fn part_2(input: &[Operator]) -> u32 {
    find_numbers(input, 0, None, Some(9999)).iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn part_1_test() {
        let generator_output = generator(INPUT);
        let result = part_1(&generator_output);
        assert_eq!(result, 4268);
    }

    #[test]
    fn part_2_test() {
        let generator_output = generator(INPUT);
        let result = part_2(&generator_output);
        assert_eq!(result, 35332647);
    }
}
