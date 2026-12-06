use std::collections::{HashMap, HashSet};

use aoc_utils::prelude::*;

pub fn generator(input: &str) -> Vec<Vec<u32>> {
    let mut neighbours = HashMap::<_, Vec<_>>::new();
    for line in input.lines() {
        let nums = extract_integers::<u32>(line);
        neighbours
            .entry(nums[0])
            .or_default()
            .extend_from_slice(&nums[1..]);
        for &n in &nums[1..] {
            neighbours.entry(n).or_default().push(nums[0]);
        }
    }
    build_grid(&neighbours)
}

fn build_grid(neighbours: &HashMap<u32, Vec<u32>>) -> Vec<Vec<u32>> {
    let grid_size = neighbours.len().isqrt();
    let mut grid = vec![vec![0; grid_size]; grid_size];
    let (&corner, corner_neighbours) = neighbours
        .iter()
        .find(|(_, v)| v.len() == 2)
        .expect("the grid has a corner");
    grid[0][0] = corner;
    grid[0][1] = corner_neighbours[0];
    for x in 2..grid_size {
        let prev = grid[0][x - 2];
        let curr = grid[0][x - 1];
        grid[0][x] = *neighbours[&curr]
            .iter()
            .find(|&&n| n != prev && neighbours[&n].len() < 4)
            .expect("the edge continues")
    }
    let mut placed = grid[0].iter().copied().collect::<HashSet<_>>();
    for y in 1..grid_size {
        for x in 0..grid_size {
            let above = grid[y - 1][x];
            let below = *neighbours[&above]
                .iter()
                .find(|n| !placed.contains(n))
                .expect("one neighbour left below");
            grid[y][x] = below;
            placed.insert(below);
        }
    }
    grid
}

fn position_of(light: u32, grid: &[Vec<u32>]) -> Vec2<i32> {
    for (y, row) in grid.iter().enumerate() {
        if let Some(x) = row.iter().position(|&v| v == light) {
            return (x, y).into();
        }
    }
    panic!("light {light} isn't in the grid")
}

fn real_position(grid: &[Vec<u32>], anchors: &[Vec2<i32>; 3], light: u32) -> Vec2<i32> {
    let [p1, p2, p3, goal] = [1, 2, 3, light].map(|id| position_of(id, grid));
    for transpose in [false, true] {
        for (sx, sy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
            let orient = |p: Vec2<i32>| {
                let (x, y) = if transpose { (p.y, p.x) } else { (p.x, p.y) };
                Vec2 {
                    x: sx * x,
                    y: sy * y,
                }
            };
            let shift = anchors[0] - orient(p1);
            if orient(p2) + shift == anchors[1] && orient(p3) + shift == anchors[2] {
                return orient(goal) + shift;
            }
        }
    }
    panic!("no rotation or mirror fits the anchors")
}

pub fn part_1(input: &[Vec<u32>]) -> u32 {
    let mid = input.len() / 2;
    input[mid][mid]
}

pub fn part_2(input: &[Vec<u32>]) -> String {
    let p = real_position(
        input,
        &[(47, 30).into(), (29, 59).into(), (56, 35).into()],
        2026,
    );
    format!("{},{}", p.x, p.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;

    #[test]
    fn part_1_test() {
        let generator_output = generator(INPUT);
        let result = part_1(&generator_output);
        assert_eq!(result, 6);
    }

    #[test]
    fn part_2_test() {
        let generator_output = generator(INPUT);
        let anchors = [(11, 20).into(), (10, 22).into(), (12, 20).into()];
        for (light, expected) in [
            (1, (11, 20).into()),
            (2, (10, 22).into()),
            (3, (12, 20).into()),
            (7, (12, 22).into()),
        ] {
            assert_eq!(real_position(&generator_output, &anchors, light), expected);
        }
    }
}
