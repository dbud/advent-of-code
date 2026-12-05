use std::collections::HashSet;

use thiserror::Error;
use winnow::{
    ascii::{dec_uint, multispace1},
    combinator::{alt, delimited, preceded, separated, separated_pair},
    prelude::*,
};

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not parse input:\n{0}")]
    Parse(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace { from: u8, to: u8 },
    Oct,
    Backspace,
}

fn map_digits(n: u64, base: u64, f: impl Fn(u64) -> u64) -> u64 {
    let mut result = 0;
    let mut place = 1;
    let mut rest = n;
    loop {
        result += place * f(rest % base);
        place *= 10;
        rest /= base;
        if rest == 0 {
            break;
        }
    }
    result
}

impl Button {
    fn apply(self, n: u64) -> u64 {
        match self {
            Button::Append(a) => n * 10 + a, // assume `a` is 1 digit
            Button::Mul(a) => n * a,
            Button::Div(a) => n / a,
            Button::Backspace => n / 10,
            Button::Oct => map_digits(n, 8, |d| d),
            Button::Replace { from, to } => map_digits(n, 10, |d| {
                if d == u64::from(from) {
                    u64::from(to)
                } else {
                    d
                }
            }),
        }
    }
}

pub type Puzzle = Vec<Button>;

pub fn parse(input: &str) -> Result<Puzzle, Error> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| Error::Parse(e.to_string()))
}

fn puzzle(input: &mut &str) -> ModalResult<Puzzle> {
    separated(1.., button, multispace1).parse_next(input)
}

fn button(input: &mut &str) -> ModalResult<Button> {
    delimited('[', inner, ']').parse_next(input)
}

fn inner(input: &mut &str) -> ModalResult<Button> {
    alt((
        preceded("*", dec_uint).map(Button::Mul),
        preceded("/", dec_uint.verify(|&a| a != 0)).map(Button::Div),
        separated_pair(dec_uint::<_, u8, _>, "->", dec_uint::<_, u8, _>)
            .map(|(from, to)| Button::Replace { from, to }),
        dec_uint.map(Button::Append),
        "bksp".value(Button::Backspace),
        "oct".value(Button::Oct),
    ))
    .parse_next(input)
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> Result<u64, Error> {
    let buttons = parse(input)?;
    let mut seen = HashSet::from([0]);
    for _ in 0..3 {
        seen = seen
            .iter()
            .flat_map(|&a| buttons.iter().map(move |&b| b.apply(a)))
            .collect();
    }
    Ok(seen.iter().sum())
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> Result<u64, Error> {
    let buttons = parse(input)?;
    let mut stack = vec![0];
    let mut seen = HashSet::from([0]);
    while let Some(a) = stack.pop() {
        for b in &buttons {
            let next = b.apply(a);
            if next < 10_000 && seen.insert(next) {
                stack.push(next);
            }
        }
    }
    Ok(seen.iter().sum())
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = indoc! {"
      [9] [*9] [/2] [1->9] [oct] [bksp]
    "};

    #[test]
    fn parses_example() {
        assert_eq!(
            parse(EXAMPLE).unwrap(),
            vec![
                Button::Append(9),
                Button::Mul(9),
                Button::Div(2),
                Button::Replace { from: 1, to: 9 },
                Button::Oct,
                Button::Backspace
            ]
        );
    }

    #[rstest]
    #[case(Button::Append(3), 0, 3)]
    #[case(Button::Append(3), 3, 33)]
    #[case(Button::Mul(11), 0, 0)]
    #[case(Button::Mul(11), 123, 1353)]
    #[case(Button::Div(7), 118, 16)]
    #[case(Button::Div(7), 16, 2)]
    #[case(Button::Replace { from: 1, to: 8 }, 101, 808)]
    #[case(Button::Replace { from: 0, to: 8 }, 0, 8)]
    #[case(Button::Replace { from: 1, to: 8 }, 12341, 82348)]
    #[case(Button::Oct, 123, 173)]
    #[case(Button::Oct, 173, 255)]
    #[case(Button::Backspace, 26, 2)]
    #[case(Button::Backspace, 2, 0)]
    #[case(Button::Backspace, 0, 0)]
    fn apply(#[case] button: Button, #[case] before: u64, #[case] after: u64) {
        assert_eq!(button.apply(before), after);
    }

    #[rstest]
    #[case(EXAMPLE, 4268)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 35_332_647)]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
