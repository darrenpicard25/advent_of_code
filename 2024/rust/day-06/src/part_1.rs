use std::collections::HashSet;

use crate::{error::AocResult, Guard, Item, Map, Position};

pub fn process(input: &str) -> AocResult<String> {
    let (map, initial_guard) = Map::initial_state_from_file_input(input);

    let result = run_simulation(&map, initial_guard, HashSet::new());

    Ok(result.to_string())
}

fn run_simulation(map: &Map, guard: Guard, mut history: HashSet<Position>) -> usize {
    let new_guard = guard.advance();

    match map.0.get(&new_guard.position) {
        Some(Item::Wall) => run_simulation(map, guard.turn_right(), history),
        Some(Item::Empty) => {
            history.insert(guard.position);
            run_simulation(map, new_guard, history)
        }
        None => history.len() + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("41", process(file)?);
        Ok(())
    }
}
