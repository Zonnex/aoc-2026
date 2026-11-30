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

impl Puzzle for Day01 {
    type Part1 = u64;
    type Part2 = u64;

    fn solve(self) -> (Self::Part1, Self::Part2) {
        (0, 0)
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
        assert_eq!(part1, 0);
        assert_eq!(part2, 0);
    }
}