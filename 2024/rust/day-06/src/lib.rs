use std::collections::HashMap;

pub mod error;

pub mod part_1;
pub mod part_2;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn rotate(self) -> Self {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }
}

impl Direction {
    pub fn is_guard_character(value: char) -> bool {
        match value {
            '^' | '>' | 'v' | '<' => true,
            _ => false,
        }
    }
}

impl From<char> for Direction {
    fn from(value: char) -> Self {
        match value {
            '^' => Direction::North,
            '>' => Direction::East,
            'v' => Direction::South,
            '<' => Direction::West,
            _ => panic!("Invalid direction character: {}", value),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct Position(i32, i32);

impl Position {
    pub fn new(x: usize, y: usize) -> Self {
        Self(x as i32, y as i32)
    }

    pub fn advance(&self, direction: &Direction) -> Self {
        match direction {
            Direction::North => Self(self.0, self.1 - 1),
            Direction::East => Self(self.0 + 1, self.1),
            Direction::South => Self(self.0, self.1 + 1),
            Direction::West => Self(self.0 - 1, self.1),
        }
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
struct Guard {
    position: Position,
    direction: Direction,
}

impl Guard {
    pub fn new(position: Position, direction: Direction) -> Self {
        Self {
            position,
            direction,
        }
    }

    pub fn advance(&self) -> Self {
        Self {
            position: self.position.advance(&self.direction),
            direction: self.direction.clone(),
        }
    }

    pub fn turn_right(self) -> Self {
        Self {
            position: self.position,
            direction: self.direction.rotate(),
        }
    }
}

#[derive(Clone)]
struct Map(HashMap<Position, Item>);

impl Map {
    pub fn initial_state_from_file_input(value: &str) -> (Self, Guard) {
        let mut initial_guard = Guard::new(Position::new(0, 0), Direction::North);
        let mut map = HashMap::new();

        for (y, row) in value.split("\n").enumerate() {
            for (x, item) in row.chars().enumerate() {
                if Direction::is_guard_character(item) {
                    initial_guard = Guard::new(Position::new(x, y), Direction::from(item));
                }

                map.insert(Position::new(x, y), Item::from(item));
            }
        }

        (Self(map), initial_guard)
    }
}

#[derive(Clone)]
pub enum Item {
    Empty,
    Wall,
}

impl From<char> for Item {
    fn from(value: char) -> Self {
        match value {
            '#' => Item::Wall,
            _ => Item::Empty,
        }
    }
}
