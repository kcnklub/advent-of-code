use std::fs;

pub mod days;
pub mod utils;

pub use days::DAYS;
pub use utils::*;

pub type Solver = fn(&str) -> String;

pub struct Day {
    pub number: u32,
    pub part1: Solver,
    pub part2: Solver,
}

pub fn input(day: u32) -> String {
    let path = format!("resources/aoc2026/inputs/day{day:02}.txt");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

pub fn find(day: u32) -> Option<&'static Day> {
    DAYS.iter().find(|d| d.number == day)
}
