use anyhow::anyhow;
use winnow::{
    ascii::{alpha1, dec_uint, line_ending},
    combinator::seq,
    prelude::*,
};

#[derive(Debug)]
pub struct Puzzle {
    seed: Vec<u8>,
    start: usize,
    len: usize,
}

pub fn parse(input: &str) -> anyhow::Result<Puzzle> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| anyhow!("could not parse input:\n{e}"))
}

fn puzzle(input: &mut &str) -> ModalResult<Puzzle> {
    seq! {Puzzle {
        _: "Seed: ",
        seed: alpha1.map(|s: &str| s.as_bytes().to_vec()),
        _: (line_ending, "Password start: "),
        start: dec_uint,
        _: (line_ending, "Password length: "),
        len: dec_uint,
    }}
    .parse_next(input)
}

fn step(n: usize, k: usize) -> usize {
    let mut p = (usize::isqrt(8 * (n - k) + 1) - 1) / 2;
    while k + p * (p + 1) / 2 < n {
        p += 1;
    }
    p
}

fn reduce(n: usize, k: usize) -> usize {
    // before step p: k + (1 + 2 + ... + p - 1)
    // pos within step p: x = n - (k + 1 + 2 + ... + p - 1)
    // within source, where y = p - x is flipped offset:
    // index n <=> p + y = 2p - x = 2p - (n - k - p(p-1)/2)
    let p = step(n, k);
    p * (p + 3) / 2 + k - n
}

fn origin(mut n: usize, k: usize) -> usize {
    while n > k {
        n = reduce(n, k);
    }
    n
}

fn pass(puzzle: &Puzzle, offset: usize) -> String {
    let &Puzzle {
        start,
        len,
        ref seed,
    } = puzzle;
    let k = seed.len();
    let start = start + offset;
    (start..start + len)
        .map(|n| origin(n, k) - 1)
        .map(|i| char::from(seed[i]))
        .collect()
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> anyhow::Result<String> {
    let puzzle = parse(input)?;
    Ok(pass(&puzzle, 0))
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> anyhow::Result<String> {
    let puzzle = parse(input)?;
    Ok(pass(&puzzle, 100_000_000_000_000))
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        Seed: abcde
        Password start: 60
        Password length: 8
    "};

    #[rstest]
    #[case(EXAMPLE, "dceacbed")]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case(EXAMPLE, "edebcaac")]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
