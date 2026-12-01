use aoc_utils::prelude::*;

pub fn generator(input: &str) -> Vec<Vec2<i32>> {
    input
        .lines()
        .map(|line| {
            let &[x, y, ..] = extract_integers::<i32>(line).as_slice() else {
                panic!("Could not parse integers")
            };
            (x, y).into()
        })
        .collect()
}

pub fn part_1(input: &[Vec2<i32>]) -> u32 {
    todo!();
}

pub fn part_2(input: &[Vec2<i32>]) -> u32 {
    todo!();
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"
"#;

    #[test]
    fn part_1_test() {
        let generator_output = generator(INPUT);
        let result = part_1(&generator_output);
        assert_eq!(result, 7);
    }

    #[test]
    fn part_2_test() {
        let generator_output = generator(INPUT);
        let result = part_2(&generator_output);
        assert_eq!(result, 5);
    }
}
