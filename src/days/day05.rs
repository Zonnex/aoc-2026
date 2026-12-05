/// --- Day 5: Rhythmic Factory ---
/// 
/// [A]: When pressed, appends A to the displayed value.
/// [*A]: When pressed, multiplies the displayed value by A
/// [/A]: When pressed, divides the displayed value by A, rounded down.
/// [A->B]: When pressed, replaces all instances of A in the displayed value with B.
/// [oct]: When pressed, replaces the displayed value with the digits of its octal representation.
/// [bksp]: When pressed, removes the rightmost digit of the displayed value.
/// 
/// 

use std::collections::HashSet;

#[derive(Copy, Clone)]
enum Buttons {
    Append(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8),
    Backspace,
    Oct,
}

impl Buttons {
    fn parse(s: &str) -> Option<Self> {
        Some(match s.as_bytes() {
            [b'o', ..]      => Self::Oct,
            [b'b', ..]      => Self::Backspace,
            [b'/', a]       => Self::Div(a - b'0'),
            [b'*', a]       => Self::Mul(a - b'0'),
            [a, b'-', _, b] => Self::Replace(a - b'0', b - b'0'),
            [a]             => Self::Append(a - b'0'),
            _ => unreachable!("Invalid button string: {}", s)
        })
    }

    fn apply(self, v: u64) -> u64 {
        match self {
            Self::Append(a)     => v * 10 + a as u64,
            Self::Mul(a)        => v * a as u64,
            Self::Div(a)        => v / a as u64,
            Self::Backspace     => v / 10,
            Self::Oct           => format!("{v:o}").parse().unwrap(),
            Self::Replace(a, b) => v.to_string().replace(&a.to_string(), &b.to_string()).parse().unwrap(),
        }
    }
}

pub fn solve(input: &str) -> (u64, u64) {
    let buttons = input
        .replace("[", "")
        .replace("]", "")
        .split_ascii_whitespace()
        .filter_map(Buttons::parse)
        .collect::<Vec<_>>();

    let p1 = p1(&buttons);
    let p2 = p2(&buttons);

    (p1, p2)
}

fn p1(buttons: &[Buttons]) -> u64 {
    let mut reached = HashSet::from([0]);
    let mut iteration = vec![0];

    for _ in 0..3 {
        iteration = iteration
            .iter()
            .flat_map(|&v| buttons
                .iter()
                .map(move |ins| ins.apply(v))
            )
            .filter(|&v| reached.insert(v))
            .collect();
    }

    reached.iter().sum()
}

fn p2(buttons: &[Buttons]) -> u64 {
    let mut reached = HashSet::from([0]);
    let mut iteration = vec![0];

    while !iteration.is_empty() {
        iteration = iteration
            .iter()
            .flat_map(|&v| buttons
                .iter()
                .map(move |ins| ins.apply(v))
            )
            .filter(|&v| v <= 9999 && reached.insert(v))
            .collect();
    }

    reached.iter().sum()
}

#[cfg(test)]
mod tests {
    const EXAMPLE: &str = include_str!("../../input/day05/example.txt");

    #[test]
    fn example() {
        assert_eq!(super::solve(EXAMPLE), (4268, 35332647));
    }
}
