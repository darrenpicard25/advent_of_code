use itertools::Itertools;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

pub mod error;

pub mod part_1;
pub mod part_2;

fn parse_input(file_contents: &str) -> Vec<(usize, Vec<usize>)> {
    file_contents
        .lines()
        .map(|line| match line.split_once(':') {
            Some((stringified_total, stringified_operants)) => {
                let total = stringified_total.parse::<usize>().unwrap();
                let operants = stringified_operants
                    .trim()
                    .split_ascii_whitespace()
                    .map(|stringified_operant| stringified_operant.parse::<usize>().unwrap())
                    .collect::<Vec<usize>>();

                (total, operants)
            }
            None => panic!("Invalid input"),
        })
        .collect()
}

fn process_with_operants(
    input: Vec<(usize, Vec<usize>)>,
    operators: &[fn(usize, usize) -> usize],
) -> usize {
    input
        .par_iter()
        .map(|(total, operants)| {
            let mut operator_combinations = operators
                .to_vec()
                .repeat(operants.len() - 1)
                .into_iter()
                .combinations(operants.len() - 1);

            let can_make_total = operator_combinations.any(|operators| {
                let [first, rest @ ..] = operants.as_slice() else {
                    panic!("Invalid input");
                };

                apply_equation(*first, rest, operators.as_slice()) == *total
            });

            (can_make_total, total)
        })
        .filter(|(can_make_total, _)| *can_make_total)
        .map(|(_, total)| total)
        .sum::<usize>()
}

fn apply_equation(
    total: usize,
    operands: &[usize],
    operators: &[fn(usize, usize) -> usize],
) -> usize {
    match operands {
        [] => total,
        [operand] => {
            let operator = operators.first().unwrap();
            operator(total, *operand)
        }
        _ => {
            let [operator, remaining_operators @ ..] = operators else {
                panic!("Invalid input");
            };
            let [operand, rest @ ..] = operands else {
                panic!("Invalid input");
            };

            apply_equation(operator(total, *operand), rest, remaining_operators)
        }
    }
}
