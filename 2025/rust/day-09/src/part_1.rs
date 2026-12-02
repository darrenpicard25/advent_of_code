use itertools::Itertools;

use crate::{error::AocResult, Coordinate};

pub fn process(input: &str) -> AocResult<String> {
    Ok(input
        .lines()
        .map(|line| Coordinate::from(line))
        // .inspect(|coordinate| println!("Coordinate: {coordinate:?}"))
        .combinations(2)
        .map(|combination| match combination.into_iter().minmax() {
            itertools::MinMaxResult::NoElements => unreachable!(),
            itertools::MinMaxResult::OneElement(_) => unreachable!(),
            itertools::MinMaxResult::MinMax(min, max) => (min, max),
        })
        .inspect(|(min, max)| {
            if min.x == 2 && min.y == 5 {
                println!("Min: {min:?}, Max: {max:?}");
                dbg!(&min.rectangle_area(&max));
            }
        })
        .map(|(min, max)| min.rectangle_area(&max))
        .max()
        .unwrap()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("50", process(file)?);
        Ok(())
    }
}
