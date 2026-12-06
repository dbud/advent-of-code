use std::collections::{VecDeque, hash_map::Entry};
use std::ops::Index;

use anyhow::{Context, anyhow, ensure};
use arrayvec::ArrayVec;
use glam::{DMat3, DVec3, IVec2};
use rustc_hash::FxHashMap;
use winnow::{
    ascii::{dec_uint, line_ending},
    combinator::{opt, repeat, separated, separated_pair, terminated},
    prelude::*,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node(usize);

#[derive(Debug, Default)]
pub struct Graph {
    ids: Vec<usize>,
    nodes: FxHashMap<usize, Node>,
    adj: Vec<ArrayVec<Node, 4>>,
}

impl Graph {
    pub fn connect(&mut self, a: usize, b: usize) {
        let a = self.intern(a);
        let b = self.intern(b);
        self.adj[a.0].push(b);
        self.adj[b.0].push(a);
    }

    fn intern(&mut self, id: usize) -> Node {
        match self.nodes.entry(id) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                let node = Node(self.ids.len());
                self.ids.push(id);
                self.adj.push(ArrayVec::new());
                *entry.insert(node)
            }
        }
    }

    pub fn node_count(&self) -> usize {
        self.ids.len()
    }

    pub fn node(&self, id: usize) -> Option<Node> {
        self.nodes.get(&id).copied()
    }

    pub fn id(&self, node: Node) -> usize {
        self.ids[node.0]
    }

    pub fn nodes(&self) -> impl Iterator<Item = Node> + use<> {
        (0..self.ids.len()).map(Node)
    }

    pub fn neighbours(&self, node: Node) -> &[Node] {
        &self.adj[node.0]
    }

    pub fn distances(&self, from: Node) -> Distances {
        let mut dist = vec![usize::MAX; self.node_count()];
        dist[from.0] = 0;
        let mut queue = VecDeque::from([from]);
        while let Some(node) = queue.pop_front() {
            for &next in self.neighbours(node) {
                if dist[next.0] == usize::MAX {
                    dist[next.0] = dist[node.0] + 1;
                    queue.push_back(next);
                }
            }
        }
        Distances(dist)
    }
}

pub struct Distances(Vec<usize>);

impl Distances {
    pub fn iter(&self) -> impl Iterator<Item = (Node, usize)> + '_ {
        self.0.iter().enumerate().map(|(i, &d)| (Node(i), d))
    }
}

impl Index<Node> for Distances {
    type Output = usize;

    fn index(&self, node: Node) -> &usize {
        &self.0[node.0]
    }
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
        .fold(Graph::default, |mut graph: Graph, (a, ids)| {
            for b in ids {
                graph.connect(a, b);
            }
            graph
        })
        .parse_next(input)
}

struct Survey {
    n: usize,
    da: Distances,
    db: Distances,
}

impl Survey {
    fn new(graph: &Graph) -> anyhow::Result<Self> {
        let corners: [Node; 4] = graph
            .nodes()
            .filter(|&node| graph.neighbours(node).len() == 2)
            .collect::<Vec<_>>()
            .try_into()
            .ok()
            .context("a grid has 4 corners")?;

        let count = graph.node_count();
        let n = count.isqrt();
        ensure!(n * n == count, "the number of lights is not a square");

        let ca = corners[0];
        let da = graph.distances(ca);

        let cb = corners
            .into_iter()
            .find(|&c| da[c] == n - 1)
            .context("another corner should be on a diagonal")?;

        let db = graph.distances(cb);

        Ok(Self { n, da, db })
    }

    fn center(&self) -> anyhow::Result<Node> {
        let half = self.n - 1;
        self.da
            .iter()
            .find_map(|(node, a)| (a == half && self.db[node] == half).then_some(node))
            .context("center is the intersection of the diagonals")
    }

    fn coord(&self, node: Node) -> anyhow::Result<IVec2> {
        let a = i32::try_from(self.da[node]).context("light is unreachable")?;
        let b = i32::try_from(self.db[node]).context("light is unreachable")?;
        let side = i32::try_from(self.n)? - 1;
        let y = (a + b - side) / 2;
        debug_assert_eq!(a + b - side, 2 * y);
        let x = a - y;
        Ok(IVec2::new(x, y))
    }
}

fn find_center(graph: &Graph) -> anyhow::Result<usize> {
    Ok(graph.id(Survey::new(graph)?.center()?))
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

fn locate(graph: &Graph, anchors: &[Anchor; 3], target: usize) -> anyhow::Result<IVec2> {
    let survey = Survey::new(graph)?;
    let node = |id: usize| graph.node(id).with_context(|| format!("no light {id}"));
    let lattice_col = |&(id, _): &Anchor| -> anyhow::Result<DVec3> {
        Ok(survey.coord(node(id)?)?.as_dvec2().extend(1.0))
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

    let location = m * survey.coord(node(target)?)?.as_dvec2().extend(1.0);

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
        let mut graph = Graph::default();
        for y in 0..n {
            for x in 0..n {
                if x + 1 < n {
                    graph.connect(id(x, y), id(x + 1, y));
                }
                if y + 1 < n {
                    graph.connect(id(x, y), id(x, y + 1));
                }
            }
        }
        (graph, id(n / 2, n / 2))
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
