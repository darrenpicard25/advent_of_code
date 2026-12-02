pub mod error;

pub mod part_1;
pub mod part_2;

pub enum Operator {
    Add,
    Multiply,
}

impl From<&str> for Operator {
    fn from(value: &str) -> Self {
        match value {
            "+" => Self::Add,
            "*" => Self::Multiply,
            _ => unreachable!(),
        }
    }
}

impl From<char> for Operator {
    fn from(value: char) -> Self {
        match value {
            '+' => Self::Add,
            '*' => Self::Multiply,
            _ => unreachable!(),
        }
    }
}
