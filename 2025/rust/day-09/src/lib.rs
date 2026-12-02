use std::{cmp::Ordering, ops::RangeInclusive};

pub mod error;

pub mod part_1;
pub mod part_2;

#[derive(Debug, Clone, Hash, Eq)]
pub struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub fn rectangle_area(&self, other: &Self) -> usize {
        (self.x.abs_diff(other.x) + 1) * (self.y.abs_diff(other.y) + 1)
    }

    pub fn all_inner_coordinates<'a>(
        &'a self,
        other: &'a Self,
    ) -> impl Iterator<Item = (usize, RangeInclusive<usize>)> + 'a {
        (self.y.min(other.y)..=self.y.max(other.y))
            .map(|y_coordinate| (y_coordinate, self.x.min(other.x)..=self.x.max(other.x)))
    }
}

impl From<&str> for Coordinate {
    fn from(value: &str) -> Self {
        let (x, y) = value.split_once(",").unwrap();
        Self::new(x.parse().unwrap(), y.parse().unwrap())
    }
}

impl PartialEq for Coordinate {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl PartialOrd for Coordinate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.x.cmp(&other.x) {
            Ordering::Equal => Some(self.y.cmp(&other.y)),
            ord => Some(ord),
        }
    }
}
