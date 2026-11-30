mod day01;
pub use day01::*;

use crate::Puzzle;

pub fn get_puzzle(day: u8) -> impl Puzzle {
    match day {
         1 => Day01::default(),
         _ => unimplemented!(),
    }
}