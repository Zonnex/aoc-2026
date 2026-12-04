/// --- Day 3: Foggy Forest ---
/// Count the squares in a grid of trees (#) and ground (.) whose four corners are all trees.
/// A square is identified by its top-left corner and side length d, so each one is counted once.

fn is_tree(grid: &[&[u8]], x: usize, y: usize) -> bool {
    grid.get(y).and_then(|row| row.get(x)) == Some(&b'#')
}

fn is_square(grid: &[&[u8]], x: usize, y: usize, d: usize) -> bool {
    is_tree(grid, x, y) &&
    is_tree(grid, x + d, y) &&
    is_tree(grid, x, y + d) &&
    is_tree(grid, x + d, y + d)
}

fn check_row(grid: &Vec<&[u8]>, y: usize, row: &&[u8], x: usize) -> usize {
    (1..row.len() - x)
        .filter(|&d| is_square(grid, x, y, d))
        .count()
}

pub fn solve(input: &str) -> (usize, usize) {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    let mut squares = 0;
    for (y, row) in grid.iter().enumerate() {
        for x in 0..row.len() {
            squares += check_row(&grid, y, row, x);
        }
    }

    (squares, 0)
}

#[cfg(test)]
mod tests {
    const EXAMPLE1: &str = include_str!("../../input/day03/example1.txt");
    const EXAMPLE2: &str = include_str!("../../input/day03/example2.txt");

    #[test]
    fn example() {
        assert_eq!(super::solve(EXAMPLE1), (5, 0));
        assert_eq!(super::solve(EXAMPLE2), (30, 0));
    }
}
