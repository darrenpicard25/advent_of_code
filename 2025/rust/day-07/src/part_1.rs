use std::collections::HashMap;

use crate::{create_grid, error::AocResult, Cell};

fn find_path_down(
    point: (usize, usize),
    grid: &Vec<Vec<Cell>>,
    mut path: HashMap<(usize, usize), Cell>,
) -> HashMap<(usize, usize), Cell> {
    match grid.get(point.1).and_then(|row| row.get(point.0)) {
        Some(Cell::Empty) => match path.insert(point, Cell::Empty) {
            Some(_) => path,
            None => find_path_down((point.0, point.1 + 1), grid, path),
        },
        Some(Cell::Start) => unreachable!(),
        Some(Cell::Splitter) => match path.insert(point, Cell::Splitter) {
            Some(_) => path,
            None => {
                let left_path = find_path_down((point.0 - 1, point.1), grid, path);
                find_path_down((point.0 + 1, point.1), grid, left_path)
            }
        },
        None => path,
    }
}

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

    let paths = find_path_down((start_point.0, start_point.1 + 1), &grid, HashMap::new());

    Ok(paths
        .into_iter()
        .filter(|(_, cell)| *cell == Cell::Splitter)
        .count()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("21", process(file)?);
        Ok(())
    }
}
