use std::collections::HashSet;

fn parse_input(input: &str) -> HashSet<(i32, i32)> {
    input.lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(x, _)| (x as i32, y as i32))
        })
        .collect()
}

fn part_1(input: String) -> usize {
    let trees = parse_input(&input);

    let mut squares = 0;
    for &(x0, y0) in &trees {
        for &(x1, y1) in &trees {
            if x0 >= x1 || y0 >= y1 || x1 - x0 != y1 - y0 {
                continue;
            }
            if trees.contains(&(x0, y1)) && trees.contains(&(x1, y0)) {
                squares += 1;
            }
        }
    }

    squares
}

fn part_2(input: String) -> usize {
    let trees = parse_input(&input);

    let mut squares = 0;
    for &(x0, y0) in &trees {
        for &(x1, y1) in &trees {
            if (x0, y0) >= (x1, y1) {
                continue;
            }

            let x2 = x1 - (y0 - y1);
            let y2 = y1 + (x0 - x1);
            if (x0, y0) >= (x2, y2) {
                continue;
            }

            let x3 = x2 - (y1 - y2);
            let y3 = y2 + (x1 - x2);
            if (x0, y0) >= (x3, y3) {
                continue;
            }

            if trees.contains(&(x2, y2)) && trees.contains(&(x3, y3)) {
                squares += 1;
            }
        }
    }

    squares
}

aoc::main!();
