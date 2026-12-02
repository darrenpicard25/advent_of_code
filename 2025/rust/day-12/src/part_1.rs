use crate::{error::AocResult, parse_input};

pub fn process(input: &str) -> AocResult<String> {
    let regions = parse_input(input);

    Ok(regions
        .into_iter()
        .filter(|region| {
            let region_area = region.size.0 * region.size.1;

            let present_area = region
                .presents
                .iter()
                .map(|present| {
                    present
                        .map
                        .iter()
                        .fold(0, |acc, row| acc + row.iter().filter(|&&cell| cell).count())
                })
                .sum::<usize>();

            present_area <= region_area
        })
        .count()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("2", process(file)?);
        Ok(())
    }
}
