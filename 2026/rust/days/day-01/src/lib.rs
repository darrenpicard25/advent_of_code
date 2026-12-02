use std::collections::HashMap;

use common::AocResult;

pub const INPUT: &str = include_str!("../data/input.txt");

fn parse(input: &str) -> impl Iterator<Item = usize> {
    input.lines().filter_map(|line| line.parse().ok())
}

pub fn part1(input: &str) -> AocResult<usize> {
    let mut map = HashMap::new();

    for value in parse(input) {
        *map.entry(value).or_insert(0) += 1;
    }

    let mut frequency_vec: Vec<(usize, usize)> = map.into_iter().collect();

    let (top_three, _, _) =
        frequency_vec.select_nth_unstable_by(3, |a, b| b.1.cmp(&a.1));

    Ok(top_three[0].0 * top_three[1].0 * top_three[2].0)
}

pub fn part2(input: &str) -> AocResult<usize> {
    
    let mut map = HashMap::new();

    for value in parse(input) {
        *map.entry(value).or_insert(0) += 1;
    }

    let mut frequency_vec: Vec<(usize, usize)> = map.into_iter().collect();

    let (top_three, _, _) =
        frequency_vec.select_nth_unstable_by(3, |a, b| a.1.cmp(&b.1));

    Ok(top_three[0].0 * top_three[1].0 * top_three[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../data/sample.txt");

    #[test]
    fn test_part1() -> AocResult<()> {
        assert_eq!(part1(EXAMPLE)?, 186276);
        Ok(())
    }

    #[test]
    fn test_part2() -> AocResult<()> {
        assert_eq!(part2(EXAMPLE)?, 193050);
        Ok(())
    }
}
