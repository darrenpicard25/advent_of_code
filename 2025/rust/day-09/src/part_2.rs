use std::{
    collections::{HashMap, HashSet},
    ops::RangeInclusive,
};

use itertools::{Itertools, MinMaxResult};

use crate::{Coordinate, error::AocResult};

fn generate_coordinates_between_points(a: &Coordinate, b: &Coordinate) -> Vec<Coordinate> {
    if a.x == b.x {
        (a.y.min(b.y)..=a.y.max(b.y))
            .map(|y| Coordinate::new(a.x, y))
            .collect::<Vec<_>>()
    } else {
        (a.x.min(b.x)..=a.x.max(b.x))
            .map(|x| Coordinate::new(x, a.y))
            .collect::<Vec<_>>()
    }
}

pub fn process(input: &str) -> AocResult<String> {
    let red_coordinates = input
        .lines()
        .map(|line| Coordinate::from(line))
        .collect::<Vec<Coordinate>>();

    let mut border_coordinates = red_coordinates
        .iter()
        .tuple_windows()
        .flat_map(|(a, b)| generate_coordinates_between_points(a, b))
        .collect::<HashSet<Coordinate>>();

    border_coordinates.extend(generate_coordinates_between_points(
        red_coordinates.first().unwrap(),
        red_coordinates.last().unwrap(),
    ));

    println!("Finished generating border coordinates");

    let min_y = red_coordinates.iter().map(|c| c.y).min().unwrap();
    let max_y = red_coordinates.iter().map(|c| c.y).max().unwrap();

    // Fix the scanline fill algorithm to properly fill the polygon's interior

    let all_coordinates = (min_y..=max_y)
        .map(|y_coordinate| {
            let mut x_points_on_line = border_coordinates
                .iter()
                .filter(|c| c.y == y_coordinate)
                .map(|c| c.x)
                .sorted()
                .peekable();

            let mut ranges: Vec<RangeInclusive<usize>> = Vec::new();

            while let Some(start_x) = x_points_on_line.next() {
                let Some(end_x) = x_points_on_line.next() else {
                    let range = ranges.pop().unwrap();
                    ranges.push(*range.start()..=start_x);
                    continue;
                };

                let mut range = start_x..=end_x;

                while let Some(possible_next_x) = x_points_on_line.peek()
                    && *possible_next_x == range.end() + 1
                {
                    let next_x = x_points_on_line.next().unwrap();
                    range = *range.start()..=next_x;
                }

                ranges.push(range);
                dbg!(&y_coordinate, &ranges);
            }

            (y_coordinate, ranges)
        })
        .collect::<HashMap<usize, Vec<RangeInclusive<usize>>>>();

    println!("Finished generating all coordinates");

    Ok(red_coordinates
        .into_iter()
        .combinations(2)
        .map(|combination| match combination.into_iter().minmax() {
            MinMaxResult::NoElements => unreachable!(),
            MinMaxResult::OneElement(_) => unreachable!(),
            MinMaxResult::MinMax(min, max) => (min, max),
        })
        .inspect(|(coordinate_1, coordinate_2)| {
            println!("Checking if {coordinate_1:?} and {coordinate_2:?} are connected");
        })
        .filter(|(coordinate_1, coordinate_2)| {
            coordinate_1
                .all_inner_coordinates(&coordinate_2)
                .all(|(y_coordinate, x_range)| {
                    all_coordinates
                        .get(&y_coordinate)
                        .map(|ranges| {
                            ranges
                                .iter()
                                .any(|r| r.start() <= x_range.start() && r.end() >= x_range.end())
                        })
                        .unwrap_or(false)
                })
        })
        .map(|(coordinate_1, coordinate_2)| coordinate_1.rectangle_area(&coordinate_2))
        .max()
        .unwrap_or(0)
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("24", process(file)?);
        Ok(())
    }
}
