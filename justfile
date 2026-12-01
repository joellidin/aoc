set shell := ["sh", "-cu"]

create-year YEAR:
    #!/usr/bin/env bash
    set -euo pipefail
    CRATE="aoc{{YEAR}}"
    if [[ ! "{{YEAR}}" =~ ^[0-9][0-9]$ ]]; then
        echo "error: YEAR must be two digits, e.g. 'just create-year 26'" >&2
        exit 1
    fi
    if [ -e "$CRATE" ]; then
        echo "error: $CRATE already exists" >&2
        exit 1
    fi
    mkdir -p "$CRATE/src"
    {
        echo "[package]"
        echo "name = \"$CRATE\""
        echo "version = \"0.1.0\""
        echo "edition = \"2024\""
        echo ""
        echo "[dependencies]"
        echo "aoc-main = { version = \"0.5.0\", features = [\"bench\"] }"
        echo "aoc_utils = { path = \"../aoc_utils\" }"
    } > "$CRATE/Cargo.toml"
    # create-day adds each day's entry before the last line, so end on '}'
    {
        echo "#![recursion_limit = \"256\"]"
        echo ""
        echo "aoc_main::main! {"
        echo "    year 20{{YEAR}};"
        echo "}"
    } > "$CRATE/src/main.rs"
    sed -i "s/^members = \[/members = [\"$CRATE\", /" Cargo.toml
    if ! grep -q "\"$CRATE\"" Cargo.toml; then
        echo "error: could not add $CRATE to the workspace members in Cargo.toml" >&2
        exit 1
    fi
    echo "Created $CRATE and added it to the workspace."
    echo "aoc-main needs at least one day to compile: run 'just create-day {{YEAR}} 1' after the unlock."

create-day YEAR DAY:
    #!/usr/bin/env bash
    set -euo pipefail
    FILENAME="aoc{{YEAR}}/src/day{{DAY}}.rs"
    MAINFILE="aoc{{YEAR}}/src/main.rs"
    if [ ! -f "$MAINFILE" ]; then
        echo "error: $MAINFILE not found, run 'just create-year {{YEAR}}' first" >&2
        exit 1
    fi
    echo "Creating Rust file for year {{YEAR}}, day {{DAY}} at $FILENAME"
    
    if [ ! -f $FILENAME ]; then
        mkdir -p aoc{{YEAR}}/src
        {
            echo "use aoc_utils::prelude::*;"
            echo ""
            echo "pub fn generator(input: &str) -> Vec<Vec2<i32>> {"
            echo "    input"
            echo "        .lines()"
            echo "        .map(|line| {"
            echo "            let &[x, y, ..] = extract_integers::<i32>(line).as_slice() else {"
            echo "                panic!(\"Could not parse integers\")"
            echo "            };"
            echo "            (x, y).into()"
            echo "        })"
            echo "        .collect()"
            echo "}"
            echo ""
            echo "pub fn part_1(input: &[Vec2<i32>]) -> u32 {"
            echo "    todo!();"
            echo "}"
            echo ""
            echo "pub fn part_2(input: &[Vec2<i32>]) -> u32 {"
            echo "    todo!();"
            echo "}"
            echo ""
            echo "#[cfg(test)]"
            echo "mod tests {"
            echo "    use super::*;"
            echo ""
            echo "    const INPUT: &str = r#\""
            echo "\"#;"
            echo ""
            echo "    #[test]"
            echo "    fn part_1_test() {"
            echo "        let generator_output = generator(INPUT);"
            echo "        let result = part_1(&generator_output);"
            echo "        assert_eq!(result, 7);"
            echo "    }"
            echo ""
            echo "    #[test]"
            echo "    fn part_2_test() {"
            echo "        let generator_output = generator(INPUT);"
            echo "        let result = part_2(&generator_output);"
            echo "        assert_eq!(result, 5);"
            echo "    }"
            echo "}"

        } > $FILENAME
        echo "Created $FILENAME"

        # Insert 'mod dayXX;' after the last 'mod day' line, or before the
        # macro (plus a blank line) for the year's first day
        TMPFILE="$(mktemp)"
        trap 'rm -f "$TMPFILE"' EXIT
        awk -v mod="mod day{{DAY}};" '
            { lines[NR] = $0 }
            /^mod day[0-9]+;$/ { last = NR }
            /^aoc_main::main!/ && !macro { macro = NR }
            END {
                if (!last && !macro) exit 1
                for (i = 1; i <= NR; i++) {
                    if (!last && i == macro) { print mod; print "" }
                    print lines[i]
                    if (i == last) print mod
                }
            }' "$MAINFILE" > "$TMPFILE" || {
            echo "error: no 'mod dayN;' line or 'aoc_main::main!' in $MAINFILE" >&2
            exit 1
        }
        cat "$TMPFILE" > "$MAINFILE"

    
        # Insert 'dayXX : generator => part_1, part_2;' before the last line of the macro in main.rs
        sed -i '$i \ \ \ \ day{{DAY}} : generator => part_1, part_2;' $MAINFILE
    
        echo "Updated $MAINFILE with day {{DAY}}."
    else
        echo "$FILENAME already exists."
    fi
