use std::collections::{HashMap, HashSet};

use crate::error::AocResult;

const START: &str = "svr";
const END: &str = "out";
const REQUIRED_SERVER_RACKS: [&str; 2] = ["dac", "fft"];

fn find_path_number_of_paths_to_end<'a>(
    mapping: &HashMap<&'a str, Vec<&'a str>>,
    current: &'a str,
    mut visited: HashSet<&'a str>,
    cache: &mut HashMap<(&'a str, bool, bool), usize>,
) -> usize {
    let has_first_required_server_rack = visited.contains(REQUIRED_SERVER_RACKS[0]);
    let has_second_required_server_rack = visited.contains(REQUIRED_SERVER_RACKS[1]);

    if current == END {
        if has_first_required_server_rack && has_second_required_server_rack {
            return 1;
        } else {
            return 0;
        }
    }

    if visited.contains(current) {
        return 0;
    }

    if let Some(cached_value) = cache.get(&(
        current,
        has_first_required_server_rack,
        has_second_required_server_rack,
    )) {
        println!("Using cached value for {current}");
        return *cached_value;
    }

    visited.insert(current);
    let Some(paths) = mapping.get(current) else {
        println!("No paths found for {current}");
        unreachable!();
    };
    let result = paths
        .iter()
        .map(|path| find_path_number_of_paths_to_end(mapping, path, visited.clone(), cache))
        .sum::<usize>();

    cache.insert(
        (
            current,
            has_first_required_server_rack,
            has_second_required_server_rack,
        ),
        result,
    );
    result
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
    let mut cache = HashMap::<(&str, bool, bool), usize>::new();

    let number_of_paths_to_end =
        find_path_number_of_paths_to_end(&mapping, START, visited, &mut cache);

    Ok(number_of_paths_to_end.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("2", process(file)?);
        Ok(())
    }
}
