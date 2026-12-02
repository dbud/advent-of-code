use strum::EnumCount;
use thiserror::Error;
use winnow::combinator::{dispatch, empty, fail, repeat};
use winnow::prelude::*;
use winnow::token::any;

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not parse input:\n{0}")]
    Parse(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumCount)]
#[repr(u8)]
pub enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    fn index(self) -> usize {
        self as usize
    }

    fn distance_to(self, next: Color) -> usize {
        match (next.index() + Self::COUNT - self.index()) % Self::COUNT {
            0 => Self::COUNT,
            d => d,
        }
    }

    fn rank(self) -> usize {
        (Self::COUNT - self.index()) % Self::COUNT
    }
}

type Puzzle = Vec<Color>;

pub fn parse(input: &str) -> Result<Puzzle, Error> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| Error::Parse(e.to_string()))
}

fn color(input: &mut &str) -> ModalResult<Color> {
    dispatch! {any;
        'r' => empty.value(Color::Red),
        'o' => empty.value(Color::Orange),
        'y' => empty.value(Color::Yellow),
        'g' => empty.value(Color::Green),
        'b' => empty.value(Color::Blue),
        'v' => empty.value(Color::Violet),
        _ => fail,
    }
    .parse_next(input)
}

fn puzzle(input: &mut &str) -> ModalResult<Puzzle> {
    repeat(1.., color).parse_next(input)
}

fn distance_traveled(program: &[Color]) -> usize {
    let (_, total) = program
        .iter()
        .fold((Color::Red, 0), |(at, distance), &next| {
            (next, distance + at.distance_to(next))
        });
    total
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> Result<usize, Error> {
    let puzzle = parse(input)?;
    Ok(distance_traveled(&puzzle))
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> Result<usize, Error> {
    let mut puzzle = parse(input)?;
    puzzle.sort_unstable_by_key(|c| c.rank());
    Ok(distance_traveled(&puzzle))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
