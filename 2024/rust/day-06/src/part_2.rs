use std::collections::HashSet;

use crate::{error::AocResult, Guard, Item, Map};

pub fn process(input: &str) -> AocResult<String> {
    let (map, initial_guard) = Map::initial_state_from_file_input(input);

    dbg!(&initial_guard);

    let result = map
        .0
        .keys()
        .filter(|k| {
            let mut new_map = map.clone();
            new_map.0.insert(**k, Item::Wall);

            match run_simulation(&new_map, initial_guard.clone(), HashSet::new()) {
                Ok(_) => false,
                Err(_) => true,
            }
        })
        .count();

    Ok(result.to_string())
}

fn run_simulation(map: &Map, guard: Guard, mut history: HashSet<Guard>) -> Result<usize, ()> {
    let new_guard = guard.advance();

    match (history.contains(&new_guard), map.0.get(&new_guard.position)) {
        (true, _) => Err(()),
        (_, Some(Item::Wall)) => run_simulation(map, guard.turn_right(), history),
        (_, Some(Item::Empty)) => {
            history.insert(guard);
            run_simulation(map, new_guard, history)
        }
        (_, None) => Ok(history.len() + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("6", process(file)?);
        Ok(())
    }
}
