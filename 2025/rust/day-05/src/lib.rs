use std::ops::RangeInclusive;

use crate::error::{AocError, AocResult};

pub mod error;

pub mod part_1;
pub mod part_2;

pub fn parse_input(input: &str) -> AocResult<(Vec<RangeInclusive<usize>>, Vec<usize>)> {
    let (range_str, num_str) = input.split_once("\n\n").ok_or(AocError::IoError)?;

    let ranges = range_str
        .lines()
        .map(|line| {
            let (start, end) = line.split_once("-").ok_or(AocError::IoError)?;

            let start = start.parse::<usize>().map_err(|_| AocError::IoError)?;
            let end = end.parse::<usize>().map_err(|_| AocError::IoError)?;

            Ok(start..=end)
        })
        .collect::<AocResult<Vec<RangeInclusive<usize>>>>()?;

    let nums = num_str
        .lines()
        .map(|line| line.parse::<usize>().map_err(|_| AocError::IoError))
        .collect::<Result<Vec<usize>, AocError>>()?;

    Ok((ranges, nums))
}
