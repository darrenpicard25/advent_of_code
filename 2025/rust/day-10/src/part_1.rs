use itertools::Itertools;

use crate::{Machine, error::AocResult, parse_input};

fn calculate_min_button_presses(machine: Machine) -> Option<usize> {
    let Machine {
        light_indicators,
        buttons,
        ..
    } = machine;

    for num_presses in 1..=(buttons.len()) {
        for combination in buttons.iter().combinations(num_presses) {
            let mut wiring = 0u16;

            for button in combination {
                for button_wiring in button {
                    wiring ^= 1 << (15 - button_wiring);
                }
            }

            if wiring == light_indicators {
                return Some(num_presses);
            }
        }
    }

    None
}

pub fn process(input: &str) -> AocResult<String> {
    let machines = parse_input(input);

    Ok(machines
        .into_iter()
        .filter_map(calculate_min_button_presses)
        .sum::<usize>()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("7", process(file)?);
        Ok(())
    }
}
