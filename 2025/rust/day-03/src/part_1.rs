use std::cmp::Ordering;

use crate::error::AocResult;

pub fn process(input: &str) -> AocResult<String> {
    let answer: usize = input
        .lines()
        .map(|line| {
            let (max_index, max_value) = line[..line.len() - 1].chars().enumerate().fold(
                (0, line.chars().nth(0).unwrap()),
                |acc, item| match item.1.cmp(&acc.1) {
                    Ordering::Greater => item,
                    Ordering::Less => acc,
                    Ordering::Equal => acc,
                },
            );
            let next_max = line[(max_index + 1)..].chars().fold(
                line.chars().nth(max_index + 1).unwrap(),
                |acc, char| match char.cmp(&acc) {
                    Ordering::Greater => char,
                    Ordering::Less => acc,
                    Ordering::Equal => acc,
                },
            );

            format!("{max_value}{next_max}").parse::<usize>().unwrap()
        })
        .sum();

    Ok(answer.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("357", process(file)?);
        Ok(())
    }
}
