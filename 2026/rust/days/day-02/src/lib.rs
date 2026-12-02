use common::AocResult;

#[derive(PartialEq, Eq, PartialOrd, Ord, Copy, Clone, Debug)]
enum Color {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl TryFrom<char> for Color {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err("Invalid color"),
        }
    }
}

pub const INPUT: &str = include_str!("../data/input.txt");

fn parse(input: &str) -> impl Iterator<Item = Color> + '_ {
    input.chars().filter_map(|c| {
        Color::try_from(c)
            .inspect_err(|e| eprintln!("Invalid color: {}", e))
            .ok()
    })
}

pub fn part1(input: &str) -> AocResult<usize> {
    let mut color_iterator = parse(input);
    let mut current_color = Color::Red;
    let mut score = 0;

    while let Some(next_color) = color_iterator.next() {
        match current_color.cmp(&next_color) {
            std::cmp::Ordering::Less => score += next_color as usize - current_color as usize,
            std::cmp::Ordering::Equal => score += 6,
            std::cmp::Ordering::Greater => {
                score += (next_color as usize + 6) - current_color as usize
            }
        }

        current_color = next_color;
    }

    Ok(score)
}

pub fn part2(input: &str) -> AocResult<usize> {
    let mut colors = parse(input).collect::<Vec<Color>>();

    colors.sort_by(|a, b| {
        if a == &Color::Red {
            std::cmp::Ordering::Less
        } else if b == &Color::Red {
            std::cmp::Ordering::Greater
        } else {
            b.cmp(a)
        }

    });


    let mut current_color = Color::Red;
    let mut score = 0;

    for color in colors {
        match current_color.cmp(&color) {
            std::cmp::Ordering::Less => score += color as usize - current_color as usize,
            std::cmp::Ordering::Equal => score += 6,
            std::cmp::Ordering::Greater => {
                score += (color as usize + 6) - current_color as usize
            }
        }

        current_color = color;
    }

    Ok(score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_main() -> AocResult<()> {
        assert_eq!(part1("obbvb")?, 16);
        Ok(())
    }

    #[test]
    fn test_part1_extra_1() -> AocResult<()> {
        assert_eq!(part1("roygbv")?, 11);
        Ok(())
    }

    #[test]
    fn test_part1_extra_2() -> AocResult<()> {
        assert_eq!(part1("vbgyor")?, 30);
        Ok(())
    }

    #[test]
    fn test_part1_extra_3() -> AocResult<()> {
        assert_eq!(part1("vvvvvv")?, 35);
        Ok(())
    }

    #[test]
    fn test_part2_main() -> AocResult<()> {
        assert_eq!(part2("rybryb")?, 32);
        Ok(())
    }

    #[test]
    fn test_part2_extra_1() -> AocResult<()> {
        assert_eq!(part2("vrvbvg")?, 33);
        Ok(())
    }

    #[test]
    fn test_part2_extra_2() -> AocResult<()> {
        assert_eq!(part2("groovyyoyo")?, 55);
        Ok(())
    }

    #[test]
    fn test_part3_extra_3() -> AocResult<()> {
        assert_eq!(part2("roygbvroygbvroygbv")?, 105);
        Ok(())
    }
}
