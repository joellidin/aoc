use Direction::*;

type Grid = Vec<Vec<Option<Vec<Direction>>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [Up, Down, Left, Right];

    /// The direction pointing the other way, e.g. `Up` for `Down`
    fn opposite(self) -> Direction {
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}

/// The six traces, in the order the rules are tried
const SHAPES: [[Direction; 2]; 6] = [
    [Down, Right],
    [Down, Left],
    [Up, Right],
    [Up, Left],
    [Left, Right],
    [Up, Down],
];

pub fn generator(input: &str) -> Grid {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => None,
                    '.' => Some(Direction::ALL.to_vec()),
                    '|' => Some(vec![Up, Down]),
                    '-' => Some(vec![Left, Right]),
                    'F' => Some(vec![Down, Right]),
                    '7' => Some(vec![Down, Left]),
                    'L' => Some(vec![Up, Right]),
                    'J' => Some(vec![Up, Left]),
                    c => panic!("unexpected character {c:?} in the grid"),
                })
                .collect()
        })
        .collect()
}

/// The cell one step from (i, j) in direction `d`, or `None` if that's off
/// the board. `checked_sub` gives `None` when going up or left from 0
fn step((i, j): (usize, usize), d: Direction, rows: usize, cols: usize) -> Option<(usize, usize)> {
    match d {
        Up => i.checked_sub(1).map(|i| (i, j)),
        Down => (i + 1 < rows).then_some((i + 1, j)),
        Left => j.checked_sub(1).map(|j| (i, j)),
        Right => (j + 1 < cols).then_some((i, j + 1)),
    }
}

/// More than two directions left, so the trace here isn't known yet
fn is_undecided(cell: &Option<Vec<Direction>>) -> bool {
    cell.as_ref().is_some_and(|dirs| dirs.len() > 2)
}

/// Removes `d` from the cell at (i, j). Returns whether it was there
fn remove_dir(grid: &mut Grid, (i, j): (usize, usize), d: Direction) -> bool {
    let Some(dirs) = &mut grid[i][j] else {
        return false;
    };
    let before = dirs.len();
    dirs.retain(|&x| x != d);
    dirs.len() < before
}

/// Narrows every undecided cell whose shape its neighbours force, until
/// nothing changes
fn fill_forced_cells(grid: &mut Grid) {
    let (rows, cols) = (grid.len(), grid[0].len());
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..rows {
            for j in 0..cols {
                if !is_undecided(&grid[i][j]) {
                    continue;
                }
                let neighbour =
                    |d| step((i, j), d, rows, cols).and_then(|(r, c)| grid[r][c].as_ref());
                let closed =
                    |d: Direction| !neighbour(d).is_some_and(|n| n.contains(&d.opposite()));
                let open = |d: Direction| {
                    neighbour(d).is_some_and(|n| n.len() == 2 && n.contains(&d.opposite()))
                };
                let shape = SHAPES.into_iter().find(|&[a, b]| {
                    let others_closed = Direction::ALL
                        .into_iter()
                        .filter(|&d| d != a && d != b)
                        .all(closed);
                    others_closed || (open(a) && open(b))
                });
                if let (Some([a, b]), Some(dirs)) = (shape, &mut grid[i][j]) {
                    dirs.retain(|&d| d == a || d == b);
                    changed = true;
                }
            }
        }
    }
}

/// The total for a grid: each decided trace's weight times its position
/// factor, with `#` and undecided cells counting 0. Lists are in `ALL` order
fn score(grid: &Grid) -> u64 {
    grid.iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, cell)| {
                    let position_factor = (i + 1 + j * 1000) as u64;
                    position_factor
                        * match cell.as_deref() {
                            Some([Up, Down]) => 2,
                            Some([Left, Right]) => 3,
                            Some([Down, Right]) => 5,
                            Some([Down, Left]) => 7,
                            Some([Up, Right]) => 11,
                            Some([Up, Left]) => 13,
                            _ => 0,
                        }
                })
                .sum::<u64>()
        })
        .sum()
}

/// Follows a chain from the decided cell `start`, leaving in direction `d`.
/// Returns the first undecided cell it reaches and how many decided cells
/// it passed on the way, or `None` if the chain comes back to `start`
fn follow_chain(
    grid: &Grid,
    start: (usize, usize),
    d: Direction,
    seen: &mut [Vec<bool>],
) -> Option<((usize, usize), usize)> {
    let (rows, cols) = (grid.len(), grid[0].len());
    let (mut pos, mut d, mut length) = (start, d, 0);
    loop {
        pos = step(pos, d, rows, cols).expect("a decided trace points off the board");

        if pos == start {
            return None;
        }

        if is_undecided(&grid[pos.0][pos.1]) {
            break;
        }

        seen[pos.0][pos.1] = true;
        length += 1;
        let dirs = grid[pos.0][pos.1]
            .as_ref()
            .expect("a decided cell in a chain should have directions");
        d = *dirs
            .iter()
            .find(|&&next| next != d.opposite())
            .expect("a decided cell should have a way out besides the way in");
    }
    Some((pos, length))
}

/// Removes the connection between the two ends of every chain whose ends
/// are next to each other, since it would close a loop that leaves cells
/// out. Returns whether it removed anything
fn rule_out_small_loops(grid: &mut Grid) -> bool {
    let (rows, cols) = (grid.len(), grid[0].len());
    // Every cell that isn't `#`
    let cell_count = grid.iter().flatten().flatten().count();
    let mut seen = vec![vec![false; cols]; rows];
    let mut changed = false;
    for i in 0..rows {
        for j in 0..cols {
            // Each chain is handled once, from its first decided cell
            let Some(dirs) = &grid[i][j] else { continue };
            if dirs.len() != 2 || seen[i][j] {
                continue;
            }
            seen[i][j] = true;

            // A `None` from either walk means the chain is already a loop
            let (d1, d2) = (dirs[0], dirs[1]);
            let Some((end1, len1)) = follow_chain(grid, (i, j), d1, &mut seen) else {
                continue;
            };
            let Some((end2, len2)) = follow_chain(grid, (i, j), d2, &mut seen) else {
                continue;
            };

            // Joining the ends is fine only if the loop would cover every cell
            if 1 + len1 + len2 + 2 == cell_count {
                continue;
            }
            let between = Direction::ALL
                .into_iter()
                .find(|&d| step(end1, d, rows, cols) == Some(end2));
            let Some(between) = between else { continue };

            changed |= remove_dir(grid, end1, between);
            changed |= remove_dir(grid, end2, between.opposite());
        }
    }
    changed
}

pub fn part_1(input: &Grid) -> u64 {
    let mut grid = input.to_vec();
    fill_forced_cells(&mut grid);
    score(&grid)
}

pub fn part_2(input: &Grid) -> u64 {
    let mut grid = input.to_vec();
    loop {
        fill_forced_cells(&mut grid);
        if !rule_out_small_loops(&mut grid) {
            break;
        }
    }
    score(&grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"...#..
......
F...F.
L..7..
......
...#..
"#;

    const INPUT2: &str = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#;

    const INPUT3: &str = r#"F-7
|#|
L-J
"#;

    #[test]
    fn part_1_test() {
        let generator_output = generator(INPUT);
        let result = part_1(&generator_output);
        assert_eq!(result, 290521);
        let generator_output = generator(INPUT2);
        let result = part_1(&generator_output);
        assert_eq!(result, 1853455);
        let generator_output = generator(INPUT3);
        let result = part_1(&generator_output);
        assert_eq!(result, 50104);
    }

    #[test]
    fn part_2_test() {
        let generator_output = generator(INPUT);
        let result = part_2(&generator_output);
        assert_eq!(result, 662985);
        let generator_output = generator(INPUT2);
        let result = part_2(&generator_output);
        assert_eq!(result, 2663193);
    }
}
