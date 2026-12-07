//! Solving systems of linear equations.

use std::fmt;

/// Values closer to 0 than this count as 0, to absorb `f64` rounding errors.
const EPS: f64 = 1e-9;

/// One linear equation: the sum of `coefficient * x[unknown]` over `terms` equals `rhs`.
///
/// For example, `2 * x0 - x3 = 7` is `Equation { terms: vec![(0, 2.0), (3, -1.0)], rhs: 7.0 }`.
#[derive(Debug, Clone, PartialEq)]
pub struct Equation {
    pub terms: Vec<(usize, f64)>,
    pub rhs: f64,
}

/// The equations contradict each other, so no values satisfy all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoSolution;

impl fmt::Display for NoSolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the equations contradict each other")
    }
}

impl std::error::Error for NoSolution {}

/// Solves a system of linear equations with Gauss-Jordan elimination.
///
/// Unknowns are numbered `0..n_unknowns`. The result has one entry per unknown:
/// `Some(value)` when the equations pin it down, and `None` when they leave it free.
/// Values are `f64`, so round them if you expect whole numbers.
///
/// # Errors
///
/// Returns [`NoSolution`] if the equations contradict each other, like `x0 = 1` and `x0 = 2`.
///
/// # Panics
///
/// Panics if an equation uses an unknown that is `n_unknowns` or larger.
///
/// # Examples
///
/// ```
/// use aoc_utils::linalg::{solve, Equation};
///
/// // x0 = 5, x1 - x0 = 3, and x2 is in no equation
/// let equations = [
///     Equation { terms: vec![(0, 1.0)], rhs: 5.0 },
///     Equation { terms: vec![(1, 1.0), (0, -1.0)], rhs: 3.0 },
/// ];
/// assert_eq!(solve(3, &equations), Ok(vec![Some(5.0), Some(8.0), None]));
/// ```
pub fn solve(n_unknowns: usize, equations: &[Equation]) -> Result<Vec<Option<f64>>, NoSolution> {
    // One row per equation: the coefficients of every unknown, then the right-hand side
    let rhs_col = n_unknowns;
    let mut grid = equations
        .iter()
        .map(|eq| {
            let mut coeffs = vec![0.0; rhs_col + 1];
            for &(index, coeff) in &eq.terms {
                assert!(
                    index < n_unknowns,
                    "unknown {index} is out of range for {n_unknowns} unknowns"
                );
                // += so an unknown listed twice in one equation adds up
                coeffs[index] += coeff;
            }
            coeffs[rhs_col] = eq.rhs;
            coeffs
        })
        .collect::<Vec<_>>();

    // Gauss-Jordan: give each column a pivot row with a 1 in that column and 0 in all
    // other rows. Pivot row i belongs to the unknown pivot_cols[i].
    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();
    for col in 0..n_unknowns {
        if pivot_row == grid.len() {
            break;
        }

        // Use the unused row with the largest value in this column, to keep rounding
        // errors small (partial pivoting)
        let best = (pivot_row..grid.len())
            .max_by(|&a, &b| grid[a][col].abs().total_cmp(&grid[b][col].abs()))
            .expect("pivot_row < grid.len(), so the range should not be empty");
        if grid[best][col].abs() < EPS {
            // No unused row has this unknown, so it is free
            continue;
        }

        // Move the pivot row into place and scale it so the pivot is 1
        grid.swap(pivot_row, best);
        let value = grid[pivot_row][col];
        for v in &mut grid[pivot_row] {
            *v /= value;
        }

        // Subtract the pivot row from every other row so this column becomes 0 there
        let pivot = grid[pivot_row].clone();
        for (r, row) in grid.iter_mut().enumerate() {
            if r == pivot_row {
                continue;
            }
            let factor = row[col];
            if factor.abs() < EPS {
                // Already 0, which is most rows when each equation has few unknowns
                continue;
            }
            for (x, p) in row.iter_mut().zip(&pivot) {
                *x -= factor * p;
            }
        }

        pivot_cols.push(col);
        pivot_row += 1;
    }

    // A row that ended up as `0 = something that isn't 0` can never hold
    for row in &grid {
        if row[..rhs_col].iter().all(|v| v.abs() < EPS) && row[rhs_col].abs() >= EPS {
            return Err(NoSolution);
        }
    }

    // A pivot row with nothing else in it says `x_col = rhs`. If it still has a free
    // unknown in it, x_col depends on that one and is not pinned down.
    let mut values = vec![None; n_unknowns];
    for (i, &col) in pivot_cols.iter().enumerate() {
        if grid[i][..rhs_col]
            .iter()
            .enumerate()
            .all(|(c, v)| c == col || v.abs() < EPS)
        {
            values[col] = Some(grid[i][rhs_col]);
        }
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(got: &[Option<f64>], want: &[Option<f64>]) {
        assert_eq!(got.len(), want.len(), "number of unknowns");
        for (i, (g, w)) in got.iter().zip(want).enumerate() {
            match (g, w) {
                (Some(g), Some(w)) => assert!((g - w).abs() < EPS, "x{i}: got {g}, want {w}"),
                (None, None) => {}
                _ => panic!("x{i}: got {g:?}, want {w:?}"),
            }
        }
    }

    #[test]
    fn one_solution() {
        // x0 = 5, x1 - x0 = 3, 2 * x2 - x0 - x1 = 0
        let equations = [
            Equation {
                terms: vec![(0, 1.0)],
                rhs: 5.0,
            },
            Equation {
                terms: vec![(1, 1.0), (0, -1.0)],
                rhs: 3.0,
            },
            Equation {
                terms: vec![(2, 2.0), (0, -1.0), (1, -1.0)],
                rhs: 0.0,
            },
        ];
        let got = solve(3, &equations).expect("the equations should have a solution");
        assert_close(&got, &[Some(5.0), Some(8.0), Some(6.5)]);
    }

    #[test]
    fn partly_determined() {
        let equations = [
            Equation {
                terms: vec![(0, 1.0)],
                rhs: 5.0,
            },
            Equation {
                terms: vec![(1, 1.0), (2, 1.0)],
                rhs: 3.0,
            },
        ];
        let got = solve(3, &equations).expect("the equations should have a solution");
        assert_close(&got, &[Some(5.0), None, None]);
    }

    #[test]
    fn combined_rules() {
        let equations = [
            Equation {
                terms: vec![(0, 2.0), (1, -1.0), (2, -1.0)],
                rhs: 0.0,
            },
            Equation {
                terms: vec![(0, 2.0), (1, -1.0), (3, -1.0)],
                rhs: 0.0,
            },
            Equation {
                terms: vec![(2, 1.0)],
                rhs: 4.0,
            },
        ];
        let got = solve(4, &equations).expect("the equations should have a solution");
        assert_close(&got, &[None, None, Some(4.0), Some(4.0)]);
    }

    #[test]
    fn needs_row_swap() {
        // x1 = 2, x0 + x1 = 5
        // The first equation has no x0, so it can't be the pivot row for x0
        let equations = [
            Equation {
                terms: vec![(1, 1.0)],
                rhs: 2.0,
            },
            Equation {
                terms: vec![(0, 1.0), (1, 1.0)],
                rhs: 5.0,
            },
        ];
        let got = solve(2, &equations).expect("the equations should have a solution");
        assert_close(&got, &[Some(3.0), Some(2.0)]);
    }

    #[test]
    fn repeated_equation() {
        // x0 = 1, 2 * x0 = 2
        // The second equation says the same thing, so it is not a contradiction
        let equations = [
            Equation {
                terms: vec![(0, 1.0)],
                rhs: 1.0,
            },
            Equation {
                terms: vec![(0, 2.0)],
                rhs: 2.0,
            },
        ];
        let got = solve(1, &equations).expect("the equations should have a solution");
        assert_close(&got, &[Some(1.0)]);
    }

    #[test]
    fn unused_unknown() {
        // x0 = 7, and x1 is in no equation
        let equations = [Equation {
            terms: vec![(0, 1.0)],
            rhs: 7.0,
        }];
        let got = solve(2, &equations).expect("the equations should have a solution");
        assert_close(&got, &[Some(7.0), None]);
    }

    #[test]
    fn contradiction() {
        // x0 = 1 and x0 = 2 can't both hold
        let equations = [
            Equation {
                terms: vec![(0, 1.0)],
                rhs: 1.0,
            },
            Equation {
                terms: vec![(0, 1.0)],
                rhs: 2.0,
            },
        ];
        assert_eq!(solve(1, &equations), Err(NoSolution));
    }
}
