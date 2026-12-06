use anyhow::anyhow;
use winnow::prelude::*;

#[derive(Debug)]
pub struct Puzzle {}

pub fn parse(input: &str) -> anyhow::Result<Puzzle> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| anyhow!("could not parse input:\n{e}"))
}

fn puzzle(_input: &mut &str) -> ModalResult<Puzzle> {
    todo!("parse the puzzle")
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> anyhow::Result<usize> {
    let _puzzle = parse(input)?;
    todo!("part 1")
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> anyhow::Result<usize> {
    let _puzzle = parse(input)?;
    todo!("part 2")
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = indoc! {"
    "};

    #[rstest]
    #[case(EXAMPLE, 0)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 0)]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
