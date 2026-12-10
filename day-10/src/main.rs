use std::collections::{HashMap, BinaryHeap};

type Cell = (i32, i32);
type Grid = HashMap<Cell, char>;

type Node = Vec<(i32, i32)>;
type Costs = HashMap<Node, (i64, i64)>;

fn parse_input(input: &str) -> impl Iterator<Item=Grid> {
    input.split("\n\n").map(parse_grid)
}

fn parse_grid(grid: &str) -> Grid {
    grid.lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars()
                .enumerate()
                .map(move |(x, c)| ((x as i32, y as i32), c))
        })
        .collect()
}

fn neighbours(grid: &Grid, node: &Node) -> impl Iterator<Item=Vec<Cell>> {
    [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(move |&(dx, dy)| {
        node.iter()
            .map(|&(x, y)| {
                match grid.get(&(x + dx, y + dy)) {
                    Some('#') | None => (x, y),
                    Some(_) => (x + dx, y + dy),
                }
            }).collect()
    })
}

fn a_star(
    grid: &Grid,
    init: Node,
    stop: char,
    full: bool,
    h_fn: impl Fn(&Node) -> i64,
) -> (Node, Costs) {
    let mut cost = Costs::from([(init.clone(), (0, 0))]);
    let mut queue = BinaryHeap::from([(0, 0, init)]);

    let mut goal = None;
    while let Some((neg_f, g, node)) = queue.pop() {
        if node.iter().all(|c| grid.get(c) == Some(&stop)) {
            goal = Some(node.clone());
            if !full {
                break;
            }
        }
        if (-neg_f, g) > cost[&node] {
            continue;
        }

        for succ in neighbours(grid, &node) {
            let new_g = g + 1;
            let new_f = new_g + h_fn(&succ);

            let (old_f, old_g) = cost.entry(succ.clone())
                .or_insert((new_f + 1, new_g));

            if (*old_f, *old_g) > (new_f, new_g) {
                (*old_f, *old_g) = (new_f, new_g);
                queue.push((-new_f, new_g, succ));
            }
        }
    }

    (goal.unwrap(), cost)
}

fn part_1(input: String) -> i64 {
    parse_input(&input)
        .map(|grid| {
            grid.iter()
                .filter(|&(_, &c)| c == '@')
                .map(|(&c, _)| {
                    let (goal, costs) = a_star(&grid, vec![c], 'S', false, |_| 0);
                    costs[&goal].1
                })
                .sum::<i64>()
        })
        .product()
}

fn part_2(input: String) -> i64 {
    parse_input(&input)
        .map(|grid| {
            let shelters = grid.iter()
                .filter(|&(_, &c)| c == 'S')
                .map(|(&c, _)| c)
                .collect::<Vec<_>>();

            let (robots, h_maps) = shelters.iter()
                .map(|&c| a_star(&grid, vec![c], '@', true, |_| 0))
                .map(|(r, m)| (r[0], m))
                .unzip::<_, _, Vec<_>, Vec<_>>();

            let (_, costs) = a_star(&grid, robots, 'S', false, |node| {
                node.windows(1)
                    .zip(&h_maps)
                    .map(|(n, m)| m[n].1)
                    .max()
                    .unwrap()
            });

            costs[&shelters].1
        })
        .product()
}

aoc::main!();
