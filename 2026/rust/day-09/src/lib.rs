use std::{
    collections::HashSet,
    fmt,
    ops::{Index, IndexMut},
};

use anyhow::{Context, anyhow, ensure};
use bitflags::bitflags;
use glam::IVec2;
use winnow::{
    ascii::line_ending,
    combinator::{repeat, separated},
    prelude::*,
    stream::Accumulate,
    token::any,
};

pub trait Sentinel {
    const SENTINEL: Self;
}

pub struct Row<T>(Vec<T>);

impl<T: Sentinel> Accumulate<T> for Row<T> {
    fn initial(capacity: Option<usize>) -> Self {
        let mut row = Vec::with_capacity(capacity.unwrap_or(0) + 2);
        row.push(T::SENTINEL);
        Row(row)
    }

    fn accumulate(&mut self, cell: T) {
        self.0.push(cell);
    }
}

pub struct Rows<T>(Vec<Vec<T>>);

impl<T: Sentinel> Accumulate<Row<T>> for Rows<T> {
    fn initial(_: Option<usize>) -> Self {
        Rows(vec![Vec::new()])
    }

    fn accumulate(&mut self, Row(mut row): Row<T>) {
        row.push(T::SENTINEL);
        self.0.push(row);
    }
}

#[derive(Clone)]
pub struct Grid<T> {
    cells: Vec<Vec<T>>,
    width: usize,
    height: usize,
}

impl<T: Sentinel + Clone> From<Rows<T>> for Grid<T> {
    fn from(Rows(mut cells): Rows<T>) -> Self {
        let width = cells[1].len();
        cells[0] = vec![T::SENTINEL; width];
        cells.push(vec![T::SENTINEL; width]);
        Grid {
            width: width - 2,
            height: cells.len() - 2,
            cells,
        }
    }
}

impl<T> Grid<T> {
    fn slot(p: IVec2) -> (usize, usize) {
        let y = usize::try_from(p.y + 1).expect("y inside the border");
        let x = usize::try_from(p.x + 1).expect("x inside the border");
        (y, x)
    }

    pub fn positions(&self) -> impl Iterator<Item = IVec2> + use<T> {
        let w = i32::try_from(self.width).expect("width fits in i32");
        let h = i32::try_from(self.height).expect("height fits in i32");
        (0..h).flat_map(move |y| (0..w).map(move |x| IVec2::new(x, y)))
    }
}

impl<T> Index<IVec2> for Grid<T> {
    type Output = T;

    fn index(&self, p: IVec2) -> &T {
        let (y, x) = Self::slot(p);
        &self.cells[y][x]
    }
}

impl<T> IndexMut<IVec2> for Grid<T> {
    fn index_mut(&mut self, p: IVec2) -> &mut T {
        let (y, x) = Self::slot(p);
        &mut self.cells[y][x]
    }
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Shapes: u8 {
        const WALL = 1 << 0;
        const NS = 1 << 1;
        const EW = 1 << 2;
        const SE = 1 << 3;
        const SW = 1 << 4;
        const NE = 1 << 5;
        const NW = 1 << 6;
    }
}

impl Shapes {
    pub const ANY: Self = Self::WALL.complement();
    pub const CONNECTS_N: Self = Self::NS.union(Self::NE).union(Self::NW);
    pub const CONNECTS_E: Self = Self::EW.union(Self::SE).union(Self::NE);
    pub const CONNECTS_S: Self = Self::NS.union(Self::SE).union(Self::SW);
    pub const CONNECTS_W: Self = Self::EW.union(Self::SW).union(Self::NW);

    pub fn from_symbol(c: char) -> Option<Self> {
        Some(match c {
            '#' => Self::WALL,
            '|' => Self::NS,
            '-' => Self::EW,
            'F' => Self::SE,
            '7' => Self::SW,
            'L' => Self::NE,
            'J' => Self::NW,
            '.' => Self::ANY,
            _ => return None,
        })
    }

    pub fn symbol(self) -> char {
        match self {
            Self::WALL => '#',
            Self::NS => '|',
            Self::EW => '-',
            Self::SE => 'F',
            Self::SW => '7',
            Self::NE => 'L',
            Self::NW => 'J',
            _ => '.',
        }
    }

    pub fn cost(self) -> usize {
        match self {
            Self::NS => 2,
            Self::EW => 3,
            Self::SE => 5,
            Self::SW => 7,
            Self::NE => 11,
            Self::NW => 13,
            _ => 0,
        }
    }

    pub fn options(self) -> u32 {
        self.bits().count_ones()
    }

    pub fn is_decided(self) -> bool {
        self.bits().is_power_of_two()
    }
}

impl Sentinel for Shapes {
    const SENTINEL: Self = Self::WALL;
}

impl fmt::Display for Shapes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

impl<T: fmt::Display> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, row) in self.cells[1..=self.height].iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            for cell in &row[1..=self.width] {
                write!(f, "{cell}")?;
            }
        }
        Ok(())
    }
}

pub type Puzzle = Grid<Shapes>;

pub fn parse(input: &str) -> anyhow::Result<Puzzle> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| anyhow!("could not parse input:\n{e}"))
}

fn puzzle(input: &mut &str) -> ModalResult<Puzzle> {
    rows.map(Grid::from).parse_next(input)
}

fn rows(input: &mut &str) -> ModalResult<Rows<Shapes>> {
    separated(1.., repeat(1.., tile), line_ending).parse_next(input)
}

fn tile(input: &mut &str) -> ModalResult<Shapes> {
    any.verify_map(Shapes::from_symbol).parse_next(input)
}

struct Side {
    dir: IVec2,
    out: Shapes,
    back: Shapes,
}

const SIDES: [Side; 4] = [
    Side {
        dir: IVec2::X,
        out: Shapes::CONNECTS_E,
        back: Shapes::CONNECTS_W,
    },
    Side {
        dir: IVec2::NEG_X,
        out: Shapes::CONNECTS_W,
        back: Shapes::CONNECTS_E,
    },
    Side {
        dir: IVec2::Y,
        out: Shapes::CONNECTS_S,
        back: Shapes::CONNECTS_N,
    },
    Side {
        dir: IVec2::NEG_Y,
        out: Shapes::CONNECTS_N,
        back: Shapes::CONNECTS_S,
    },
];

fn next_step(shape: Shapes, at: IVec2, prev: IVec2) -> IVec2 {
    SIDES
        .iter()
        .find(|side| shape.intersects(side.out) && at + side.dir != prev)
        .map(|side| at + side.dir)
        .expect("a trace has two exits")
}

#[derive(Clone)]
struct Board {
    grid: Puzzle,
    undecided: Vec<IVec2>,
    traces: usize,
}

impl From<Puzzle> for Board {
    fn from(grid: Puzzle) -> Self {
        let undecided = grid
            .positions()
            .filter(|&p| !grid[p].is_decided())
            .collect();
        let traces = grid
            .positions()
            .filter(|&p| grid[p] != Shapes::WALL)
            .count();
        Board {
            grid,
            undecided,
            traces,
        }
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.grid.fmt(f)
    }
}

impl Board {
    fn reduce(&mut self, at: IVec2) -> bool {
        let before = self.grid[at];
        let mut here = before;
        for side in &SIDES {
            let there = self.grid[at + side.dir];
            if !there.intersects(side.back) {
                here.remove(side.out);
            }
            if side.back.contains(there) {
                here &= side.out;
            }
        }
        self.grid[at] = here;
        here != before
    }

    fn reduce_all(&mut self) -> bool {
        loop {
            let mut changed = false;
            let undecided = std::mem::take(&mut self.undecided);
            for &p in &undecided {
                changed |= self.reduce(p);
            }
            self.undecided = undecided;
            self.undecided.retain(|&p| !self.grid[p].is_decided());
            if self.undecided.iter().any(|&p| self.grid[p].is_empty()) {
                return false;
            }
            if !changed {
                return true;
            }
        }
    }

    fn search(self) -> Option<Board> {
        let Some(at) = self.guess_position() else {
            return self.is_single_loop().then_some(self);
        };
        for shape in self.grid[at].iter() {
            let mut guess = self.clone();
            guess.grid[at] = shape;
            if !guess.reduce_all() {
                continue;
            }
            if guess.closes_small_loop(&guess.newly_decided(&self)) {
                continue;
            }
            if let Some(solved) = guess.search() {
                return Some(solved);
            }
        }
        None
    }

    fn guess_position(&self) -> Option<IVec2> {
        self.undecided
            .iter()
            .copied()
            .min_by_key(|&p| self.grid[p].options())
    }

    fn newly_decided(&self, before: &Board) -> Vec<IVec2> {
        before
            .undecided
            .iter()
            .copied()
            .filter(|&p| self.grid[p].is_decided())
            .collect()
    }

    fn closes_small_loop(&self, fresh: &[IVec2]) -> bool {
        let mut seen = HashSet::new();
        fresh.iter().any(|&p| {
            !seen.contains(&p)
                && self
                    .loop_length(p, &mut seen)
                    .is_some_and(|len| len < self.traces)
        })
    }

    fn loop_length(&self, from: IVec2, seen: &mut HashSet<IVec2>) -> Option<usize> {
        seen.insert(from);
        let mut prev = from;
        let mut at = next_step(self.grid[from], from, from);
        let mut len = 1;
        while at != from {
            let shape = self.grid[at];
            if !shape.is_decided() {
                return None;
            }
            seen.insert(at);
            (prev, at, len) = (at, next_step(shape, at, prev), len + 1);
        }
        Some(len)
    }

    fn is_single_loop(&self) -> bool {
        self.grid
            .positions()
            .find(|&p| self.grid[p] != Shapes::WALL)
            .is_some_and(|p| self.loop_length(p, &mut HashSet::new()) == Some(self.traces))
    }

    fn cost(&self) -> usize {
        self.grid
            .positions()
            .map(|p| {
                let factor = 1 + p.y + 1000 * p.x;
                self.grid[p].cost() * usize::try_from(factor).expect("factor is positive")
            })
            .sum()
    }
}

fn deduce(input: &str) -> anyhow::Result<Board> {
    let mut board = Board::from(parse(input)?);
    ensure!(board.reduce_all(), "contradictory board");
    Ok(board)
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> anyhow::Result<usize> {
    Ok(deduce(input)?.cost())
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> anyhow::Result<usize> {
    let solved = deduce(input)?.search().context("no single loop fits")?;
    tracing::debug!("\n{solved}");
    Ok(solved.cost())
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(indoc! {"
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..
    "}, 290_521)]
    #[case(indoc! {"
        F-7
        |#|
        L-J
    "}, 50104)]
    #[case(indoc! {"
        ...
        .#.
        ...
    "}, 50104)]
    #[case(indoc! {"
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........
    "}, 1_853_455)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[rstest]
    #[case(indoc! {"
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..
    "}, 662_985)]
    #[case(indoc! {"
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........
    "}, 2_663_193)]
    #[test_log::test]
    fn part2_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part2(input).unwrap(), expected);
    }
}
