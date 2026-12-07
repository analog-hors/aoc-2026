use std::collections::HashMap;

const EPS: f64 = 1e-5;

fn parse_input(input: &str) -> (Vec<Vec<f64>>, HashMap<&str, [usize; 2]>) {
    let mut node_cols = HashMap::new();
    let mut equations = Vec::new();

    let mut get_cols = |node| {
        let next = node_cols.len() * 2;
        *node_cols.entry(node).or_insert([next, next + 1])
    };

    for line in input.lines() {
        match line.split([' ', ',']).collect::<Vec<_>>()[..] {
            [a, "is", "at", x, y] => {
                let x = x.parse().unwrap();
                let y = y.parse().unwrap();
                let [ax, ay] = get_cols(a);

                equations.extend([
                    (vec![(ax, 1.0)], x),
                    (vec![(ay, 1.0)], y),
                ]);
            }
            [a, "is", x, y, "from", b] => {
                let x = x.parse().unwrap();
                let y = y.parse().unwrap();
                let [ax, ay] = get_cols(a);
                let [bx, by] = get_cols(b);

                equations.extend([
                    (vec![(ax, 1.0), (bx, -1.0)], x),
                    (vec![(ay, 1.0), (by, -1.0)], y),
                ]);
            }
            [a, "is", "between", b, "and", c] => {
                let [ax, ay] = get_cols(a);
                let [bx, by] = get_cols(b);
                let [cx, cy] = get_cols(c);

                equations.extend([
                    (vec![(ax, 2.0), (bx, -1.0), (cx, -1.0)], 0.0),
                    (vec![(ay, 2.0), (by, -1.0), (cy, -1.0)], 0.0),
                ]);
            }
            _ => panic!()
        }
    }

    let rows = equations.len();
    let cols = node_cols.len() * 2 + 1;
    let mut matrix = vec![vec![0.0; cols]; rows];

    for (i, (lhs, rhs)) in equations.into_iter().enumerate() {
        for (j, c) in lhs {
            matrix[i][j] = c;
        }
        matrix[i][cols - 1] = rhs;
    }

    (matrix, node_cols)
}

#[allow(clippy::needless_range_loop)]
fn solve_matrix(mut matrix: Vec<Vec<f64>>) -> Vec<f64> {
    let rows = matrix.len();
    let cols = matrix[0].len();

    let mut pivot = 0;
    let mut pivots = Vec::new();

    for j in 0..cols - 1 {
        let Some(i) = (pivot..rows).find(|&i| matrix[i][j].abs() >= EPS) else {
            continue;
        };
        matrix.swap(i, pivot);

        let scale = 1.0 / matrix[pivot][j];
        for j in j..cols {
            matrix[pivot][j] *= scale;
        }

        for i in 0..rows {
            if i != pivot && matrix[i][j].abs() >= EPS {
                let scale = matrix[i][j];
                for j in j..cols {
                    matrix[i][j] -= matrix[pivot][j] * scale;
                }
            }
        }

        pivots.push(j);
        pivot += 1;

        if pivot >= rows {
            break;
        }
    }

    let mut vector = vec![0.0; cols - 1];
    for (i, j) in pivots.into_iter().enumerate() {
        vector[j] = matrix[i][cols - 1];
    }

    vector
}

fn part_1(input: String) -> String {
    let (matrix, node_cols) = parse_input(&input);
    let vector = solve_matrix(matrix);
    
    let [x_col, y_col] = node_cols["SHOVEL"];
    let x = vector[x_col].round() as i32;
    let y = vector[y_col].round() as i32;

    format!("{x},{y}")
}

fn part_2(input: String) -> String {
    let (matrix, node_cols) = parse_input(&input);
    let vector = solve_matrix(matrix);

    let [x_col, y_col] = node_cols["X"];
    let x = vector[x_col].round() as i32;
    let y = vector[y_col].round() as i32;

    format!("{x},{y}")
}

aoc::main!();
