use crate::error::AocResult;

struct ClawMachine {
    button_a: (i32, i32),
    button_b: (i32, i32),
    prize: (i32, i32),
}

pub fn process(input: &str) -> AocResult<String> {
    let sections = input.split("\n\n").map(| section| {
        section.lines()
    })

    todo!("day-13 - part 1");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("", process(file)?);
        Ok(())
    }
}
