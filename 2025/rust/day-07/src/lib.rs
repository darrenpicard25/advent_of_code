pub mod error;

pub mod part_1;
pub mod part_2;

#[derive(Debug, PartialEq)]
pub enum Cell {
    Empty,
    Start,
    Splitter,
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '.' => Cell::Empty,
            'S' => Cell::Start,
            '^' => Cell::Splitter,
            _ => unreachable!(),
        }
    }
}

impl From<&Cell> for char {
    fn from(value: &Cell) -> Self {
        match value {
            Cell::Empty => '.',
            Cell::Start => 'S',
            Cell::Splitter => '^',
        }
    }
}
impl<'a> FromIterator<&'a Cell> for String {
    fn from_iter<T: IntoIterator<Item = &'a Cell>>(iter: T) -> Self {
        iter.into_iter().map(|cell| char::from(cell)).collect()
    }
}

pub fn create_grid(input: &str) -> Vec<Vec<Cell>> {
    input
        .lines()
        .map(|line| line.chars().map(Cell::from).collect::<Vec<Cell>>())
        .collect::<Vec<Vec<Cell>>>()
}
