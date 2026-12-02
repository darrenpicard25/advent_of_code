pub mod error;

pub mod part_1;
pub mod part_2;

const MAX_ADJACENT_PAPER_ROLLS: usize = 4;
const ADJACENT_POINTS: [(isize, isize); 8] = [
    (-1, 0),
    (-1, -1),
    (-1, 1),
    (1, 0),
    (1, -1),
    (1, 1),
    (0, -1),
    (0, 1),
];

#[derive(PartialEq, Debug, Clone)]
enum Cell {
    PaperRoll,
    Empty,
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Empty,
            '@' => Self::PaperRoll,
            _ => unreachable!(),
        }
    }
}
