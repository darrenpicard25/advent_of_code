use day_08::{error::AocResult, part_1::process};

fn main() -> AocResult<()> {
    let file = include_str!("../../data/input.txt");
    let result = process(file, 1000)?;
    println!("{}", result);
    Ok(())
}
