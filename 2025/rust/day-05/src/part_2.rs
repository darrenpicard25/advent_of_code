use std::ops::RangeInclusive;

use crate::{error::AocResult, parse_input};

pub fn process(input: &str) -> AocResult<String> {
    let (mut ranges, _) = parse_input(input)?;

    ranges.sort_by_key(|range| *range.start());

    let mut something: Vec<RangeInclusive<usize>> = Vec::new();

    for range in ranges {
        let existing_range_in_vec = something
            .iter()
            .enumerate()
            .find(|(_, r)| r.contains(range.start()));

        let Some(existing_range) = existing_range_in_vec else {
            something.push(range);
            continue;
        };

        let (index, existing_range) = existing_range;

        let new_range =
            *existing_range.start()..=std::cmp::max(*existing_range.end(), *range.end());

        something[index] = new_range;
    }

    Ok(something
        .into_iter()
        .map(|r| r.end() - r.start() + 1)
        .sum::<usize>()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("14", process(file)?);
        Ok(())
    }
}
