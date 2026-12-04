# Advent of Code 2026

Rust solutions for Advent of Code 2026. Run any day, or several days, and see how long each one takes.

## Run

```sh
cargo run --release          # all days
cargo run --release 1 3      # only day 1 and day 3
```

The input is read from `input/dayNN/input.txt` before the timer starts, so the time shown covers solving only. A day without an input file is skipped.

## Test

```sh
cargo test           # all examples
cargo test day01     # one day
```

Examples live next to the input in `input/dayNN/`. Use `example.txt`, or `example1.txt`, `example2.txt`, ... when a day has several, with one test per example:

```rust
const EXAMPLE1: &str = include_str!("../../input/day05/example1.txt");
```

## Add a day

```sh
just new 4
```

This creates `src/days/dayNN.rs` with a `solve` stub and an ignored example test, creates `input/dayNN/example.txt`, and adds the day to the `days!` list in `src/main.rs`. Then paste the example into `example.txt`, save your puzzle input as `input/dayNN/input.txt`, and fill in `solve`. It returns `(A, B)`, where `A` and `B` can be any `Display` types.

Other recipes: `just run [days]` and `just test [filter]`.

Puzzle inputs must not be committed. `.gitignore` excludes `input/*/input.txt`.

## Helpers

`src/util` has `Grid`, `Point`, `FastMap`/`FastSet` (Fx hash) and `MinHeap`, used as `crate::util::grid::Grid` and so on.

## Layout

```
input/
  day01/
    input.txt      # your puzzle input, gitignored
    example.txt    # committed
src/
  main.rs          # days! list, runner, timing
  days/day01.rs    # pub fn solve(input: &str) -> (A, B)
  util/            # helpers
```
