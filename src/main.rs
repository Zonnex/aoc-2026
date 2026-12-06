mod util;

use std::env;
use std::fmt::Display;
use std::fs;
use std::time::Instant;

/// Registers the days: declares `mod days { pub mod dayNN; }`, the list of all days,
/// and the dispatch from day number to that day's `solve`.
macro_rules! days {
    ($($n:literal => $m:ident),* $(,)?) => {
        mod days { $(pub mod $m;)* }

        const ALL: &[u8] = &[$($n),*];

        fn dispatch(day: u8) -> Option<f64> {
            match day {
                $($n => run(day, days::$m::solve),)*
                _ => panic!("Day {day} is not implemented"),
            }
        }
    };
}

days! {
    1 => day01,
    2 => day02,
    3 => day03,
    4 => day04,
    5 => day05,
    6 => day06,
    7 => day07,
    8 => day08,
    9 => day09,
    10 => day10,
    11 => day11,
    12 => day12,
}

/// Reads the input before starting the clock, so only `solve` is timed.
/// Returns the elapsed time in ms, or `None` when the input file is missing.
fn run<A: Display, B: Display>(day: u8, solve: fn(&str) -> (A, B)) -> Option<f64> {
    let path = format!("input/day{day:02}/input.txt");
    let Ok(input) = fs::read_to_string(&path) else {
        println!("\n=== Day {day:02} ===\n  · Skipped: missing {path}");
        return None;
    };

    let time = Instant::now();
    let (p1, p2) = solve(&input);
    let elapsed_ms = time.elapsed().as_secs_f64() * 1000.0;

    println!("\n=== Day {day:02} ===");
    println!("  · Part 1: {p1}");
    println!("  · Part 2: {p2}");
    println!("  · Elapsed: {elapsed_ms:.4} ms");

    Some(elapsed_ms)
}

fn main() {
    let days: Vec<u8> = match env::args().skip(1).collect::<Vec<_>>() {
        args if args.is_empty() => ALL.to_vec(),
        args => args
            .iter()
            .map(|x| x.parse().unwrap_or_else(|_| panic!("Not a valid day: {x}")))
            .collect(),
    };

    let runtime = days.into_iter().filter_map(dispatch).fold(0.0, |acc, ms| acc + ms);

    println!("\nTotal runtime: {runtime:.4} ms");
}
