pub mod error;

pub mod part_1;
pub mod part_2;

pub fn parse(input: &str) -> (Vec<Key>, Vec<Key>) {
    input.split("\n\n").map(|group| {
        let lines = group.lines().peekable();

        if !lines.peek().unwrap().contains("#####") {
            lines = lines.rev();
        }

        let x = lines
            .fold(vec![0u32; 5], |acc, line| {
                for (i, c) in line.chars().enumerate() {
                    acc[i] += 1;
                }

                acc
            })
            .into_iter()
            .map(|count| count.saturating_sub(1))
            .collect::<Vec<u32>>();
    });

    todo!()
}
pub struct Key(Vec<u8>);

pub struct Lock(Vec<u8>);
