use crate::aoc2026::utils;

pub fn part1(input: &str) -> String {
    let input_file = utils::read_input(input);

    "Still working on it".to_string()
}

pub fn part2(_input: &str) -> String {
    "unsolved".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r"";

    #[test]
    #[ignore]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "unsolved");
    }

    #[test]
    #[ignore]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "unsolved");
    }
}
