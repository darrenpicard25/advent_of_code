use std::collections::HashMap;

use itertools::Itertools;

use crate::{Button, error::AocResult, parse_input};

fn get_patterns(buttons: &Vec<Button>) -> HashMap<Vec<isize>, usize> {
    let mut patterns = HashMap::<Vec<isize>, usize>::new();
    let pattern_length = buttons.iter().fold(0, |acc, button| {
        acc.max(*button.iter().max().unwrap() as usize)
    });

    for num_presses in 1..=(buttons.len()) {
        for combination in buttons.iter().combinations(num_presses) {
            let mut pattern = vec![0; pattern_length + 1];

            for button in combination.iter() {
                for button_wiring in *button {
                    pattern[*button_wiring as usize] += 1;
                }
            }

            patterns.entry(pattern).or_insert(num_presses);
        }
    }

    patterns
}

fn get_min_presses(
    target: &Vec<isize>,
    buttons: &Vec<Button>,
    patterns: &HashMap<Vec<isize>, usize>,
) -> usize {
    if target.iter().all(|volt| volt == &0) {
        return 0;
    }
    let mut answer = usize::MAX;

    for (pattern, pattern_cost) in patterns.iter() {
        if pattern
            .iter()
            .zip(target)
            .all(|(pattern_wiring, target_wiring)| {
                (pattern_wiring <= target_wiring) && (pattern_wiring % 2 == target_wiring % 2)
            })
        {
            dbg!(&pattern, &target);
            let new_goal = pattern
                .iter()
                .zip(target)
                .map(|(pattern_wiring, target_wiring)| (target_wiring - pattern_wiring) / 2)
                .collect::<Vec<isize>>();

            dbg!(&new_goal);

            answer = std::cmp::min(
                answer,
                pattern_cost + (2 * get_min_presses(&new_goal, buttons, patterns)),
            );
        }
    }

    answer
}

pub fn process(input: &str) -> AocResult<String> {
    let machines = parse_input(input);

    let sum_of_attempts = machines
        .into_iter()
        .map(|machine| {
            println!("machine: {machine}");
            let patterns = get_patterns(&machine.buttons);

            get_min_presses(&machine.voltage_requirements, &machine.buttons, &patterns)
        })
        // .inspect(|num| eprintln!("num: {num}"))
        .sum::<usize>();

    Ok(sum_of_attempts.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("33", process(file)?);
        Ok(())
    }

    #[test]
    fn simple_test() -> AocResult<()> {
        let input = "[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

        assert_eq!("11", process(input)?);
        Ok(())
    }
}
