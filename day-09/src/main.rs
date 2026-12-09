use std::collections::{HashMap, HashSet, VecDeque};

type Cell = (i32, i32);
type Grid = HashMap<Cell, char>;
type Ends = HashMap<Cell, Cell>;

const TRACES: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

fn parse_input(grid: &str) -> Grid {
    grid.lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars()
                .enumerate()
                .map(move |(x, c)| ((x as i32, y as i32), c))
        })
        .collect()
}

fn neighbours(x: i32, y: i32) -> [(i32, i32); 4] {
    [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
}

#[allow(clippy::identity_op)]
fn connections(c: char, x: i32, y: i32) -> Option<[(i32, i32); 2]> {
    Some(match c {
        '|' => [(x + 0, y + 1), (x + 0, y - 1)],
        '-' => [(x + 1, y + 0), (x - 1, y + 0)],
        'F' => [(x + 0, y + 1), (x + 1, y + 0)],
        '7' => [(x + 0, y + 1), (x - 1, y + 0)],
        'L' => [(x + 0, y - 1), (x + 1, y + 0)],
        'J' => [(x + 0, y - 1), (x - 1, y + 0)],
        _ => return None,
    })
}

fn has_connection(c: char, x: i32, y: i32, nx: i32, ny: i32) -> bool {
    match connections(c, x, y) {
        Some(cells) => cells.contains(&(nx, ny)),
        None => false,
    }
}

fn valid_trace(grid: &Grid, c: char, x: i32, y: i32) -> bool {
    neighbours(x, y).iter().all(|&(nx, ny)| {
        let &nc = grid.get(&(nx, ny)).unwrap_or(&'#');
        if nc == '.' {
            return true;
        }

        let fw = has_connection(c, x, y, nx, ny);
        let bw = has_connection(nc, nx, ny, x, y);

        fw == bw
    })
}

fn deduce_greedy(grid: &mut Grid) {
    let mut queue = VecDeque::new();
    let mut queued = HashSet::new();

    for (&(x, y), c) in &*grid {
        if *c == '.' {
            queue.push_back((x, y));
            queued.insert((x, y));
        }
    }

    while let Some((x, y)) = queue.pop_back() {
        queued.remove(&(x, y));

        let mut solutions = TRACES.into_iter()
            .filter(|&c| valid_trace(grid, c, x, y));

        let (Some(c), None) = (solutions.next(), solutions.next()) else {
            continue;
        };

        grid.insert((x, y), c);
        for (nx, ny) in neighbours(x, y) {
            if grid.get(&(nx, ny)) == Some(&'.') && queued.insert((nx, ny)) {
                queue.push_back((nx, ny));
            }
        }
    }
}

fn extract_holes(grid: &mut Grid) -> Vec<Grid> {
    let mut holes = Vec::new();
    let mut visited = HashSet::new();

    for (&(x, y), &c) in &*grid {
        if c != '.' || visited.contains(&(x, y)) {
            continue;
        }

        let mut hole = Grid::from([((x, y), c)]);
        let mut queue = VecDeque::from([(x, y)]);

        while let Some((x, y)) = queue.pop_back() {
            for (nx, ny) in neighbours(x, y) {
                if grid.get(&(nx, ny)) != Some(&'.') {
                    continue;
                }
                if hole.insert((nx, ny), '.').is_none() {
                    queue.push_back((nx, ny));
                }
            }
        }

        visited.extend(hole.keys().copied());
        holes.push(hole);
    }

    holes
}

fn extract_ends(grid: &Grid) -> Option<Ends> {
    let mut ends = Ends::new();
    let mut unused = 2 * grid.values()
        .filter(|&&c| c != '.' && c != '#')
        .count();

    for (&(x, y), &c) in grid {
        let Some(cells) = connections(c, x, y) else {
            continue;
        };

        let start = cells.iter().find(|&&(x, y)| {
            matches!(grid.get(&(x, y)), Some('.') | None)
        });
        let Some(&(sx, sy)) = start else {
            continue;
        };

        let mut px = sx;
        let mut py = sy;
        let mut ex = x;
        let mut ey = y;

        #[allow(clippy::while_let_loop)]
        loop {
            let Some(&ec) = grid.get(&(ex, ey)) else {
                break;
            };
            let Some(neighs) = connections(ec, ex, ey) else {
                break;
            };

            unused -= 1;
            for (nx, ny) in neighs {
                if (nx, ny) != (px, py) {
                    (px, py) = (ex, ey);
                    (ex, ey) = (nx, ny);
                    break;
                }
            }
        }

        if (x, y) == (px, py) {
            unused -= 1;
        }

        // if (sx, sy) < (ex, ey) {
        //     continue;
        // }

        let s_key = (sx + x, sy + y);
        let e_key = (ex + px, ey + py);

        ends.insert(s_key, e_key);
        ends.insert(e_key, s_key);
    }

    (unused == 0).then_some(ends)
}

fn solve_hole(
    grid: &mut Grid,
    hole: &mut Grid,
    open: &mut Vec<Cell>,
    sols: &mut Vec<Grid>,
) {
    let Some((x, y)) = open.pop() else {
        sols.push(hole.clone());
        return;
    };

    assert_eq!(grid[&(x, y)], '.');
    assert_eq!(hole[&(x, y)], '.');

    for c in TRACES {
        if valid_trace(grid, c, x, y) {
            grid.insert((x, y), c);
            hole.insert((x, y), c);
            solve_hole(grid, hole, open, sols);
        }
    }

    grid.insert((x, y), '.');
    hole.insert((x, y), '.');
    open.push((x, y));
}

fn merge_ends<'a>(mut ends_a: &'a Ends, mut ends_b: &'a Ends) -> (Ends, usize) {
    // println!("trying to merge");
    // println!("ends_a");
    // for (&(ax, ay), &(bx, by)) in ends_a {
    //     if (ax, ay) < (bx, by) {
    //         println!(
    //             "{}, {} -> {}, {} ",
    //             ax as f32 * 0.5,
    //             ay as f32 * 0.5,
    //             bx as f32 * 0.5,
    //             by as f32 * 0.5,
    //         );
    //     }
    // }
    // println!();

    // println!("ends_b");
    // for (&(ax, ay), &(bx, by)) in ends_b {
    //     if (ax, ay) < (bx, by) {
    //             println!(
    //             "{}, {} -> {}, {} ",
    //             ax as f32 * 0.5,
    //             ay as f32 * 0.5,
    //             bx as f32 * 0.5,
    //             by as f32 * 0.5,
    //         );
    //     }
    // }
    // println!();

    let mut merged = Ends::new();
    let mut unused = ends_a.keys()
        .chain(ends_b.keys())
        .collect::<HashSet<_>>();

    for &key in ends_a.keys().chain(ends_b.keys()) {
        let mut end = match (ends_a.get(&key), ends_b.get(&key)) {
            (Some(&key), None) => key,
            (None, Some(&key)) => {
                (ends_a, ends_b) = (ends_b, ends_a);
                key
            }
            _ => continue,
        };
        unused.remove(&key);
        unused.remove(&end);

        while let Some(&next) = ends_b.get(&end) {
            (ends_a, ends_b) = (ends_b, ends_a);
            end = next;
            unused.remove(&end);
        }

        merged.insert(key, end);
    }

    // println!("merged");
    // for (&(ax, ay), &(bx, by)) in &merged {
    //     if (ax, ay) < (bx, by) {
    //             println!(
    //             "{}, {} -> {}, {} ",
    //             ax as f32 * 0.5,
    //             ay as f32 * 0.5,
    //             bx as f32 * 0.5,
    //             by as f32 * 0.5,
    //         );
    //     }
    // }
    // println!();

    // println!("unused");
    // for &&(ax, ay) in &unused {
    //     println!(
    //         "{}, {} ",
    //         ax as f32 * 0.5,
    //         ay as f32 * 0.5,
    //     );
    // }
    // println!();


    if let Some(&key) = unused.iter().next() {
        let mut end = ends_a.get(key).unwrap();
        unused.remove(key);
        unused.remove(end);

        while end != key {
            end = ends_b.get(end).unwrap();
            unused.remove(end);
            (ends_a, ends_b) = (ends_b, ends_a);
        }

        if unused.is_empty() {
            return (merged, 1);
        } else {
            return (merged, 2);
        }
    }

    (merged, 0)
}

fn solve(grid: &mut Grid, ends: &Ends, stack: &mut Vec<Vec<(Grid, Ends)>>) -> bool {
    let Some(holes) = stack.pop() else {
        return true;
    };

    // println!("iterating over {:?}", holes);
    for (hole, hole_ends) in &holes {
        let (ends, cycles) = merge_ends(ends, hole_ends);
        if cycles > 0 || stack.is_empty() {
            if cycles <= 1 && stack.is_empty() {
                grid.extend(hole);
                return true;
            }
            continue;
        }

        if solve(grid, &ends, stack) {
            grid.extend(hole);
            return true;
        }
    }

    stack.push(holes);
    false
}

fn score_grid(grid: &Grid) -> u64 {
    grid.iter()
        .map(|(&(x, y), c)| {
            (x as u64 * 1000 + y as u64 + 1) * match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            }
        })
        .sum()
}

fn part_1(input: String) -> u64 {
    let mut grid = parse_input(&input);
    deduce_greedy(&mut grid);
    score_grid(&grid)
}

fn part_2(input: String) -> u64 {
    let mut grid = parse_input(&input);
    deduce_greedy(&mut grid);

    let mut stack = Vec::new();
    // println!("extracting holes");
    for mut hole in extract_holes(&mut grid) {
        let mut open = hole.keys().copied().collect::<Vec<_>>();
        open.sort_unstable();

        let mut sols = Vec::new();
        solve_hole(&mut grid, &mut hole, &mut open, &mut sols);

        let sols = sols.into_iter()
            .filter_map(|hole| {
                let ends = extract_ends(&hole)?;

                // let mut cy = 0;
                // while grid.get(&(0, cy)).is_some() {
                //     let mut cx = 0;
                //     while let Some(c) = grid.get(&(cx, cy)) {
                //         if let Some(c) = hole.get(&(cx, cy)) {
                //             print!("\x1b[0;31m{c}\x1b[0m");
                //         } else {
                //             print!("{c}\x1b[0m");
                //         }
                //         cx += 1;
                //     }
                //     println!();
                //     cy += 1;
                // }
                // println!();

                Some((hole, ends))
            })
            .collect::<Vec<_>>();

        // println!("{} sols", sols.len());

        stack.push(sols);
    }
    // println!("{} sols total", total);
    // println!("slen {:?}", stack.len());

    stack.sort_unstable_by_key(|s| -(s.len() as i32));

    // for sols in &stack {
    //     for (_, ends) in sols {
    //         println!("init ends: {:?}", ends);
    //     }
    // }

    let ends = extract_ends(&grid).unwrap();
    solve(&mut grid, &ends, &mut stack);

    // let mut cy = 0;
    // while grid.get(&(0, cy)).is_some() {
    //     let mut cx = 0;
    //     while let Some(c) = grid.get(&(cx, cy)) {
    //         // if let Some(c) = hole.get(&(cx, cy)) {
    //         //     print!("\x1b[0;31m{c}\x1b[0m");
    //         // } else {
    //         print!("{c}\x1b[0m");
    //         // }
    //         cx += 1;
    //     }
    //     println!();
    //     cy += 1;
    // }
    // println!();

    score_grid(&grid)
}

aoc::main!();
