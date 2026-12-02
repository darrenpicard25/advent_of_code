use crate::{error::AocResult, Operator};

pub fn process(input: &str) -> AocResult<String> {
    let mut data = input
        .lines()
        .map(|line| {
            line.split_ascii_whitespace()
                .map(|item| item.trim())
                .collect::<Vec<&str>>()
        })
        .collect::<Vec<Vec<&str>>>();

    let operators = data
        .pop()
        .unwrap()
        .into_iter()
        .map(|item| Operator::from(item))
        .collect::<Vec<Operator>>();

    let mut total = 0;
    for (index, operator) in operators.into_iter().enumerate() {
        let numbers = data
            .iter()
            .map(|item| item[index].parse::<usize>().unwrap())
            .collect::<Vec<usize>>();

        match operator {
            Operator::Add => total += numbers.iter().sum::<usize>(),
            Operator::Multiply => total += numbers.iter().product::<usize>(),
        }
    }

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("4277556", process(file)?);
        Ok(())
    }
}
