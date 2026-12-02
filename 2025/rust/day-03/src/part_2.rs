use std::cmp::Ordering;

use crate::error::AocResult;

const MAX_LENGTH: usize = 12;

pub fn process(input: &str) -> AocResult<String> {
    let answer: usize = input
        .lines()
        .inspect(|line| println!("Line: {line}"))
        .map(|line| {
            let mut value = Vec::with_capacity(MAX_LENGTH);
            let mut start_index = 0;

            for _ in 0..MAX_LENGTH {
                let range = &line[start_index..=line.len() - MAX_LENGTH + value.len()];
                let (max_index, max_value) = range.chars().enumerate().fold(
                    (0, range.chars().nth(0).unwrap()),
                    |acc, item| match item.1.cmp(&acc.1) {
                        Ordering::Greater => item,
                        Ordering::Less => acc,
                        Ordering::Equal => acc,
                    },
                );

                value.push(max_value);
                start_index += max_index + 1;
            }

            value
                .into_iter()
                .collect::<String>()
                .parse::<usize>()
                .unwrap()
        })
        // .inspect(|value| println!("Value: {value}"))
        .sum();

    Ok(answer.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("3121910778619", process(file)?);
        Ok(())
    }

    #[test]
    fn test_edge_case() -> AocResult<()> {
        assert_eq!("434234234278", process("234234234234278")?);
        Ok(())
    }
}
