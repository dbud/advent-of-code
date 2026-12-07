use anyhow::{Context, anyhow, ensure};
use glam::IVec2;
use num::{Rational64, Zero};
use rustc_hash::FxHashMap;
use winnow::{
    ascii::{alpha1, digit1, line_ending},
    combinator::{alt, opt, preceded, separated, separated_pair},
    prelude::*,
    token::one_of,
};

pub type Id<'a> = &'a str;

#[derive(Debug, Clone, Copy)]
pub enum Location<'a> {
    At(IVec2),
    From(Id<'a>, IVec2),
    Between(Id<'a>, Id<'a>),
}

pub type Puzzle<'a> = Vec<(Id<'a>, Location<'a>)>;

pub fn parse(input: &str) -> anyhow::Result<Puzzle<'_>> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| anyhow!("could not parse input:\n{e}"))
}

fn puzzle<'a>(input: &mut &'a str) -> ModalResult<Puzzle<'a>> {
    separated(1.., instruction, line_ending).parse_next(input)
}

fn instruction<'a>(input: &mut &'a str) -> ModalResult<(Id<'a>, Location<'a>)> {
    separated_pair(id, " is ", location).parse_next(input)
}

fn location<'a>(input: &mut &'a str) -> ModalResult<Location<'a>> {
    alt((
        preceded("at ", vec).map(Location::At),
        preceded("between ", separated_pair(id, " and ", id)).map(|(a, b)| Location::Between(a, b)),
        separated_pair(vec, " from ", id).map(|(d, from)| Location::From(from, d)),
    ))
    .parse_next(input)
}

fn int(input: &mut &str) -> ModalResult<i32> {
    (opt(one_of(['+', '-'])), digit1)
        .take()
        .parse_to()
        .parse_next(input)
}

fn vec(input: &mut &str) -> ModalResult<IVec2> {
    separated_pair(int, ',', int)
        .map(|(x, y)| IVec2::new(x, y))
        .parse_next(input)
}

fn id<'a>(input: &mut &'a str) -> ModalResult<Id<'a>> {
    alpha1.parse_next(input)
}

#[derive(Debug, Clone, Default)]
struct Equation<'a> {
    coeffs: FxHashMap<Id<'a>, Rational64>,
    rhs: [Rational64; 2],
}

impl<'a> Equation<'a> {
    fn new(terms: &[(Id<'a>, i64)], rhs: IVec2) -> Self {
        let mut eq = Self {
            coeffs: FxHashMap::default(),
            rhs: [rhs.x, rhs.y].map(|v| Rational64::from_integer(v.into())),
        };
        for &(var, c) in terms {
            eq.add_term(var, Rational64::from_integer(c));
        }
        eq
    }

    fn from_line(id: Id<'a>, location: Location<'a>) -> Self {
        match location {
            Location::At(p) => Self::new(&[(id, 1)], p),
            Location::From(from, delta) => Self::new(&[(id, 1), (from, -1)], delta),
            Location::Between(a, b) => Self::new(&[(id, 2), (a, -1), (b, -1)], IVec2::ZERO),
        }
    }

    fn add_term(&mut self, var: Id<'a>, c: Rational64) {
        let entry = self.coeffs.entry(var).or_default();
        *entry += c;
        if entry.is_zero() {
            self.coeffs.remove(var);
        }
    }

    // self -= factor * other
    fn subtract(&mut self, factor: Rational64, other: &Equation<'a>) {
        for (&var, &c) in &other.coeffs {
            self.add_term(var, -factor * c);
        }
        for (r, o) in self.rhs.iter_mut().zip(other.rhs) {
            *r -= factor * o;
        }
    }

    fn scale(&mut self, factor: Rational64) {
        for c in self.coeffs.values_mut() {
            *c *= factor;
        }
        for r in &mut self.rhs {
            *r *= factor;
        }
    }
}

#[derive(Debug, Default)]
struct Solver<'a> {
    pivots: FxHashMap<Id<'a>, Equation<'a>>,
}

impl<'a> Solver<'a> {
    fn add(&mut self, mut eq: Equation<'a>) -> anyhow::Result<()> {
        let reducible: Vec<Id> = eq
            .coeffs
            .keys()
            .copied()
            .filter(|var| self.pivots.contains_key(var))
            .collect();
        for var in reducible {
            let c = eq.coeffs[var];
            eq.subtract(c, &self.pivots[var]);
        }

        let Some((&pivot, &c)) = eq.coeffs.iter().next() else {
            ensure!(eq.rhs.iter().all(Zero::is_zero), "contradictory locations");
            return Ok(());
        };
        eq.scale(c.recip());

        for other in self.pivots.values_mut() {
            if let Some(&c) = other.coeffs.get(pivot) {
                other.subtract(c, &eq);
            }
        }
        self.pivots.insert(pivot, eq);
        Ok(())
    }

    fn position(&self, id: Id) -> anyhow::Result<IVec2> {
        let eq = self
            .pivots
            .get(id)
            .filter(|eq| eq.coeffs.len() == 1)
            .with_context(|| format!("{id} is not determined"))?;
        let [x, y] = eq.rhs;
        ensure!(x.is_integer() && y.is_integer(), "{id} is not on the grid");
        Ok(IVec2::new(
            i32::try_from(x.to_integer())?,
            i32::try_from(y.to_integer())?,
        ))
    }
}

fn solve<'a>(puzzle: &Puzzle<'a>) -> anyhow::Result<Solver<'a>> {
    let mut solver = Solver::default();
    for &(id, location) in puzzle {
        solver.add(Equation::from_line(id, location))?;
    }
    Ok(solver)
}

fn locate(input: &str, id: Id) -> anyhow::Result<String> {
    let puzzle = parse(input)?;
    let p = solve(&puzzle)?.position(id)?;
    Ok(format!("{},{}", p.x, p.y))
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> anyhow::Result<String> {
    locate(input, "SHOVEL")
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> anyhow::Result<String> {
    locate(input, "X")
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "};

    #[rstest]
    #[case(EXAMPLE, "10185,13797")]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part1(input).unwrap(), expected);
    }
}
