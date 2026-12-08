use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(7);

#[derive(Hash, PartialEq, Eq, Clone, Debug)]
enum Instr {
    At((i64, i64)),
    From((i64, i64), String),
    Between(String, String),
}

fn to_coords(input: &str) -> (i64, i64) {
    let mut v = input.split(",");
    let x = v.next().unwrap();
    let y = v.next().unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}
fn parse_line(line: &str) -> (String, Instr) {
    let mut line = line.split(" is ");
    let label = line.next().unwrap().to_string();
    let instr = line.next().unwrap();
    if instr.starts_with("at ") {
        let instr = instr.replace("at ", "");
        (label, Instr::At(to_coords(&instr)))
    } else if instr.starts_with("between ") {
        let instr = instr.replace("between ", "");
        let mut v = instr.split(" and ");
        let a = v.next().unwrap();
        let b = v.next().unwrap();
        (label, Instr::Between(a.to_string(), b.to_string()))
    } else {
        let mut v = instr.split(" from ");
        let coords = to_coords(v.next().unwrap());
        let from = v.next().unwrap();
        (label, Instr::From(coords, from.to_string()))
    }
}

fn parse_to_map(input: &str) -> HashMap<String, Instr> {
    let mut map = HashMap::new();
    for line in input.lines() {
        let (label, instr) = parse_line(line);
        map.insert(label, instr);
    }
    map
}

fn parse_to_vec(input: &str) -> Vec<(String, Instr)> {
    let mut map = Vec::new();
    for line in input.lines() {
        let (label, instr) = parse_line(line);
        map.push((label, instr));
    }
    map
}

fn recurse(label: &str, map: &HashMap<String, Instr>) -> (i64, i64) {
    if let Some(node) = map.get(label) {
        match node {
            Instr::At((x, y)) => (*x, *y),
            Instr::Between(a, b) => {
                let a = recurse(a, map);
                let b = recurse(b, map);
                (a.0 - (a.0 - b.0) / 2, a.1 - (a.1 - b.1) / 2)
            }
            Instr::From((x, y), a) => {
                let a = recurse(a, map);
                (a.0 + x, a.1 + y)
            }
        }
    } else {
        unreachable!("Should not have found a label not in a map");
    }
}

// Slightly janky helper function that provides a list of all the variables involved for a given equation.
fn vars_involved(lhs: &str, instr: &Instr) -> Vec<String> {
    match instr {
        Instr::From(_, l) => vec![lhs.to_string(), l.clone()],
        Instr::Between(a, b) => vec![lhs.to_string(), a.clone(), b.clone()],
        _ => vec![lhs.to_string()],
    }
}

// Really simple recursive resolution.
pub fn part_one(input: &str) -> Option<String> {
    let map = parse_to_map(input);
    let location = recurse("SHOVEL", &map);
    Some(format!("{},{}", location.0, location.1))
}

pub fn part_two(input: &str) -> Option<String> {
    let target = "X".to_string();

    // Some variables appear on the left-hand side of multiple equations. We didn't need it for part one, but we do need it for part two
    // hence the move to a vector from a map.
    let map = parse_to_vec(input);

    // First, we prune the subgraph so we only include relative equations and variables.
    let mut seen = HashSet::new();
    let mut to_visit = VecDeque::new();
    to_visit.push_back(target.clone());

    // Just calculate this once.
    let map_of_involved: Vec<_> = map.iter().map(|(k, v)| vars_involved(k, v)).collect();

    // Just BFS through the equations, starting at the target and propagating up.
    while let Some(val) = to_visit.pop_front() {
        seen.insert(val.clone());

        let involved: Vec<_> = map_of_involved
            .iter()
            .filter(|involved| involved.contains(&val))
            .flatten()
            .collect();

        for item in involved {
            if *item != val && !seen.contains(item) {
                to_visit.push_back(item.clone());
            }
        }
    }

    // This is slow; could fold it into the above loop.
    let to_solve: Vec<_> = map
        .iter()
        .filter(|(k, v)| seen.iter().any(|seen| vars_involved(k, v).contains(seen)))
        .collect();

    // Need to put the target as the final column.
    seen.remove(&target);
    let mut xs: Vec<String> = seen.into_iter().collect();
    xs.push(target);

    // Now build the matrix of coefficients for each variable - Must be a better way of doing this.

    let num_cols = xs.len() + 1;
    let mut x_rows = vec![];
    let mut y_rows = vec![];

    for (k, v) in &to_solve {
        let mut x_row = vec![0; num_cols];
        let mut y_row = vec![0; num_cols];

        let kl = xs.iter().position(|x| x == k).unwrap();
        match v {
            Instr::Between(a, b) => {
                let al = xs.iter().position(|x| x == a).unwrap();
                let bl = xs.iter().position(|x| x == b).unwrap();
                x_row[kl] = 2;
                y_row[kl] = 2;

                x_row[al] = -1;
                y_row[al] = -1;
                x_row[bl] = -1;
                y_row[bl] = -1;
            }
            Instr::From((x, y), a) => {
                let al = xs.iter().position(|x| x == a).unwrap();
                x_row[kl] = 1;
                y_row[kl] = 1;

                x_row[al] = -1;
                y_row[al] = -1;

                x_row[num_cols - 1] = *x;
                y_row[num_cols - 1] = *y;
            }
            Instr::At((x, y)) => {
                x_row[kl] = 1;
                y_row[kl] = 1;

                x_row[num_cols - 1] = *x;
                y_row[num_cols - 1] = *y;
            }
        }
        x_rows.push(x_row);
        y_rows.push(y_row);
    }
    let x_rows: Vec<_> = x_rows
        .iter()
        .map(|r| r.iter().map(|a| *a as f64).collect::<Vec<_>>())
        .collect();
    let y_rows: Vec<_> = y_rows
        .iter()
        .map(|r| r.iter().map(|a| *a as f64).collect::<Vec<_>>())
        .collect();
    let x_sol = solve_for_target(x_rows).unwrap();
    let y_sol = solve_for_target(y_rows).unwrap();
    Some(format!("{},{}", x_sol, y_sol))
}

/// Gaussian elimination with floats.
/// `matrix` must hold the coefficient of the target variable on the right-hand side.
fn solve_for_target(mut matrix: Vec<Vec<f64>>) -> Option<f64> {
    // Anything smaller than this is treated as zero (float rounding noise).
    const EPSILON: f64 = 1e-9;

    let num_rows = matrix.len();
    let num_vars = matrix[0].len() - 1;
    let rhs_col = num_vars;
    let target_col = num_vars - 1;

    let mut pivot_row = 0;

    for pivot_col in 0..num_vars {
        // Ran out of equations: every remaining column is a free variable.
        if pivot_row == num_rows {
            break;
        }

        // Need to find a row that contains the variable associated with this column.
        // The bigger the better, apparently, as it produces floating-point errors.
        let best_row = (pivot_row..num_rows).max_by(|&row_a, &row_b| {
            let value_a = matrix[row_a][pivot_col].abs();
            let value_b = matrix[row_b][pivot_col].abs();
            value_a.total_cmp(&value_b)
        })?;

        // If even the best is zero, this column is useless
        // Stay on the same pivot row and try the next column.
        if matrix[best_row][pivot_col].abs() < EPSILON {
            continue;
        }

        matrix.swap(pivot_row, best_row);
        // The value of the pivot column in the pivot row.
        let pivot = matrix[pivot_row][pivot_col];

        // Early exit
        if pivot_col == target_col {
            return Some(matrix[pivot_row][rhs_col] / pivot);
        }

        // Remove this variable from every equation below the pivot row.
        for row in pivot_row + 1..num_rows {
            // How many times does the pivot row's pivot column, go into this row's pivot column?
            let multiplier = matrix[row][pivot_col] / pivot;

            // nothing to subtract so skip
            if multiplier == 0.0 {
                continue;
            }

            // We now subtract each column multiplied by the multiplier.
            for col in pivot_col..=rhs_col {
                matrix[row][col] -= multiplier * matrix[pivot_row][col];
            }

            // This should be zero anyway, but just to account for float funnies.
            matrix[row][pivot_col] = 0.0;
        }

        // And move down to the next break.
        pivot_row += 1;
    }

    // gone wrong
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        // no test cases
    }
}
