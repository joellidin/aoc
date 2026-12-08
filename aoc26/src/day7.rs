use std::collections::HashMap;

use aoc_utils::{
    linalg::{Equation, solve},
    prelude::*,
};

/// Every rule as an equation, once for the x axis and once for the y axis.
pub struct Equations {
    /// The unknown's number for each point name
    index_of: HashMap<String, usize>,
    x: Vec<Equation>,
    y: Vec<Equation>,
}

/// Returns the unknown's number for `name`, giving it the next free one if it is new.
fn index(index_of: &mut HashMap<String, usize>, name: &str) -> usize {
    let next = index_of.len();
    *index_of.entry(name.to_string()).or_insert(next)
}

pub fn generator(input: &str) -> Equations {
    let mut x_equations = Vec::new();
    let mut y_equations = Vec::new();
    let mut index_of = HashMap::new();
    input.lines().for_each(|line| {
        let (name, rule) = line
            .split_once(" ")
            .expect("a line should start with a name");
        let point = index(&mut index_of, name);
        if rule.contains(" at ") {
            // point = (x, y)
            let &[x, y, ..] = extract_integers::<i32>(rule).as_slice() else {
                panic!("an at rule should have two numbers")
            };
            x_equations.push(Equation {
                terms: vec![(point, 1.0)],
                rhs: x.into(),
            });
            y_equations.push(Equation {
                terms: vec![(point, 1.0)],
                rhs: y.into(),
            });
        } else if let Some((_, ends)) = rule.split_once(" between ") {
            // 2 * point - a - b = 0
            let (a_name, b_name) = ends
                .split_once(" and ")
                .expect("a between rule should contain ' and '");
            let a = index(&mut index_of, a_name);
            let b = index(&mut index_of, b_name);
            let equation = Equation {
                terms: vec![(point, 2.0), (a, -1.0), (b, -1.0)],
                rhs: 0.0,
            };
            x_equations.push(equation.clone());
            y_equations.push(equation);
        } else {
            // point - from = (dx, dy)
            let &[dx, dy, ..] = extract_integers::<i32>(rule).as_slice() else {
                panic!("a from rule should have two numbers")
            };
            let (_, from_name) = rule
                .split_once(" from ")
                .expect("a from rule should contain ' from '");
            let from = index(&mut index_of, from_name);
            let terms = vec![(point, 1.0), (from, -1.0)];
            x_equations.push(Equation {
                terms: terms.clone(),
                rhs: dx.into(),
            });
            y_equations.push(Equation {
                terms,
                rhs: dy.into(),
            });
        }
    });
    Equations {
        index_of,
        x: x_equations,
        y: y_equations,
    }
}

/// Solves the x and y equations and returns where the point `name` is.
fn position_of(name: &str, equations: &Equations) -> Vec2<i32> {
    let n_unknowns = equations.index_of.len();
    let xs = solve(n_unknowns, &equations.x).expect("the rules should not contradict each other");
    let ys = solve(n_unknowns, &equations.y).expect("the rules should not contradict each other");
    let i = equations.index_of[name];
    let x = xs[i].expect("the rules should pin down the point's x");
    let y = ys[i].expect("the rules should pin down the point's y");
    Vec2 {
        x: x.round() as i32,
        y: y.round() as i32,
    }
}

pub fn part_1(equations: &Equations) -> String {
    let shovel = position_of("SHOVEL", equations);
    format!("{},{}", shovel.x, shovel.y)
}

pub fn part_2(equations: &Equations) -> String {
    let barrel = position_of("X", equations);
    format!("{},{}", barrel.x, barrel.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#;

    #[test]
    fn part_1_test() {
        let generator_output = generator(INPUT);
        let result = part_1(&generator_output);
        assert_eq!(result, "10185,13797");
    }
}
