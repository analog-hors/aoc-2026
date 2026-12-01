use std::collections::HashMap;

fn parse_input(input: &str) -> impl Iterator<Item=i32> {
    input.lines().map(|n| n.parse().unwrap())
}

fn top3_product(input: &str, sign: i32) -> i32 {
    let mut counts = HashMap::new();
    for id in parse_input(input) {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut top3 = counts.into_iter().collect::<Vec<_>>();
    top3.select_nth_unstable_by_key(2, |(_, k)| k * sign);

    top3[0].0 * top3[1].0 * top3[2].0
}

fn part_1(input: String) -> i32 {
    top3_product(&input, -1)
}

fn part_2(input: String) -> i32 {
    top3_product(&input, 1)
}

aoc::main!();
