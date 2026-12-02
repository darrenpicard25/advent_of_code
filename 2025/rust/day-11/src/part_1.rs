use std::collections::{HashMap, HashSet};

use crate::error::AocResult;

const START: &str = "you";
const END: &str = "out";

fn find_path_number_of_paths_to_end<'a>(
    mapping: &HashMap<&'a str, Vec<&'a str>>,
    current: &'a str,
    mut visited: HashSet<&'a str>,
) -> usize {
    if current == END {
        return 1;
    }

    if visited.contains(current) {
        return 0;
    }

    visited.insert(current);
    let paths = mapping.get(current).unwrap();
    paths
        .iter()
        .map(|path| find_path_number_of_paths_to_end(mapping, path, visited.clone()))
        .sum()
}

pub fn process(input: &str) -> AocResult<String> {
    let mapping = input
        .lines()
        .map(|line| {
            let (key, values) = line.split_once(':').unwrap();
            let values = values
                .split_ascii_whitespace()
                .map(str::trim)
                .collect::<Vec<&str>>();
            (key.trim(), values)
        })
        .collect::<HashMap<&str, Vec<&str>>>();

    let visited = HashSet::<&str>::new();

    let number_of_paths_to_end = find_path_number_of_paths_to_end(&mapping, START, visited);

    Ok(number_of_paths_to_end.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("5", process(file)?);
        Ok(())
    }
}
