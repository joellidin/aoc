use std::{cmp::Reverse, collections::HashMap, hash::Hash};

use aoc_utils::prelude::*;

pub fn generator(input: &str) -> Vec<(u32, usize)> {
    sorted_count(input.lines().map(|line| {
        let &[x, ..] = extract_integers::<u32>(line).as_slice() else {
            panic!("Could not parse integers")
        };
        x
    }))
}

fn sorted_count<T: Hash + Eq>(input: impl IntoIterator<Item = T>) -> Vec<(T, usize)> {
    let mut counter: HashMap<T, usize> = HashMap::new();
    for x in input {
        *counter.entry(x).or_default() += 1;
    }
    let mut sorted = counter.into_iter().collect::<Vec<_>>();
    sorted.sort_unstable_by_key(|&(_, v)| Reverse(v));
    sorted
}

pub fn part_1(input: &[(u32, usize)]) -> u32 {
    input.iter().take(3).map(|(x, _)| x).product()
}

pub fn part_2(input: &[(u32, usize)]) -> u32 {
    input.iter().rev().take(3).map(|(x, _)| x).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn part_1_test() {
        let generator_output = generator(INPUT);
        let result = part_1(&generator_output);
        assert_eq!(result, 186276);
    }

    #[test]
    fn part_2_test() {
        let generator_output = generator(INPUT);
        let result = part_2(&generator_output);
        assert_eq!(result, 193050);
    }
}
