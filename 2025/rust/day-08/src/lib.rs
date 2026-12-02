use std::cmp::Ordering;

pub mod error;

pub mod part_1;
pub mod part_2;

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct IVec3 {
    pub x: isize,
    y: isize,
    z: isize,
}

impl PartialOrd for IVec3 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.x.partial_cmp(&other.x) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        match self.y.partial_cmp(&other.y) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        self.z.partial_cmp(&other.z)
    }
}

impl Ord for IVec3 {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl IVec3 {
    pub fn new(x: isize, y: isize, z: isize) -> Self {
        Self { x, y, z }
    }

    pub fn distance(&self, other: &IVec3) -> f64 {
        (((self.x - other.x).pow(2) + (self.y - other.y).pow(2) + (self.z - other.z).pow(2)) as f64)
            .sqrt()
    }
}

impl From<&str> for IVec3 {
    fn from(value: &str) -> Self {
        let mut data = value.splitn(3, ",");
        let x = data.next().unwrap().parse::<isize>().unwrap();
        let y = data.next().unwrap().parse::<isize>().unwrap();
        let z = data.next().unwrap().parse::<isize>().unwrap();

        Self::new(x, y, z)
    }
}
