use crate::{error::AocResult, parse_input};

pub fn process(input: &str) -> AocResult<String> {
    let (ranges, nums) = parse_input(input)?;

    Ok(nums
        .into_iter()
        .filter(|num| ranges.iter().any(|range| range.contains(num)))
        .count()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("3", process(file)?);
        Ok(())
    }
}
