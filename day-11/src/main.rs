fn parse_line(line: &str) -> ([(i64, i64); 2], i64) {
    let parts = line.split_ascii_whitespace()
        .collect::<Vec<_>>();

    let map = match parts[2..5] {
        ["acc", "+", x] => ( 1, x.parse().unwrap()),
        [x, "-", "acc"] => (-1, x.parse().unwrap()),
        _ => panic!(),
    };

    match parts.get(7..9) {
        Some(["<", x]) => ([map, (1, 0)], x.parse::<i64>().unwrap()),
        Some([">", x]) => ([(1, 0), map], x.parse::<i64>().unwrap() + 1),
        None => ([map; 2], 0),
        _ => panic!(),
    }
}

fn part_1(input: String) -> i64 {
    let mut x = 2026;

    for ([(a0, b0), (a1, b1)], c) in input.lines().map(parse_line) {
        if x < c {
            x = x * a0 + b0;
        } else {
            x = x * a1 + b1;
        }
    }

    x
}

fn part_2(input: String) -> i64 {
    let mut curr = Vec::from([(2026, 2026)]);

    for ([(a0, b0), (a1, b1)], c) in input.lines().rev().map(parse_line) {
        let mut next = Vec::new();
        for (s, e) in curr.drain(..) {
            let mut s0 = (s - b0) * a0;
            let mut e0 = (e - b0) * a0;
            if s0 > e0 {
                (s0, e0) = (e0, s0);
            }
            e0 = e0.min(c - 1);

            if s0 <= e0 {
                next.push((s0, e0));
            }

            let mut s1 = (s - b1) * a1;
            let mut e1 = (e - b1) * a1;
            if s1 > e1 {
                (s1, e1) = (e1, s1);
            }
            s1 = s1.max(c);

            if s1 <= e1 {
                next.push((s1, e1));
            }
        }

        next.sort_unstable();
        if let Some((&(mut cs, mut ce), rest)) = next.split_first() {
            for &(s, e) in rest {
                if cs <= s && s <= ce + 1 {
                    ce = ce.max(e);
                } else {
                    curr.push((cs, ce));
                    (cs, ce) = (s, e);
                }
            }
            curr.push((cs, ce));
        }
    }

    curr.iter().map(|(s, e)| e - s + 1).sum()
}

aoc::main!();
