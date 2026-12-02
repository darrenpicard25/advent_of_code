use std::{collections::HashMap, fmt::Display};

use itertools::Itertools;

pub mod error;

pub mod part_1;
pub mod part_2;

#[derive(Debug)]
pub struct Machine {
    pub light_indicators: u16,
    pub buttons: Vec<Vec<u16>>,
    pub voltage_requirements: Vec<isize>,
}

impl Display for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Machine {{ light_indicators: {:016b}, buttons: {:?}, voltage_requirements: {:?} }}",
            self.light_indicators, self.buttons, self.voltage_requirements
        )
    }
}

type Button = Vec<u16>;

fn valid_patterns(machine: &Machine) -> HashMap<u16, Vec<Vec<&Button>>> {
    let Machine { buttons, .. } = machine;

    let mut patterns = HashMap::<u16, Vec<Vec<&Button>>>::new();

    for num_presses in 1..=(buttons.len()) {
        for combination in buttons.iter().combinations(num_presses) {
            let mut wiring = 0u16;

            for button in combination.iter() {
                for button_wiring in *button {
                    wiring ^= 1 << (15 - button_wiring);
                }
            }

            patterns
                .entry(wiring)
                .or_insert(Vec::new())
                .push(combination);
        }
    }

    patterns
}

pub fn parse_input(input: &str) -> Vec<Machine> {
    input
        .lines()
        .map(|line| {
            let end_of_light_diagram = line.as_bytes().iter().position(|b| *b == b']').unwrap() + 1;
            let light_indicators = parse_light_diagram(&line[..=end_of_light_diagram].trim());

            let start_of_voltage_requirements =
                line.as_bytes().iter().position(|b| *b == b'{').unwrap();
            let button_wiring_schematics = parse_button_wiring_schematics(
                &line[end_of_light_diagram..start_of_voltage_requirements].trim(),
            );

            let voltage_requirements =
                parse_voltage_requirements(&line[start_of_voltage_requirements..].trim());

            Machine {
                light_indicators,
                buttons: button_wiring_schematics,
                voltage_requirements,
            }
        })
        .collect()
}

pub fn parse_light_diagram(input: &str) -> u16 {
    input[1..]
        .chars()
        .enumerate()
        .fold(0u16, |light_diagram, (index, char)| {
            if char == '#' {
                light_diagram | (1 << (15 - index))
            } else {
                light_diagram
            }
        })
}

pub fn parse_button_wiring_schematics(input: &str) -> Vec<Vec<u16>> {
    input
        .split_ascii_whitespace()
        .map(|group| {
            group[1..group.len() - 1]
                .split(',')
                .map(|num| num.parse::<u16>().unwrap())
                .collect()
        })
        .collect()
}

pub fn parse_voltage_requirements(input: &str) -> Vec<isize> {
    input[1..input.len() - 1]
        .split(',')
        .map(|num| num.parse::<isize>().unwrap())
        .collect()
}
