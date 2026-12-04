pub fn generator(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

fn is_tree(grid: &[Vec<bool>], r: i32, c: i32) -> bool {
    r >= 0 && c >= 0 && grid.get(r as usize).and_then(|row| row.get(c as usize)) == Some(&true)
}

fn square_edges(grid: &[Vec<bool>]) -> Vec<(i32, i32)> {
    let trees = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &tree)| tree)
                .map(move |(c, _)| (r as i32, c as i32))
        })
        .collect::<Vec<(i32, i32)>>();

    let mut edges = Vec::new();
    for (a, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[a + 1..] {
            let (dr, dc) = (r2 - r1, c2 - c1);
            if dr > 0
                && dc >= 0
                && is_tree(grid, r1 + dc, c1 - dr)
                && is_tree(grid, r2 + dc, c2 - dr)
            {
                edges.push((dr, dc));
            }
        }
    }
    edges
}

pub fn part_1(input: &[Vec<bool>]) -> u32 {
    square_edges(input)
        .iter()
        .filter(|&(_, dc)| *dc == 0)
        .count() as u32
}

pub fn part_2(input: &[Vec<bool>]) -> u32 {
    square_edges(input).len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    // Examples from the puzzle text: (map, number of squares)
    const PART_1_EXAMPLES: [(&str, u32); 10] = [
        (
            r#"#...#
.....
.....
.....
#...#"#,
            1,
        ),
        (
            r#".#..#
.....
.....
.#..#
....."#,
            1,
        ),
        (
            r#".....
.....
.##..
.##..
....."#,
            1,
        ),
        (
            r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
            1,
        ),
        (
            r#"#..#
.##.
.##.
#..#"#,
            2,
        ),
        (
            r#"#...#
.....
..#.#
.....
#.#.#"#,
            2,
        ),
        (
            r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#,
            2,
        ),
        (
            r#".##..
.##.#
.....
#.##.
..##."#,
            2,
        ),
        (
            r#"#.#.#
.....
#.#.#
.....
#.#.#"#,
            5,
        ),
        (
            r#"#####
#####
#####
#####
#####"#,
            30,
        ),
    ];

    const PART_2_EXAMPLES: [(&str, u32); 8] = [
        (
            r#"#...#
.....
.....
.....
#...#"#,
            1,
        ),
        (
            r#".#...
....#
.....
#....
...#."#,
            1,
        ),
        (
            r#"..#..
.....
#...#
.....
..#.."#,
            1,
        ),
        (
            r#"....#..
.......
#......
.......
......#
.......
..#...."#,
            1,
        ),
        (
            r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#,
            6,
        ),
        (
            r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#,
            6,
        ),
        (
            r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
            5,
        ),
        (
            r#"#######
#######
#######
#######
#######
#######
#######"#,
            196,
        ),
    ];

    #[test]
    fn part_1_test() {
        for (map, expected) in PART_1_EXAMPLES {
            let generator_output = generator(map);
            let result = part_1(&generator_output);
            assert_eq!(result, expected, "map:\n{map}");
        }
    }

    #[test]
    fn part_2_test() {
        for (map, expected) in PART_2_EXAMPLES {
            let generator_output = generator(map);
            let result = part_2(&generator_output);
            assert_eq!(result, expected, "map:\n{map}");
        }
    }
}
