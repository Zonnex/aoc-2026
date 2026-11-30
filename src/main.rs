mod days;
mod util;

use std::env;
use std::fmt::Display;
use std::time::Instant;

pub trait Puzzle {
    type Part1: Display;
    type Part2: Display;

    fn solve(self) -> (Self::Part1, Self::Part2);
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    if args.len() < 2 {
        panic!("Please provide the day(s) to run as a command-line argument.");
    }

    let days: Vec<u8> = args[1..].iter()
        .map(|x| x.parse().unwrap_or_else(|v| panic!("Not a valid day: {}", v)))
        .collect();

    let mut runtime = 0.0;

    for day in days {
        let puzzle = days::get_puzzle(day);
        let time = Instant::now();

        let (p1, p2) = puzzle.solve();

        let elapsed_ms = time.elapsed().as_nanos() as f64 / 1_000_000.0;
        
        println!("\n=== Day {:02} ===", day);
        println!("  · Part 1: {}", p1);
        println!("  · Part 2: {}", p2);
        println!("  · Elapsed: {:.4} ms", elapsed_ms);

        runtime += elapsed_ms;
    }

    println!("Total runtime: {:.4} ms", runtime);
}