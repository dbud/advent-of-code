use std::collections::HashMap;
use std::hash::Hash;

use anyhow::{Context, anyhow, bail};
use glam::IVec2;
use pathfinding::prelude::dijkstra_all;
use winnow::{
    ascii::line_ending,
    combinator::{repeat, separated, seq},
    error::{ContextError, ErrMode},
    prelude::*,
    stream::ContainsToken,
    token::{any, take_while},
};

type Rows<'i> = Vec<&'i [u8]>;

#[derive(Debug)]
pub struct Room<'i> {
    pub name: u8,
    pub recursive: Rows<'i>,
    pub mundane: Rows<'i>,
}

impl Room<'_> {
    pub fn doors(&self) -> anyhow::Result<Doors> {
        let size = i32::try_from(self.mundane.len())?;
        let open = |at: &IVec2| {
            let at = at.as_usizevec2();
            self.mundane.get(at.y).and_then(|row| row.get(at.x)) == Some(&b'.')
        };
        let moves = |&at: &IVec2| {
            [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
                .map(|dir| at + dir)
                .into_iter()
                .filter(open)
                .map(|next| (next, 1))
        };
        Ok(Doors::measure(|door| door.position(size), moves))
    }

    pub fn expand(&self, below: &Catalog) -> anyhow::Result<Doors> {
        let size = i32::try_from(self.recursive.len())?;
        if let Some(name) = self
            .recursive
            .iter()
            .copied()
            .flatten()
            .find(|name| !below.contains_key(name))
        {
            bail!("no room named {}", char::from(*name));
        }
        let inside = |at: IVec2| (0..size).contains(&at.x) && (0..size).contains(&at.y);
        let moves = |&(at, door): &(IVec2, Door)| {
            let slot = at.as_usizevec2();
            let block = below[&self.recursive[slot.y][slot.x]];
            let across = Door::ALL.map(|to| block.between(door, to).map(|d| ((at, to), d)));
            let next = at + door.direction();
            let through = inside(next).then_some(((next, door.opposite()), 1));
            across.into_iter().chain([through]).flatten()
        };
        Ok(Doors::measure(|door| (door.position(size), door), moves))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Door {
    North,
    East,
    South,
    West,
}

impl Door {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    fn position(self, size: i32) -> IVec2 {
        let middle = size / 2;
        match self {
            Self::North => IVec2::new(middle, 0),
            Self::East => IVec2::new(size - 1, middle),
            Self::South => IVec2::new(middle, size - 1),
            Self::West => IVec2::new(0, middle),
        }
    }

    fn direction(self) -> IVec2 {
        match self {
            Self::North => IVec2::NEG_Y,
            Self::East => IVec2::X,
            Self::South => IVec2::Y,
            Self::West => IVec2::NEG_X,
        }
    }

    fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Doors([[Option<usize>; 4]; 4]);

impl Doors {
    pub fn between(&self, from: Door, to: Door) -> Option<usize> {
        self.0[from as usize][to as usize]
    }

    fn measure<N, I>(node: impl Fn(Door) -> N, moves: impl FnMut(&N) -> I + Copy) -> Self
    where
        N: Eq + Hash + Clone,
        I: IntoIterator<Item = (N, usize)>,
    {
        let mut doors = Self::default();
        for from in Door::ALL {
            let reached = dijkstra_all(&node(from), moves);
            for to in Door::ALL {
                if to != from {
                    doors.0[from as usize][to as usize] =
                        reached.get(&node(to)).map(|&(_, steps)| steps);
                }
            }
        }
        doors
    }
}

pub type Catalog = HashMap<u8, Doors>;

pub type Puzzle<'i> = Vec<Room<'i>>;

fn mundane(puzzle: &Puzzle) -> anyhow::Result<Catalog> {
    puzzle
        .iter()
        .map(|room| Ok((room.name, room.doors()?)))
        .collect()
}

fn expand(puzzle: &Puzzle, below: &Catalog) -> anyhow::Result<Catalog> {
    puzzle
        .iter()
        .map(|room| Ok((room.name, room.expand(below)?)))
        .collect()
}

pub fn parse(input: &str) -> anyhow::Result<Puzzle<'_>> {
    puzzle
        .parse(input.trim_end())
        .map_err(|e| anyhow!("could not parse input:\n{e}"))
}

fn puzzle<'i>(input: &mut &'i str) -> ModalResult<Puzzle<'i>> {
    separated(1.., room, blank_lines).parse_next(input)
}

fn room<'i>(input: &mut &'i str) -> ModalResult<Room<'i>> {
    seq!(Room {
        _: "Room \"",
        name: name,
        _: "\":",
        _: blank_lines,
        recursive: rows(|c: char| c.is_ascii_alphanumeric()),
        _: blank_lines,
        mundane: rows(['#', '.']),
    })
    .parse_next(input)
}

fn name(input: &mut &str) -> ModalResult<u8> {
    any.verify_map(|c: char| u8::try_from(c).ok().filter(u8::is_ascii_alphanumeric))
        .parse_next(input)
}

fn rows<'i>(
    cell: impl ContainsToken<char> + Copy,
) -> impl Parser<&'i str, Rows<'i>, ErrMode<ContextError>> {
    separated(1.., take_while(1.., cell).map(str::as_bytes), line_ending)
}

fn blank_lines(input: &mut &str) -> ModalResult<()> {
    repeat(2.., line_ending).parse_next(input)
}

const EXPANSIONS: usize = 8;

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> anyhow::Result<usize> {
    let puzzle = parse(input)?;
    let mut catalog = mundane(&puzzle)?;
    for _ in 0..=EXPANSIONS {
        catalog = expand(&puzzle, &catalog)?;
    }
    catalog
        .get(&b'T')
        .context("no room named T")?
        .between(Door::West, Door::East)
        .context("no way from west to east")
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = indoc! {r#"
        Room "T":

        92tt9
        2929t
        TTt2T
        ttt29
        99t9t

        ##.##
        ##..#
        ..#..
        #...#
        ##.##


        Room "t":

        t9tt9
        9t2tt
        t9t9t
        tt22t
        9tt29

        ##.##
        ##..#
        ..#..
        #..##
        ##.##


        Room "9":

        92229
        ttt9t
        t2ttt
        t9t29
        9tt9t

        ##.##
        ###.#
        ..#..
        #.###
        ##.##


        Room "2":

        92299
        222t2
        222t2
        9t222
        29229

        ##.##
        #..##
        ..#..
        ##..#
        ##.##
    "#};

    #[rstest]
    #[case(EXAMPLE, 19_472_200)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input).unwrap(), expected);
    }
}
