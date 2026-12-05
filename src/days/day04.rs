pub fn solve(input: &str) -> (usize, usize) {
    let _ = input;
    (0, 0)
}

fn shortest_sequence(input: &str) -> String {
    "".to_string()
}

#[cfg(test)]
mod tests {
    const EXAMPLE: &str = include_str!("../../input/day04/example.txt");

    #[test]
    fn example() {
        assert_eq!(super::solve(EXAMPLE), (16, 0));
    }

    #[test]
    fn test_shortest_sequence() {
        let test = |input, expected| assert_eq!(super::shortest_sequence(input), expected);
        
        test("rgbrgbrgbr", "rgb");
        test("?rv", "vr");
        test("?o??v???y", "ovyvo");
        test("??bg?v??", "bvbg");
        test("??b?????", "b");
        test("???", "r");
    }
}
