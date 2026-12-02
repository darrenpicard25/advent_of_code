pub mod error;

pub mod part_1;
pub mod part_2;

#[derive(Debug, Clone)]

pub struct Present {
    number: usize,
    map: Vec<Vec<bool>>,
}

#[derive(Debug)]
pub struct Region {
    size: (usize, usize),
    presents: Vec<Present>,
}

pub fn parse_input(input: &str) -> Vec<Region> {
    let mut sections = input.split("\n\n").collect::<Vec<&str>>();

    let region_section = sections.pop().unwrap();

    let presents = parse_presents(sections);

    dbg!(&presents);

    region_section
        .lines()
        .map(|line| {
            let (size_str, presents_str) = line.split_once(": ").unwrap();

            let size = size_str
                .split_once("x")
                .map(|(width, height)| {
                    (
                        width.parse::<usize>().unwrap(),
                        height.parse::<usize>().unwrap(),
                    )
                })
                .unwrap();

            let presents_in_regions = presents_str
                .split_whitespace()
                .enumerate()
                .flat_map(|(index, present_count)| {
                    let present_count = present_count.parse::<usize>().unwrap();

                    let present = presents
                        .iter()
                        .find(|present| present.number == index)
                        .unwrap();

                    vec![present.clone(); present_count]
                })
                .collect();

            Region {
                size,
                presents: presents_in_regions,
            }
        })
        .collect()
}

fn parse_presents(input: Vec<&str>) -> Vec<Present> {
    input
        .into_iter()
        .map(|section| {
            let mut present_iterator = section.lines();

            let present_number = present_iterator
                .next()
                .map(|line| line.chars().nth(0).unwrap().to_digit(10).unwrap())
                .unwrap() as usize;

            let map = present_iterator
                .map(|line| {
                    line.as_bytes()
                        .iter()
                        .map(|b| *b == b'#')
                        .collect::<Vec<bool>>()
                })
                .collect::<Vec<Vec<bool>>>();

            Present {
                number: present_number,
                map,
            }
        })
        .collect()
}
