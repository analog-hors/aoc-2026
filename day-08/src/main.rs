fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut parts = input.lines().map(|line| {
        line.rsplit_once(' ').unwrap().1
    });

    (
        parts.next().unwrap(),
        parts.next().unwrap().parse().unwrap(),
        parts.next().unwrap().parse().unwrap(),
    )
}

fn nth(s: &str, mut i: usize) -> char {
    while i >= s.len() {
        i -= s.len();
        let n = ((i * 8 + 1).isqrt() - 1) / 2;
        let t = n * (n + 1) / 2;
        i = n + (t + n - i);
    }
    s.as_bytes()[i] as char
}

fn part_1(input: String) -> String {
    let (s, i, k) = parse_input(&input);
    (i..i + k).map(|i| nth(s, i - 1)).collect()
}

fn part_2(input: String) -> String {
    let (s, i, k) = parse_input(&input);
    (i..i + k).map(|i| nth(s, i + 99_999_999_999_999)).collect()
}

aoc::main!();
