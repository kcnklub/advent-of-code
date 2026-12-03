use std::{array::repeat, collections::HashMap};

pub fn part1(input: &str) -> String {
    let locations = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut i = 0;
    let mut distance = 0;
    for m in input.chars().filter(|m| locations.contains(m)) {
        println!("current: {} {i} moving toward {m}", locations[i]);
        // avoid staying in 1 spot
        if m == locations[i] {
            i = (i + 1) % 6;
            distance = distance + 1;
        }
        while m != locations[i] {
            i = (i + 1) % 6;
            distance = distance + 1;
        }
    }

    distance.to_string()
}

pub fn part2(input: &str) -> String {
    let locations = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut table = HashMap::new();
    input
        .chars()
        .filter(|m| locations.contains(m))
        .for_each(|i| {
            let entry = table.entry(i).or_insert(0);
            *entry += 1;
        });

    let mut distance = 0;
    for i in locations {
        let repeats = table.get(&i);
        if let Some(repeats) = repeats {
            distance = distance + ((repeats - 1) * 6);
            distance += 5;
        }
    }

    distance.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r"";

    const EXAMPLE_1: &str = r"roygbv";
    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), "11");
    }

    const EXAMPLE_2: &str = r"vbgyor";
    #[test]
    fn part2_example() {
        assert_eq!(part1(EXAMPLE_2), "30");
    }
}
