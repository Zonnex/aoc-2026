use std::collections::HashMap;

pub fn solve(input: &str) -> (usize, usize) {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for id in input.lines().map(|line| line.parse::<usize>().unwrap()) {
        *counts.entry(id).or_default() += 1;
    }

    let mut pairs = counts.into_iter().collect::<Vec<_>>();
    pairs.sort_unstable_by_key(|&(_, count)| count);

    (p1(&pairs), p2(&pairs))
}

fn p1(pairs: &[(usize, usize)]) -> usize {
    pairs.iter().rev().take(3).map(|(id, _count)| id).product()
}

fn p2(pairs: &[(usize, usize)]) -> usize {
    pairs.iter().take(3).map(|(id, _count)| id).product()
}

#[cfg(test)]
mod tests {
    const EXAMPLE: &str = include_str!("../../input/day01/example.txt");

    #[test]
    fn example() {
        assert_eq!(super::solve(EXAMPLE), (186276, 193050));
    }
}
