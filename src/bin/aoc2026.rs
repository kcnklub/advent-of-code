use advent_of_code::aoc2026::{self, Day};
use colored::Colorize;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        None => match aoc2026::DAYS.iter().max_by_key(|d| d.number) {
            Some(day) => run(day),
            None => fail("no days registered"),
        },
        Some("all") => aoc2026::DAYS.iter().for_each(run),
        Some(arg) => match arg.parse().ok().and_then(aoc2026::find) {
            Some(day) => run(day),
            None => fail(&format!("unknown day {arg}")),
        },
    }
}

fn run(day: &Day) {
    let input = aoc2026::input(day.number);
    println!("{}", format!("day {:02}", day.number).bold());
    println!("  part 1: {}", (day.part1)(&input).green());
    println!("  part 2: {}", (day.part2)(&input).green());
}

fn fail(reason: &str) {
    eprintln!("{reason}");
    eprintln!("usage: aoc2026 [<day> | all]");
    std::process::exit(1);
}
