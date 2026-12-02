use std::collections::HashMap;

use crate::{create_grid, error::AocResult, Cell};

// fn find_num_timelines(point: (usize, usize), grid: &Vec<Vec<Cell>>) -> usize {
//     match grid.get(point.1).and_then(|row| row.get(point.0)) {
//         Some(Cell::Empty) => find_num_timelines((point.0, point.1 + 1), grid),
//         Some(Cell::Splitter) => {
//             let left_timeline = find_num_timelines((point.0 - 1, point.1), grid);
//             let right_timeline = find_num_timelines((point.0 + 1, point.1), grid);

//             left_timeline + right_timeline
//         }
//         Some(Cell::Start) => unreachable!(),
//         None => 1,
//     }
// }

pub fn process(input: &str) -> AocResult<String> {
    let grid = create_grid(input);

    let start_point = grid
        .iter()
        .enumerate()
        .find_map(|(y, row)| {
            row.iter().enumerate().find_map(|(x, cell)| {
                if let Cell::Start = cell {
                    Some((x, y))
                } else {
                    None
                }
            })
        })
        .unwrap();

    let counts = grid.iter().enumerate().fold(
        HashMap::<usize, usize>::from([(start_point.0, 1)]),
        |acc, (row_num, grid_row)| {
            dbg!(&acc, row_num, grid_row.iter().collect::<String>());
            let mut new_positions = HashMap::<usize, usize>::new();

            for (point, count) in acc.into_iter() {
                match grid_row[point] {
                    Cell::Empty | Cell::Start => {
                        new_positions
                            .entry(point)
                            .and_modify(|c| *c += count)
                            .or_insert(count);
                    }
                    Cell::Splitter => {
                        new_positions
                            .entry(point - 1)
                            .and_modify(|c| *c += count)
                            .or_insert(count);
                        new_positions
                            .entry(point + 1)
                            .and_modify(|c| *c += count)
                            .or_insert(count);
                    }
                }
            }

            new_positions
        },
    );

    Ok(counts.values().sum::<usize>().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("40", process(file)?);
        Ok(())
    }
}
