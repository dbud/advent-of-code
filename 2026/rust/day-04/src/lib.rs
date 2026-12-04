use thiserror::Error;
use winnow::{ascii::line_ending, combinator::separated, prelude::*, token::take_while};

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not parse input:\n{0}")]
    Parse(String),
}

pub type Barcode<'a> = &'a [u8];

pub type Puzzle<'a> = Vec<Barcode<'a>>;

pub fn parse(input: &str) -> Result<Puzzle<'_>, Error> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| Error::Parse(e.to_string()))
}

fn puzzle<'a>(input: &mut &'a str) -> ModalResult<Puzzle<'a>> {
    separated(1.., barcode, line_ending).parse_next(input)
}

fn barcode<'a>(input: &mut &'a str) -> ModalResult<Barcode<'a>> {
    take_while(1.., ['r', 'o', 'y', 'g', 'b', 'v', '?'])
        .map(str::as_bytes)
        .parse_next(input)
}

fn min_instructions(cells: &[u8]) -> usize {
    let len = cells.len();
    (1..len)
        .find(|&n| {
            let mut pattern = cells[..n].to_vec();
            cells[n..].iter().enumerate().all(|(i, &c)| {
                let p = &mut pattern[i % n];
                match (c, *p) {
                    (b'?', _) => true,
                    (_, b'?') => {
                        *p = c;
                        true
                    }
                    _ => *p == c,
                }
            })
        })
        .unwrap_or(len)
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> Result<usize, Error> {
    let puzzle = parse(input)?;
    Ok(puzzle.into_iter().map(min_instructions).sum())
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> Result<usize, Error> {
    let puzzle = parse(input)?;
    Ok(min_instructions(&puzzle.concat()))
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(indoc! {"
      rgbrgbrgbr
      ?rv
      o??v???y
      ??bg?v??
      ??b?????
      ???
    "}, 16)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case(indoc! {"
      rro??
      ?g
      ?g???
      ??r?????
      ??g?
      ??
      yy?v?o
      ???v
      b?g??
      ?y??v?or
      ????r?o
      ??
      ?????
      ?r??v?r
    "}, 16)]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
