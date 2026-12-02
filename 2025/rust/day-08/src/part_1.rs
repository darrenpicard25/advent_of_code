use std::cmp::Ordering;

use itertools::Itertools;

use crate::{error::AocResult, IVec3};

pub fn process(input: &str, num_connections: usize) -> AocResult<String> {
    let mut connections: Vec<Vec<&IVec3>> = Vec::with_capacity(num_connections);

    let coordinates = input
        .lines()
        .map(|line| IVec3::from(line))
        .collect::<Vec<IVec3>>();

    let all_unique_combinations = coordinates
        .iter()
        .combinations(2)
        .map(|coordinates| {
            let coordinates = coordinates.into_iter();

            match coordinates.minmax() {
                itertools::MinMaxResult::NoElements => unreachable!(),
                itertools::MinMaxResult::OneElement(_) => unreachable!(),
                itertools::MinMaxResult::MinMax(min, max) => (min, max),
            }
        })
        .unique()
        .sorted_by(
            |a, b| match a.0.distance(a.1).partial_cmp(&b.0.distance(b.1)).unwrap() {
                Ordering::Equal => panic!("didnt think of this case. {a:?} {b:?}"),
                x => x,
            },
        )
        .collect::<Vec<(&IVec3, &IVec3)>>();

    dbg!(&all_unique_combinations[0]
        .0
        .distance(&all_unique_combinations[0].1));
    dbg!(&all_unique_combinations[1]
        .0
        .distance(&all_unique_combinations[1].1));
    dbg!(&all_unique_combinations[2]
        .0
        .distance(&all_unique_combinations[2].1));

    for (coordinate_a, coordinate_b) in &all_unique_combinations[0..num_connections] {
        if let Some(existing_circuit_a_position) = connections
            .iter()
            .position(|circuit| circuit.contains(coordinate_a))
        {
            if let Some(existing_circuit_b_position) = connections
                .iter()
                .position(|circuit| circuit.contains(coordinate_b))
            {
                if existing_circuit_a_position == existing_circuit_b_position {
                    continue;
                }

                // Remove the higher index first to avoid index shifting issues
                if existing_circuit_a_position < existing_circuit_b_position {
                    let existing_circuit_b = connections.remove(existing_circuit_b_position);
                    connections[existing_circuit_a_position].extend(existing_circuit_b.into_iter());
                } else {
                    let existing_circuit_a = connections.remove(existing_circuit_a_position);
                    connections[existing_circuit_b_position].extend(existing_circuit_a.into_iter());
                }
            } else {
                connections[existing_circuit_a_position].push(coordinate_b);
            }
        } else if let Some(existing_circuit_b_position) = connections
            .iter()
            .position(|circuit| circuit.contains(coordinate_b))
        {
            connections[existing_circuit_b_position].push(coordinate_a);
        } else {
            connections.push(vec![coordinate_a, coordinate_b]);
        }
    }

    connections.sort_by(|a, b| a.len().cmp(&b.len()));
    connections.reverse();

    dbg!(
        &connections[0].len(),
        &connections[1].len(),
        &connections[2].len()
    );

    Ok(connections
        .get(0..3)
        .unwrap()
        .into_iter()
        .map(|connection| connection.len())
        .product::<usize>()
        .to_string())
}

// 596144

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("40", process(file, 10)?);
        Ok(())
    }
}
