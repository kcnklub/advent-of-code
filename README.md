# Advent of Code

Rust solutions. The 2026 solutions live in `src/aoc2026/days/`, run by the `aoc2026` binary.

## Add a day

Run `just day 1` on December 1, then `just day 2` the next day, and so on. The recipe creates `src/aoc2026/days/day01.rs` from the template, creates an empty `resources/aoc2026/inputs/day01.txt`, and regenerates the day registry. It takes `1` or `01`, and rejects anything outside 1 to 25. It leaves an existing file alone and prints which files it kept, so you can rerun it on a day you have already started.

Save the puzzle input to `resources/aoc2026/inputs/day01.txt`, then fill in `part1` and `part2`. Each takes the whole input as a `&str` and returns the answer as a `String`.

The day file ships two ignored tests. To use one, paste the puzzle's example into `EXAMPLE`, set the expected answer, and remove the `#[ignore]` line.

The template is `templates/day.rs`. Edit it to change what every new day starts from. It is not a registered day, so your solutions never seed each other.

`src/aoc2026/days.rs` lists the registered days, and `just sync` generates it from the `day*.rs` files on disk. Do not edit it by hand. If you add or delete a day file without `just day`, run `just sync`.

## Run

| Command | What it runs |
| --- | --- |
| `just run` | The highest-numbered registered day. |
| `just run 7` | Day 7. |
| `just run all` | Every registered day, in order. |
| `just test` | Every day's tests. Add `--ignored` to include the ignored ones. |
| `just` | The list of recipes. |

A day whose input file is missing panics with the path it looked for. With no days registered, `just run` prints `no days registered` and exits non-zero.
