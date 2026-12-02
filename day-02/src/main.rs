fn parse_input(input: &str) -> impl Iterator<Item=usize> {
    input.trim().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    })
}

fn part_1(input: String) -> usize {
    let mut q = 0;
    let mut r = 0;

    for n in parse_input(&input) {
        if r >= n {
            q += 1;
        }
        r = n;
    }

    q * 6 + r
}

fn part_2(input: String) -> usize {
    let mut k = [0; 6];
    for n in parse_input(&input) {
        k[n] += 1;
    }

    let mut c = 6;
    let mut d = k[0] * 6;
    for r in (1..6).rev() {
        if k[r] > 0 {
            d += k[r] * 6 - (c - r);
            c = r;
        }
    }

    d
}

aoc::main!();
