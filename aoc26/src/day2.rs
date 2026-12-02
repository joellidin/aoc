use std::{collections::HashMap, iter};

const PATTERN: &str = "roygbv";
const N: u32 = PATTERN.len() as u32;

pub fn generator(input: &str) -> Vec<char> {
    input.trim().chars().collect()
}

fn best(current: char, remaining: &[char]) -> u32 {
    remaining
        .iter()
        .map(|&next| {
            let rest: Vec<char> = remaining.iter().copied().filter(|&c| c != next).collect();
            entry_cost(current, next) + best(next, &rest)
        })
        .max()
        .unwrap_or(0)
}

fn colour_index(c: char) -> u32 {
    PATTERN.find(c).expect("char must be in the pattern") as u32
}

fn entry_cost(current: char, next: char) -> u32 {
    let from = colour_index(current);
    let to = colour_index(next);
    let steps = (to + N - from) % N;
    if steps == 0 { N } else { steps }
}

pub fn part_1(input: &[char]) -> u32 {
    iter::once(&'r')
        .chain(input)
        .zip(input)
        .map(|(&current, &next)| entry_cost(current, next))
        .sum()
}

pub fn part_2(input: &[char]) -> u32 {
    let mut counts: HashMap<char, u32> = HashMap::new();
    for &c in input {
        *counts.entry(c).or_default() += 1;
    }
    let colours: Vec<char> = counts.keys().copied().collect();
    counts.values().fold(0, |acc, v| acc + (v - 1) * N) + best('r', &colours)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"obbvb"#;
    const INPUT2: &str = r#"rybryb"#;

    #[test]
    fn part_1_test() {
        let generator_output = generator(INPUT1);
        let result = part_1(&generator_output);
        assert_eq!(result, 16);
    }

    #[test]
    fn part_2_test() {
        let generator_output = generator(INPUT2);
        let result = part_2(&generator_output);
        assert_eq!(result, 32);
    }
}
