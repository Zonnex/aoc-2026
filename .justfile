set positional-arguments

# List recipes
default:
    @just --list

# Generate the boilerplate for a day
new day:
    #!/usr/bin/env bash
    set -euo pipefail
    n=$((10#{{day}}))
    dd=$(printf '%02d' "$n")
    file="src/days/day$dd.rs"

    if [[ -e "$file" ]]; then
        echo "$file already exists" >&2
        exit 1
    fi

    mkdir -p "input/day$dd"
    touch "input/day$dd/example.txt"
    touch "input/day$dd/input.txt"

    cat > "$file" <<EOF
    pub fn solve(input: &str) -> (usize, usize) {
        let _ = input;
        (0, 0)
    }

    #[cfg(test)]
    mod tests {
        const EXAMPLE: &str = include_str!("../../input/day$dd/example.txt");

        #[test]
        #[ignore = "not solved yet"]
        fn example() {
            assert_eq!(super::solve(EXAMPLE), (0, 0));
        }
    }
    EOF

    # Register the day as the last entry in the `days!` list in src/main.rs.
    awk -v entry="    $n => day$dd," '
        /^days! \{/ { inside = 1 }
        inside && /^\}/ { print entry; inside = 0 }
        { print }
    ' src/main.rs > src/main.rs.tmp && mv src/main.rs.tmp src/main.rs

    echo "Created $file and input/day$dd/, registered day $n in src/main.rs"
    echo "Paste the example into input/day$dd/example.txt and your input into input/day$dd/input.txt"

# Run days in release mode (all days when none are given)
run *days:
    @cargo run --release -- "$@"

# Run tests, optionally filtered (e.g. `just test day04`)
test filter="":
    @cargo test {{filter}}
