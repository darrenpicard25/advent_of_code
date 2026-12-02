use crate::{error::AocResult, Operator};

pub fn process(input: &str) -> AocResult<String> {
    let mut lines = input.lines().collect::<Vec<&str>>();

    let operation_line = lines.pop().unwrap();

    let mut operations = operation_line
        .char_indices()
        .filter_map(|(index, char)| {
            if char == '+' || char == '*' {
                Some((index, Operator::from(char)))
            } else {
                None
            }
        })
        .peekable();

    let mut total = 0;

    while let Some((index, operator)) = operations.next() {
        let next_operator = operations.peek();

        let data = lines
            .iter()
            .map(|line| {
                &line[index
                    ..next_operator
                        .map(|(index, _)| *index - 1)
                        .unwrap_or(line.len())]
            })
            .collect::<Vec<&str>>();

        let length = data[0].len();

        let numbers = (0..length)
            .filter_map(|index| {
                let string_num = data
                    .iter()
                    .filter_map(|line| line.chars().nth(index))
                    .collect::<String>();
                if string_num.is_empty() {
                    None
                } else {
                    Some(
                        string_num
                            .trim()
                            .parse::<usize>()
                            .inspect_err(|error| {
                                eprintln!("{string_num} - Error parsing number: {error}");
                            })
                            .unwrap(),
                    )
                }
            })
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
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("3263827", process(file)?);
        Ok(())
    }
}
