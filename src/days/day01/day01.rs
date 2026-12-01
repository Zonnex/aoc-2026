use std::collections::HashMap;

use crate::Puzzle;

pub struct Day01 {
    input: &'static str,
}

impl Default for Day01 {
    fn default() -> Self {
        Day01 { 
            input: include_str!("./_input.txt"),
        }
    }
}

fn p1(input: &[(usize, usize)]) -> usize {
    input.iter()
        .rev()
        .take(3)
        .map(|(id, _count)| id)
        .product()
}

fn p2(input: &[(usize, usize)]) -> usize {
    input.iter()
        .take(3)
        .map(|(id, _count)| id)
        .product()
}

impl Puzzle for Day01 {
    type Part1 = usize;
    type Part2 = usize;

    fn solve(self) -> (Self::Part1, Self::Part2) {
        let ids = self.input
            .lines()
            .map(str::parse::<usize>)
            .map(Result::unwrap);

        let mut m: HashMap<usize, usize> = HashMap::new();
        for x in ids {
            *m.entry(x).or_default() += 1;
        }

        let mut pairs = m.into_iter().collect::<Vec<_>>();
        pairs.sort_unstable_by_key(|&(_, count)| count);

        let p1 = p1(&pairs);
        let p2 = p2(&pairs);

        (p1, p2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_INPUT: &str = include_str!("./_test.txt");

    #[test]
    fn test_name() {
        let puzzle = Day01 { input: TEST_INPUT };
        let (part1, part2) = puzzle.solve();
        assert_eq!(part1, 186276);
        assert_eq!(part2, 193050);
    }
}