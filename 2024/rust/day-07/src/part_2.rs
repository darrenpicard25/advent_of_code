use crate::{error::AocResult, parse_input, process_with_operants};

pub fn process(input: &str) -> AocResult<String> {
    let input = parse_input(input);

    let operators = [usize::wrapping_add, usize::wrapping_mul, string_combine];

    Ok(process_with_operants(input, &operators).to_string())
}

fn string_combine(a: usize, b: usize) -> usize {
    format!("{}{}", a, b).parse().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("11387", process(file)?);
        Ok(())
    }
}
