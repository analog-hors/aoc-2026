fn valid_period(s: &str, k: usize) -> bool {
    let mut slots = vec!['?'; k];

    for (c, r) in s.chars()
        .filter(|c| !c.is_ascii_whitespace())
        .zip((0..k).cycle())
    {
        if c != '?' && slots[r] != c {
            if slots[r] != '?' {
                return false;
            }
            slots[r] = c;
        }
    }

    true
}

fn barcode_cost(s: &str) -> usize {
    (1..s.len()).find(|&k| valid_period(s, k)).unwrap_or(s.len())
}

fn part_1(input: String) -> usize {
    input.lines().map(barcode_cost).sum()
}

fn part_2(input: String) -> usize {
    barcode_cost(&input)
}

aoc::main!();
