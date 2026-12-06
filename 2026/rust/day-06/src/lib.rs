use std::collections::VecDeque;

use anyhow::{Context, anyhow, ensure};
use arrayvec::ArrayVec;
use glam::{DMat3, DVec3, IVec2};
use winnow::{
    ascii::{dec_uint, line_ending},
    combinator::{opt, repeat, separated, separated_pair, terminated},
    prelude::*,
};

pub type AdjVec = ArrayVec<usize, 4>;
pub type Graph = Vec<AdjVec>;

fn connect(adj: &mut Graph, a: usize, b: usize) {
    let max = a.max(b);
    if adj.len() <= max {
        adj.resize_with(max + 1, AdjVec::new);
    }
    adj[a].push(b);
    adj[b].push(a);
}

pub fn parse(input: &str) -> anyhow::Result<Graph> {
    graph
        .parse(input.trim_end())
        .map_err(|e| anyhow!("could not parse input:\n{e}"))
}

fn id(input: &mut &str) -> ModalResult<usize> {
    dec_uint.parse_next(input)
}

fn line(input: &mut &str) -> ModalResult<(usize, Vec<usize>)> {
    separated_pair(id, '-', separated(1.., id, ',')).parse_next(input)
}

fn graph(input: &mut &str) -> ModalResult<Graph> {
    repeat(1.., terminated(line, opt(line_ending)))
        .fold(Vec::new, |mut adj: Graph, (a, ids)| {
            for b in ids {
                connect(&mut adj, a, b);
            }
            adj
        })
        .parse_next(input)
}

struct Survey {
    n: usize,
    da: Vec<usize>,
    db: Vec<usize>,
}

impl Survey {
    fn new(adj: &Graph) -> anyhow::Result<Self> {
        let corners: [usize; 4] = adj
            .iter()
            .enumerate()
            .filter_map(|(id, a)| (a.len() == 2).then_some(id))
            .collect::<Vec<_>>()
            .try_into()
            .ok()
            .context("a grid has 4 corners")?;

        let count = adj.iter().filter(|a| !a.is_empty()).count();
        let n = count.isqrt();
        ensure!(n * n == count, "the number of lights is not a square");

        let ca = corners[0];
        let da = bfs(adj, ca);

        let cb = corners
            .into_iter()
            .find(|&c| da[c] == n - 1)
            .context("another corner should be on a diagonal")?;

        let db = bfs(adj, cb);

        Ok(Self { n, da, db })
    }

    fn center(&self) -> anyhow::Result<usize> {
        let half = self.n - 1;
        self.da
            .iter()
            .zip(&self.db)
            .position(|(&a, &b)| a == half && b == half)
            .context("center is the intersection of the diagonals")
    }

    fn coord(&self, id: usize) -> anyhow::Result<IVec2> {
        let dist = |d: &[usize]| -> anyhow::Result<i32> {
            Ok(i32::try_from(d.get(id).copied().context("no such light")?)?)
        };
        let a = dist(&self.da)?;
        let b = dist(&self.db)?;
        let side = i32::try_from(self.n)? - 1;
        let y = (a + b - side) / 2;
        debug_assert_eq!(a + b - side, 2 * y);
        let x = a - y;
        Ok(IVec2::new(x, y))
    }
}

fn bfs(adj: &Graph, from: usize) -> Vec<usize> {
    let mut dist = vec![usize::MAX; adj.len()];
    dist[from] = 0;
    let mut queue = VecDeque::from([from]);
    while let Some(node) = queue.pop_front() {
        for &next in &adj[node] {
            if dist[next] == usize::MAX {
                dist[next] = dist[node] + 1;
                queue.push_back(next);
            }
        }
    }
    dist
}

fn find_center(adj: &Graph) -> anyhow::Result<usize> {
    Survey::new(adj)?.center()
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> anyhow::Result<usize> {
    let adj = parse(input)?;
    find_center(&adj)
}

type Anchor = (usize, IVec2);

const ANCHORS: [Anchor; 3] = [
    (1, IVec2::new(47, 30)),
    (2, IVec2::new(29, 59)),
    (3, IVec2::new(56, 35)),
];
const TARGET: usize = 2026;

fn locate(adj: &Graph, anchors: &[Anchor; 3], target: usize) -> anyhow::Result<IVec2> {
    let survey = Survey::new(adj)?;
    let lattice_col = |&(id, _): &Anchor| -> anyhow::Result<DVec3> {
        Ok(survey.coord(id)?.as_dvec2().extend(1.0))
    };
    let p = DMat3::from_cols(
        lattice_col(&anchors[0])?,
        lattice_col(&anchors[1])?,
        lattice_col(&anchors[2])?,
    );
    let target_col = |(_, vec): Anchor| vec.as_dvec2().extend(1.0);
    let [q0, q1, q2] = anchors.map(target_col);
    let q = DMat3::from_cols(q0, q1, q2);

    ensure!(p.determinant().abs() > 1e-9, "anchors are collinear");
    let m = q * p.inverse();

    let location = m * survey.coord(target)?.as_dvec2().extend(1.0);

    Ok(location.truncate().round().as_ivec2())
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> anyhow::Result<String> {
    let adj = parse(input)?;
    let p = locate(&adj, &ANCHORS, TARGET)?;
    Ok(format!("{},{}", p.x, p.y))
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rstest::rstest;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[rstest]
    #[case(EXAMPLE, 6)]
    #[test_log::test]
    fn part1_examples(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input).unwrap(), expected);
    }

    fn grid(n: usize, label: impl Fn(usize) -> usize) -> (Graph, usize) {
        let id = |x, y| label(y * n + x);
        let mut adj = Graph::new();
        for y in 0..n {
            for x in 0..n {
                if x + 1 < n {
                    connect(&mut adj, id(x, y), id(x + 1, y));
                }
                if y + 1 < n {
                    connect(&mut adj, id(x, y), id(x, y + 1));
                }
            }
        }
        (adj, id(n / 2, n / 2))
    }

    #[rstest]
    #[case(3)]
    #[case(5)]
    #[case(41)]
    #[case(101)]
    #[test_log::test]
    fn finds_center(#[case] n: usize) {
        let (adj, center) = grid(n, |i| (i * 7919) % (n * n) + 1);
        assert_eq!(find_center(&adj).unwrap(), center);
    }

    #[rstest]
    #[case(
        EXAMPLE,
        [(1, IVec2::new(11, 20)), (2, IVec2::new(10, 22)), (3, IVec2::new(12, 20))],
        7,
        IVec2::new(12, 22),
    )]
    #[test_log::test]
    fn locates(
        #[case] input: &str,
        #[case] anchors: [(usize, IVec2); 3],
        #[case] target: usize,
        #[case] expected: IVec2,
    ) {
        let adj = parse(input).unwrap();
        assert_eq!(locate(&adj, &anchors, target).unwrap(), expected);
    }
}
