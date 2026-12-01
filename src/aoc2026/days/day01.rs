use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let mut table = HashMap::new();
    input
        .split('\n')
        .into_iter()
        .filter(|i| !i.is_empty())
        .map(|i| i.parse::<i32>().unwrap())
        .for_each(|i| {
            let entry = table.entry(i).or_insert(0);
            *entry += 1;
        });

    let mut entries: Vec<_> = table.iter().collect();

    entries.sort_by_key(|entry| entry.1);

    // make sure to reverse so that you have the order descending
    entries.reverse();

    let a = entries.get(0).unwrap().0;
    let b = entries.get(1).unwrap().0;
    let c = entries.get(2).unwrap().0;

    println!("{:?}", a * b * c);

    "Still working on it".to_string()
}

pub fn part2(input: &str) -> String {
    let mut table = HashMap::new();
    input
        .split('\n')
        .into_iter()
        .filter(|i| !i.is_empty())
        .map(|i| i.parse::<i32>().unwrap())
        .for_each(|i| {
            let entry = table.entry(i).or_insert(0);
            *entry += 1;
        });

    let mut entries: Vec<_> = table.iter().collect();

    entries.sort_by_key(|entry| entry.1);

    let a = entries.get(0).unwrap().0;
    let b = entries.get(1).unwrap().0;
    let c = entries.get(2).unwrap().0;

    println!("{:?}", a * b * c);

    "Still working on it".to_string()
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
