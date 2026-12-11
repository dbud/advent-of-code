use std::collections::BTreeMap;

use anyhow::anyhow;
use winnow::{
    ascii::{dec_int, line_ending},
    combinator::{alt, opt, preceded, separated, seq, terminated},
    prelude::*,
};

const ITEM: i64 = 2026;

#[derive(Debug, Default)]
struct Coverage(BTreeMap<i64, i64>);

impl Coverage {
    fn new(start: i64, last: i64) -> Self {
        Self(BTreeMap::from([(start, 1), (last + 1, -1)]))
    }

    fn add(&mut self, at: i64, change: i64) {
        let total = self.0.entry(at).or_insert(0);
        *total += change;
        if *total == 0 {
            self.0.remove(&at);
        }
    }

    fn slide(self, x: i64) -> Self {
        Self(self.0.into_iter().map(|(at, n)| (at + x, n)).collect())
    }

    fn flip(self, x: i64) -> Self {
        Self(self.0.into_iter().map(|(at, n)| (x - at + 1, -n)).collect())
    }

    fn cut(mut self, at: i64) -> (Self, Self) {
        let mut upper = Self(self.0.split_off(&at));
        let count = self.0.values().sum::<i64>();
        self.add(at, -count);
        upper.add(at, count);
        (self, upper)
    }

    fn overlay(mut self, other: Self) -> Self {
        for (at, change) in other.0 {
            self.add(at, change);
        }
        self
    }

    fn count(&self, value: i64) -> i64 {
        self.0.range(..=value).map(|(_, change)| change).sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Term {
    Slide(i64),
    Flip(i64),
}

impl Term {
    fn eval(self, acc: i64) -> i64 {
        match self {
            Self::Slide(x) => acc + x,
            Self::Flip(x) => x - acc,
        }
    }

    fn apply(self, coverage: Coverage) -> Coverage {
        match self {
            Self::Slide(x) => coverage.slide(x),
            Self::Flip(x) => coverage.flip(x),
        }
    }

    fn size(self) -> i64 {
        match self {
            Self::Slide(x) | Self::Flip(x) => x.abs(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn holds(self, acc: i64) -> bool {
        match self {
            Self::Lt(n) => acc < n,
            Self::Gt(n) => acc > n,
        }
    }

    fn split(self, coverage: Coverage) -> (Coverage, Coverage) {
        match self {
            Self::Lt(n) => coverage.cut(n),
            Self::Gt(n) => {
                let (rest, hit) = coverage.cut(n + 1);
                (hit, rest)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Expr {
    pub term: Term,
    pub cond: Option<Cond>,
}

impl Expr {
    fn eval(self, acc: i64) -> i64 {
        if self.cond.is_none_or(|cond| cond.holds(acc)) {
            self.term.eval(acc)
        } else {
            acc
        }
    }

    fn apply(self, coverage: Coverage) -> Coverage {
        let (hit, rest) = match self.cond {
            Some(cond) => cond.split(coverage),
            None => (coverage, Coverage::default()),
        };
        self.term.apply(hit).overlay(rest)
    }
}

pub type Puzzle = Vec<Expr>;

pub fn parse(input: &str) -> anyhow::Result<Puzzle> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| anyhow!("could not parse input:\n{e}"))
}

fn puzzle(input: &mut &str) -> ModalResult<Puzzle> {
    separated(1.., expr, line_ending).parse_next(input)
}

fn expr(input: &mut &str) -> ModalResult<Expr> {
    seq!(Expr {
        _: "acc = ",
        term: term,
        cond: opt(preceded(" if acc ", cond)),
    })
    .parse_next(input)
}

fn term(input: &mut &str) -> ModalResult<Term> {
    alt((
        preceded("acc + ", dec_int).map(Term::Slide),
        terminated(dec_int, " - acc").map(Term::Flip),
    ))
    .parse_next(input)
}

fn cond(input: &mut &str) -> ModalResult<Cond> {
    alt((
        preceded("< ", dec_int).map(Cond::Lt),
        preceded("> ", dec_int).map(Cond::Gt),
    ))
    .parse_next(input)
}

fn reach(puzzle: &[Expr]) -> i64 {
    ITEM + puzzle.iter().map(|expr| expr.term.size()).sum::<i64>()
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> anyhow::Result<i64> {
    let puzzle = parse(input)?;
    Ok(puzzle.iter().fold(ITEM, |acc, &expr| expr.eval(acc)))
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> anyhow::Result<i64> {
    let puzzle = parse(input)?;
    let reach = reach(&puzzle);
    let coverage = puzzle
        .iter()
        .fold(Coverage::new(-reach, reach), |coverage, &expr| {
            expr.apply(coverage)
        });
    tracing::debug!(reach, endpoints = coverage.0.len());
    Ok(coverage.count(ITEM))
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
    "};

    #[rstest]
    #[case(EXAMPLE, 3545)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 40)]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: i64) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
