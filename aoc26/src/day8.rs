use aoc_utils::prelude::*;

#[derive(Debug)]
pub struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

pub fn generator(input: &str) -> Parameters {
    let (seed_line, rest) = input
        .split_once("\n")
        .expect("the input should have more than one line");
    let seed = seed_line
        .strip_prefix("Seed: ")
        .expect("the first line should start with `Seed: `")
        .to_string();

    let &[start, length] = extract_integers::<usize>(rest).as_slice() else {
        panic!("the input should have a start and a length after the seed")
    };
    Parameters {
        seed,
        start,
        length,
    }
}

fn find_initial_index(index: usize, seed_len: usize) -> usize {
    if index < seed_len {
        return index;
    }
    let offset = index - seed_len;
    let step = ((8 * offset + 1).isqrt() - 1) / 2;
    let pos = offset - step * (step + 1) / 2;
    let copied = 2 * step - pos;
    find_initial_index(copied, seed_len)
}

fn find_password(parameters: &Parameters, index_offset: usize) -> String {
    let start_index = parameters.start + index_offset - 1;
    let length = parameters.length;
    let seed = parameters.seed.as_bytes();
    (start_index..start_index + length)
        .map(|i| seed[find_initial_index(i, seed.len())] as char)
        .collect()
}

pub fn part_1(input: &Parameters) -> String {
    find_password(input, 0)
}

pub fn part_2(input: &Parameters) -> String {
    find_password(input, 100_000_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"Seed: abcde
Password start: 60
Password length: 8
"#;

    #[test]
    fn part_1_test() {
        let generator_output = generator(INPUT);
        let result = part_1(&generator_output);
        assert_eq!(result, "dceacbed");
    }

    #[test]
    fn part_2_test() {
        let generator_output = generator(INPUT);
        let result = part_2(&generator_output);
        assert_eq!(result, "edebcaac");
    }

    #[test]
    fn find_initial_index_test() {
        // abcde grows by "a", "cb" and "edc": each block copies an earlier slice backwards
        let copied = (5..=10)
            .map(|i| find_initial_index(i, 5))
            .collect::<Vec<usize>>();
        assert_eq!(copied, [0, 2, 1, 4, 3, 2]);
    }
}
