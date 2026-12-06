pub fn solve(input: &str) -> (usize, usize) {
    let _ = input;
    (0, 0)
}

#[cfg(test)]
mod tests {
    const EXAMPLE: &str = include_str!("../../input/day12/example.txt");

    #[test]
    #[ignore = "not solved yet"]
    fn example() {
        assert_eq!(super::solve(EXAMPLE), (0, 0));
    }
}
