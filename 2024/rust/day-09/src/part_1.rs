use crate::error::AocResult;

#[derive(Debug, Clone)]
enum DickSpace {
    File(usize),
    Free,
}

pub fn process(input: &str) -> AocResult<String> {
    let unordered_disk_map = input
        .trim()
        .char_indices()
        .map(|(index, character)| {
            let file_id = index / 2;
            let number = character.to_digit(10).unwrap() as usize;
            match index % 2 {
                0 => {
                    vec![DickSpace::File(file_id); number]
                }
                1 => {
                    vec![DickSpace::Free; number]
                }
                _ => unreachable!(),
            }
        })
        .flatten()
        .collect::<Vec<DickSpace>>();

    let mut order_disk_map = unordered_disk_map.clone();
    let mut front_index = 0;
    let mut back_index = unordered_disk_map.len() - 1;

    while front_index < back_index {
        match (&order_disk_map[front_index], &order_disk_map[back_index]) {
            (DickSpace::Free, DickSpace::File(_)) => {
                order_disk_map.swap(front_index, back_index);
                front_index += 1;
                back_index -= 1;
            }
            (DickSpace::Free, DickSpace::Free) => {
                back_index -= 1;
            }
            (DickSpace::File(_), DickSpace::File(_)) => {
                front_index += 1;
            }
            (DickSpace::File(_), DickSpace::Free) => {
                front_index += 1;
                back_index -= 1;
            }
        }
    }

    Ok(order_disk_map
        .into_iter()
        .enumerate()
        .map(|(index, disk_space)| match disk_space {
            DickSpace::File(file_id) => file_id * index,
            DickSpace::Free => 0,
        })
        .sum::<usize>()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_1_test_input.txt");
        assert_eq!("1928", process(file)?);
        Ok(())
    }
}
