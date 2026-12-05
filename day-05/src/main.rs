use std::collections::HashSet;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy)]
enum Button {
    Cat(u8),
    Mul(u8),
    Div(u8),
    Rep(u8, u8),
    Oct,
}

fn parse_button(button: &str) -> Button {
    match button.as_bytes() {
        [b'[', a, b']'] => Button::Cat(a - b'0'),
        [b'[', b'*', a, b']'] => Button::Mul(a - b'0'),
        [b'[', b'/', a, b']'] => Button::Div(a - b'0'),
        [b'[', a, b'-', b'>', b, b']'] => Button::Rep(a - b'0', b - b'0'),
        b"[oct]" => Button::Oct,
        b"[bksp]" => Button::Div(10),
        _ => panic!("Unknown button {}", button),
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    input.split_ascii_whitespace().map(parse_button).collect()
}

fn apply_button(button: Button, mut n: u32) -> u32 {
    match button {
        Button::Cat(a) => n * 10 + a as u32,
        Button::Mul(a) => n * a as u32,
        Button::Div(a) => n / a as u32,
        Button::Rep(a, b) => {
            let mut m = 0;
            let mut p = 1;

            if n == 0 && a == 0 {
                m = b as u32;
            }

            while n > 0 {
                let mut d = n % 10;
                if d == a as u32 {
                    d = b as u32;
                }

                m += d * p;
                p *= 10;
                n /= 10;
            }

            m
        }
        Button::Oct => {
            let mut m = 0;
            let mut p = 1;

            while n > 0 {
                m += n % 8 * p;
                p *= 10;
                n /= 8;
            }

            m
        }
    }
}

fn unique_values(buttons: &[Button], max_n: u32, max_k: u32) -> HashSet<u32> {
    let mut values = HashSet::from([0]);
    let mut queue = VecDeque::from([(0, 0)]);

    while let Some((n, k)) = queue.pop_front() {
        if k >= max_k {
            break;
        }

        for &button in buttons {
            let n = apply_button(button, n);
            if n <= max_n && values.insert(n) {
                queue.push_back((n, k + 1));
            }
        }
    }

    values
}

fn part_1(input: String) -> u32 {
    let buttons = parse_input(&input);
    unique_values(&buttons, u32::MAX, 3).iter().sum()
}

fn part_2(input: String) -> u32 {
    let buttons = parse_input(&input);
    unique_values(&buttons, 9999, u32::MAX).iter().sum()
}

aoc::main!();
