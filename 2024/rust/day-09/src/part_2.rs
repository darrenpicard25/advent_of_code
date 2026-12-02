use crate::error::AocResult;

#[derive(Debug, Clone, PartialEq)]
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
    let mut index = unordered_disk_map.len() - 1;

    while index > 0 {
        match unordered_disk_map[index] {
            DickSpace::Free => {
                index -= 1;
            }
            DickSpace::File(_) => {
                let file = find_next_file(&unordered_disk_map, index);
                let start_of_file = index.saturating_sub(file.len() - 1);

                if let Some(new_slot_position) = find_slot_for_file(&order_disk_map, file.len()) {
                    if new_slot_position < start_of_file {
                        let (left, right) = order_disk_map.split_at_mut(start_of_file);

                        left[new_slot_position..new_slot_position + file.len()]
                            .swap_with_slice(&mut right[..file.len()]);
                    }
                }

                index = index.saturating_sub(file.len());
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

fn find_next_file(disk_map: &[DickSpace], index: usize) -> &[DickSpace] {
    let mut back_index = index;

    while back_index > 0 && disk_map[back_index] == disk_map[index] {
        back_index -= 1;
    }

    if back_index == 0 {
        return &disk_map[..=index];
    }

    &disk_map[back_index + 1..=index]
}

fn find_slot_for_file(disk_map: &[DickSpace], size: usize) -> Option<usize> {
    disk_map
        .windows(size)
        .position(|window| window.iter().all(|space| *space == DickSpace::Free))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> AocResult<()> {
        let file = include_str!("../data/part_2_test_input.txt");
        assert_eq!("2858", process(file)?);
        Ok(())
    }
}
