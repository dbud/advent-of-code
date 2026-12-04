use thiserror::Error;
use winnow::{ascii::line_ending, combinator::separated, prelude::*, token::take_while};

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not parse input:\n{0}")]
    Parse(String),
}

pub struct Puzzle {
    width: usize,
    height: usize,
    cells: Vec<bool>,
    points: Vec<(i64, i64)>,
}

impl Puzzle {
    fn new(rows: &[&str]) -> Self {
        let width = rows[0].len();
        let height = rows.len();
        let cells = rows
            .iter()
            .flat_map(|row| row.bytes())
            .map(|b| b == b'#')
            .collect();
        let points = (0..)
            .zip(rows)
            .flat_map(|(y, row)| {
                (0..)
                    .zip(row.bytes())
                    .filter(|&(_, b)| b == b'#')
                    .map(move |(x, _)| (x, y))
            })
            .collect();
        Self {
            width,
            height,
            cells,
            points,
        }
    }

    fn contains(&self, (x, y): (i64, i64)) -> bool {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return false;
        };
        x < self.width && y < self.height && self.cells[y * self.width + x]
    }
}

pub fn parse(input: &str) -> Result<Puzzle, Error> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| Error::Parse(e.to_string()))
}

fn puzzle(input: &mut &str) -> ModalResult<Puzzle> {
    rows.verify(|rows: &Vec<&str>| rows.iter().all(|r| r.len() == rows[0].len()))
        .map(|rows| Puzzle::new(&rows))
        .parse_next(input)
}

fn rows<'a>(input: &mut &'a str) -> ModalResult<Vec<&'a str>> {
    separated(1.., row, line_ending).parse_next(input)
}

fn row<'a>(input: &mut &'a str) -> ModalResult<&'a str> {
    take_while(1.., ['#', '.']).parse_next(input)
}

fn pairs(points: &[(i64, i64)]) -> impl Iterator<Item = [(i64, i64); 2]> + '_ {
    points
        .iter()
        .enumerate()
        .flat_map(|(i, &a)| points[i + 1..].iter().map(move |&b| [a, b]))
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> Result<usize, Error> {
    let puzzle = parse(input)?;
    let squares = pairs(&puzzle.points)
        .filter(|&[(x1, y1), (x2, y2)]| {
            let side = (x2 - x1).abs();
            let x0 = x1.min(x2);
            y1 == y2
                && side > 0
                && puzzle.contains((x0, y1 + side))
                && puzzle.contains((x0 + side, y1 + side))
        })
        .count();
    Ok(squares)
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> Result<usize, Error> {
    let puzzle = parse(input)?;
    let squares = pairs(&puzzle.points)
        .filter(|&[(x1, y1), (x2, y2)]| {
            let ((x0, y0), (dx, dy)) = if x2 > x1 {
                ((x1, y1), (x2 - x1, y2 - y1))
            } else {
                ((x2, y2), (x1 - x2, y1 - y2))
            };
            dy >= 0
                && dx > 0
                && puzzle.contains((x0 + dy, y0 - dx))
                && puzzle.contains((x0 + dx + dy, y0 + dy - dx))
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
