use std::collections::HashSet;

use itertools::Itertools;
use thiserror::Error;
use winnow::{
    ascii::line_ending,
    combinator::{alt, repeat, separated},
    prelude::*,
};

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not parse input:\n{0}")]
    Parse(String),
}

pub type Puzzle = HashSet<(i64, i64)>;

pub fn parse(input: &str) -> Result<Puzzle, Error> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| Error::Parse(e.to_string()))
}

fn puzzle(input: &mut &str) -> ModalResult<Puzzle> {
    grid.map(to_points).parse_next(input)
}

fn to_points(rows: Vec<Vec<bool>>) -> Puzzle {
    (0..)
        .zip(rows)
        .flat_map(|(y, line)| {
            (0..)
                .zip(line)
                .filter(|&(_, b)| b)
                .map(move |(x, _)| (x, y))
        })
        .collect()
}

fn cell(input: &mut &str) -> ModalResult<bool> {
    alt(('#'.value(true), '.'.value(false))).parse_next(input)
}

fn row(input: &mut &str) -> ModalResult<Vec<bool>> {
    repeat(1.., cell).parse_next(input)
}

fn grid(input: &mut &str) -> ModalResult<Vec<Vec<bool>>> {
    separated(1.., row, line_ending).parse_next(input)
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> Result<usize, Error> {
    let puzzle = parse(input)?;
    let squares = puzzle
        .iter()
        .copied()
        .array_combinations()
        .filter(|&[(x1, y1), (x2, y2)]| {
            let side = (x2 - x1).abs();
            let x0 = x1.min(x2);
            y1 == y2
                && side > 0
                && puzzle.contains(&(x0, y1 + side))
                && puzzle.contains(&(x0 + side, y1 + side))
        })
        .count();
    Ok(squares)
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> Result<usize, Error> {
    let puzzle = parse(input)?;
    let squares = puzzle
        .iter()
        .copied()
        .array_combinations()
        .filter(|&[(x1, y1), (x2, y2)]| {
            let ((x0, y0), (dx, dy)) = if x2 > x1 {
                ((x1, y1), (x2 - x1, y2 - y1))
            } else {
                ((x2, y2), (x1 - x2, y1 - y2))
            };
            dy >= 0
                && dx > 0
                && puzzle.contains(&(x0 + dy, y0 - dx))
                && puzzle.contains(&(x0 + dx + dy, y0 + dy - dx))
        })
        .count();
    Ok(squares)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(indoc! {"
      #...#
      .....
      .....
      .....
      #...#"}, 1)]
    #[case(indoc! {"
      .#..#
      .....
      .....
      .#..#
      ....."}, 1)]
    #[case(indoc! {"
      .....
      .....
      .##..
      .##..
      ....."}, 1)]
    #[case(indoc! {"
      #.###
      .##.#
      ##.##
      .#.#.
      .##.#"}, 1)]
    #[case(indoc! {"
      #..#
      .##.
      .##.
      #..#"}, 2)]
    #[case(indoc! {"
      #...#
      .....
      ..#.#
      .....
      #.#.#"}, 2)]
    #[case(indoc! {"
      #...#..
      .......
      ..#...#
      .......
      #...#..
      .......
      ..#...#"}, 2)]
    #[case(indoc! {"
      .##..
      .##.#
      .....
      #.##.
      ..##."}, 2)]
    #[case(indoc! {"
      #.#.#
      .....
      #.#.#
      .....
      #.#.#"}, 5)]
    #[case(indoc! {"
      #####
      #####
      #####
      #####
      #####"}, 30)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case(indoc! {"
      #...#
      .....
      .....
      .....
      #...#"}, 1)]
    #[case(indoc! {"
      .#...
      ....#
      .....
      #....
      ...#."}, 1)]
    #[case(indoc! {"
      ..#..
      .....
      #...#
      .....
      ..#.."}, 1)]
    #[case(indoc! {"
      ....#..
      .......
      #......
      .......
      ......#
      .......
      ..#...."}, 1)]
    #[case(indoc! {"
      #..#..#
      .......
      .......
      #..#..#
      .......
      .......
      #..#..#"}, 6)]
    #[case(indoc! {"
      ..#....
      ....#..
      .#....#
      ...#...
      #....#.
      ..#....
      ....#.."}, 6)]
    #[case(indoc! {"
      #.###
      .##.#
      ##.##
      .#.#.
      .##.#"}, 5)]
    #[case(indoc! {"
      #######
      #######
      #######
      #######
      #######
      #######
      #######"}, 196)]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
