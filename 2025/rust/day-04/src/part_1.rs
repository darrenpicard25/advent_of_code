use std::collections::HashMap;

use crate::{error::AocResult, Cell, ADJACENT_POINTS, MAX_ADJACENT_PAPER_ROLLS};

pub fn process(input: &str) -> AocResult<String> {
    let map = input
        .lines()
        .enumerate()
        .map(|(y_index, line)| {
            line.chars()
                .enumerate()
                .map(move |(x_index, char)| ((x_index as isize, y_index as isize), char.into()))
        })
        .flatten()
        .collect::<HashMap<(isize, isize), Cell>>();

    let answer = map
        .iter()
        .filter(|(point, cell)| {
            let (x, y) = point as &&(isize, isize);

            let is_paper_roll = *cell == &Cell::PaperRoll;

            let adjacent_paper_rolls = ADJACENT_POINTS
                .iter()
                .filter(|(dx, dy)| {
                    let adjacent_point = (x + dx, y + dy);
                    map.get(&adjacent_point).unwrap_or(&Cell::Empty) == &Cell::PaperRoll
                })
                .count();

            is_paper_roll && adjacent_paper_rolls < MAX_ADJACENT_PAPER_ROLLS
        })
        // .inspect(|(point, cell)| println!("Point: {point:?}, Cell: {cell:?}"))
        .count();

    Ok(answer.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("13", process(file)?);
        Ok(())
    }
}
