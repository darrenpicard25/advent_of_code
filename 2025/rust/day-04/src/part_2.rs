use std::collections::HashMap;

use crate::{error::AocResult, Cell, ADJACENT_POINTS, MAX_ADJACENT_PAPER_ROLLS};

pub fn process(input: &str) -> AocResult<String> {
    let mut map = input
        .lines()
        .enumerate()
        .map(|(y_index, line)| {
            line.chars()
                .enumerate()
                .map(move |(x_index, char)| ((x_index as isize, y_index as isize), char.into()))
        })
        .flatten()
        .collect::<HashMap<(isize, isize), Cell>>();

    let mut total_count = 0;

    loop {
        let rolls_accessible = map
            .clone()
            .into_iter()
            .filter(|(_, cell)| *cell == Cell::PaperRoll)
            .filter(|(point, _)| {
                let (x, y) = point as &(isize, isize);

                let adjacent_paper_rolls = ADJACENT_POINTS
                    .iter()
                    .filter(|(dx, dy)| {
                        let adjacent_point = (x + dx, y + dy);
                        map.get(&adjacent_point).unwrap_or(&Cell::Empty) == &Cell::PaperRoll
                    })
                    .count();

                adjacent_paper_rolls < MAX_ADJACENT_PAPER_ROLLS
            })
            .collect::<Vec<((isize, isize), Cell)>>();

        if rolls_accessible.len() == 0 {
            break;
        }

        total_count += rolls_accessible.len();

        for (point, _) in rolls_accessible {
            map.insert(point, Cell::Empty);
        }
    }

    Ok(total_count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("43", process(file)?);
        Ok(())
    }
}
