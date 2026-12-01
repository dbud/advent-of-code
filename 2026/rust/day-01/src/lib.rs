use itertools::Itertools;
use thiserror::Error;
use winnow::{
    ascii::{dec_uint, line_ending},
    combinator::separated,
    prelude::*,
};

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not parse input:\n{0}")]
    Parse(String),
}

type Puzzle = Vec<u64>;

pub fn parse(input: &str) -> Result<Puzzle, Error> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| Error::Parse(e.to_string()))
}

fn puzzle(input: &mut &str) -> ModalResult<Puzzle> {
    separated(1.., dec_uint::<_, u64, _>, line_ending).parse_next(input)
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> Result<u64, Error> {
    let puzzle = parse(input)?;
    let answer: u64 = puzzle
        .iter()
        .copied()
        .counts()
        .into_iter()
        .k_largest_by_key(3, |&(_, c)| c)
        .map(|(n, _)| n)
        .product();
    Ok(answer)
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> Result<u64, Error> {
    let puzzle = parse(input)?;
    let answer: u64 = puzzle
        .iter()
        .copied()
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |&(_, c)| c)
        .map(|(n, _)| n)
        .product();
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = indoc! { "
    57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76"};

    #[rstest]
    #[case(EXAMPLE, 186_276)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 193_050)]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
