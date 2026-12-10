use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, VecDeque};
use std::ops::{Index, IndexMut};

use anyhow::{anyhow, bail, ensure};
use arrayvec::ArrayVec;
use glam::IVec2;
use rustc_hash::FxHashSet;
use winnow::{
    ascii::line_ending,
    combinator::{opt, repeat, separated, terminated},
    error::ParserError,
    prelude::*,
    stream::Stream,
    token::take_while,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Path,
    Robot,
    Shelter,
}

impl Tile {
    fn from_byte(byte: u8) -> &'static Self {
        match byte {
            b'.' => &Self::Path,
            b'@' => &Self::Robot,
            b'S' => &Self::Shelter,
            _ => &Self::Wall,
        }
    }

    pub fn is_empty(self) -> bool {
        self != Self::Wall
    }
}

const DIRS: [IVec2; 4] = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];

const MAX_ROBOTS: usize = 12;

type Robots = ArrayVec<IVec2, MAX_ROBOTS>;

struct Distances {
    steps: Vec<usize>,
    width: usize,
}

impl Distances {
    fn slot(&self, at: IVec2) -> usize {
        let at = at.as_usizevec2();
        at.y * self.width + at.x
    }

    fn furthest(&self, robots: &Robots) -> usize {
        robots.iter().map(|&at| self[at]).max().unwrap_or(0)
    }
}

impl Index<IVec2> for Distances {
    type Output = usize;

    fn index(&self, at: IVec2) -> &usize {
        &self.steps[self.slot(at)]
    }
}

impl IndexMut<IVec2> for Distances {
    fn index_mut(&mut self, at: IVec2) -> &mut usize {
        let slot = self.slot(at);
        &mut self.steps[slot]
    }
}

struct State {
    estimate: usize,
    steps: usize,
    robots: Robots,
}

impl State {
    fn new(steps: usize, robots: Robots, distances: &Distances) -> Self {
        Self {
            estimate: steps + distances.furthest(&robots),
            steps,
            robots,
        }
    }

    fn priority(&self) -> (Reverse<usize>, usize) {
        (Reverse(self.estimate), self.steps)
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority().cmp(&other.priority())
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.priority() == other.priority()
    }
}

impl Eq for State {}

#[derive(Debug, Default)]
pub struct Region<'i> {
    rows: Vec<&'i [u8]>,
    pub robots: Vec<IVec2>,
    pub shelters: Vec<IVec2>,
}

impl<'i> Region<'i> {
    fn push_row(&mut self, y: i32, row: &'i str) {
        for (x, byte) in (0..).zip(row.bytes()) {
            match Tile::from_byte(byte) {
                Tile::Robot => self.robots.push(IVec2::new(x, y)),
                Tile::Shelter => self.shelters.push(IVec2::new(x, y)),
                Tile::Wall | Tile::Path => {}
            }
        }
        self.rows.push(row.as_bytes());
    }

    fn total_steps(&self) -> anyhow::Result<usize> {
        let distances = self.distances_to_shelter()?;
        Ok(self.robots.iter().map(|&at| distances[at]).sum())
    }

    fn step(&self, at: IVec2, dir: IVec2) -> IVec2 {
        let next = at + dir;
        if self[next].is_empty() { next } else { at }
    }

    fn distances_to_shelter(&self) -> anyhow::Result<Distances> {
        let width = self.rows[0].len();
        let mut distances = Distances {
            steps: vec![usize::MAX; width * self.rows.len()],
            width,
        };
        let mut queue = VecDeque::new();
        for &shelter in &self.shelters {
            distances[shelter] = 0;
            queue.push_back(shelter);
        }
        while let Some(at) = queue.pop_front() {
            for next in DIRS.map(|dir| at + dir) {
                if self[next].is_empty() && distances[next] == usize::MAX {
                    distances[next] = distances[at] + 1;
                    queue.push_back(next);
                }
            }
        }
        ensure!(
            self.robots.iter().all(|&at| distances[at] < usize::MAX),
            "a robot can't reach a shelter"
        );
        Ok(distances)
    }

    fn broadcast_steps(&self) -> anyhow::Result<usize> {
        let distances = self.distances_to_shelter()?;
        let start = Robots::try_from(self.robots.as_slice())?;

        let mut seen = FxHashSet::default();
        let mut queue = BinaryHeap::from([State::new(0, start, &distances)]);
        while let Some(State { steps, robots, .. }) = queue.pop() {
            if distances.furthest(&robots) == 0 {
                tracing::debug!(robots = robots.len(), steps, seen = seen.len());
                return Ok(steps);
            }
            if !seen.insert(robots.clone()) {
                continue;
            }
            for dir in DIRS {
                let next: Robots = robots.iter().map(|&at| self.step(at, dir)).collect();
                if !seen.contains(&next) {
                    queue.push(State::new(steps + 1, next, &distances));
                }
            }
        }
        bail!("the robots can't all be in shelters at once")
    }
}

impl Index<IVec2> for Region<'_> {
    type Output = Tile;

    fn index(&self, at: IVec2) -> &Tile {
        let at = at.as_usizevec2();
        Tile::from_byte(self.rows[at.y][at.x])
    }
}

pub type Puzzle<'i> = Vec<Region<'i>>;

pub fn parse(input: &str) -> anyhow::Result<Puzzle<'_>> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| anyhow!("could not parse input:\n{e}"))
}

fn zip<I, N, O, E>(
    indices: impl IntoIterator<Item = N>,
    mut parser: impl Parser<I, O, E>,
) -> impl Parser<I, (N, O), E>
where
    I: Stream,
    E: ParserError<I>,
{
    let mut indices = indices.into_iter();
    move |input: &mut I| {
        let output = parser.parse_next(input)?;
        let index = indices.next().ok_or_else(|| E::from_input(input))?;
        Ok((index, output))
    }
}

fn puzzle<'i>(input: &mut &'i str) -> ModalResult<Puzzle<'i>> {
    separated(1.., region, line_ending).parse_next(input)
}

fn region<'i>(input: &mut &'i str) -> ModalResult<Region<'i>> {
    repeat(1.., zip(0.., terminated(row, opt(line_ending))))
        .fold(Region::default, |mut region: Region<'i>, (y, row)| {
            region.push_row(y, row);
            region
        })
        .parse_next(input)
}

fn row<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    take_while(1.., ['#', '.', '@', 'S']).parse_next(input)
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> anyhow::Result<usize> {
    parse(input)?.iter().map(Region::total_steps).product()
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> anyhow::Result<usize> {
    parse(input)?.iter().map(Region::broadcast_steps).product()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################

        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
    "};

    #[rstest]
    #[case(EXAMPLE, 48_384)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case(EXAMPLE, 11_424)]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
