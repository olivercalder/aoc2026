use std::collections::{BTreeMap, BTreeSet};

fn parse_line(line: &str) -> (usize, Vec<usize>) {
    let (start_str, neighbors_str) = line.split_once('-').unwrap();
    (
        start_str.parse::<usize>().unwrap(),
        neighbors_str
            .split(',')
            .map(|n| n.parse::<usize>().unwrap())
            .collect(),
    )
}

struct Graph {
    graph: BTreeMap<usize, BTreeSet<usize>>,
}

impl Graph {
    fn new(input: impl std::io::BufRead) -> Self {
        let graph = input
            .lines()
            .map_while(Result::ok)
            .filter(|line| !line.is_empty())
            .map(|line| parse_line(&line))
            // convert from (N, [A,M,X]) to [(A, N), (M, N), (N, X)]
            .flat_map(|(s, ts)| ts.into_iter().map(move |t| (s.min(t), s.max(t))))
            .fold(BTreeMap::new(), |mut graph, (s, t)| {
                graph
                    .entry(s)
                    .and_modify(|ts: &mut BTreeSet<usize>| {
                        ts.insert(t);
                    })
                    .or_insert(BTreeSet::from([t]));
                graph
                    .entry(t)
                    .and_modify(|ss: &mut BTreeSet<usize>| {
                        ss.insert(s);
                    })
                    .or_insert(BTreeSet::from([s]));
                graph
            });
        Self { graph }
    }

    fn corners(&self) -> Vec<usize> {
        self.graph
            .iter()
            .filter(|(_, v)| v.len() == 2)
            .map(|(k, _)| *k)
            .collect()
    }

    /// Return the distance to look in each direction from the corner to get to the middle.
    fn distance(&self) -> usize {
        let side_length = self.graph.len().isqrt();
        // graph must be a square
        debug_assert_eq!(side_length * side_length, self.graph.len());
        // side length must be odd so there's a center
        debug_assert_eq!(side_length % 2, 1);
        side_length / 2
    }

    fn neighbors(&self, p: usize) -> &BTreeSet<usize> {
        self.graph.get(&p).unwrap()
    }

    fn is_edge(&self, p: usize) -> bool {
        self.graph.get(&p).unwrap().len() < 4
    }

    fn next_edge(&self, curr_edge_node: usize, prev_edge_node: usize) -> usize {
        debug_assert!(self.is_edge(curr_edge_node));
        debug_assert!(self.is_edge(prev_edge_node));
        self.neighbors(curr_edge_node)
            .iter()
            .cloned()
            .find(|n| *n != prev_edge_node && self.is_edge(*n))
            .unwrap()
    }

    fn neighbors_non_edge_edges(&self, p: usize) -> (usize, (usize, usize)) {
        let mut non_edge = usize::MAX;
        let mut edges: Vec<usize> = Vec::with_capacity(2);
        debug_assert_eq!(self.neighbors(p).len(), 3);
        for n in self.neighbors(p).iter().cloned() {
            if self.is_edge(n) {
                edges.push(n);
            } else {
                non_edge = n;
            }
        }
        debug_assert_ne!(non_edge, usize::MAX);
        debug_assert_eq!(edges.len(), 2);
        (non_edge, (edges[0], edges[1]))
    }

    fn next_flank(&self, curr: usize, prev: usize, prev_flank: usize) -> usize {
        let next_flanks: Vec<usize> = self
            .neighbors(curr)
            .iter()
            .cloned()
            .filter(|n| *n != prev && self.neighbors(prev_flank).contains(n))
            .collect();
        debug_assert_eq!(next_flanks.len(), 1);
        next_flanks[0]
    }

    fn next_from_flanks(
        &self,
        curr: usize,
        prev: usize,
        flanking_prev_neighbors: (usize, usize),
    ) -> (usize, usize, (usize, usize)) {
        let next = self
            .neighbors(curr)
            .iter()
            .find(|n| {
                !self.neighbors(flanking_prev_neighbors.0).contains(n)
                    && !self.neighbors(flanking_prev_neighbors.1).contains(n)
            })
            .unwrap();
        (
            *next,
            curr,
            (
                self.next_flank(curr, prev, flanking_prev_neighbors.0),
                self.next_flank(curr, prev, flanking_prev_neighbors.1),
            ),
        )
    }

    fn find_middle_node(&self) -> usize {
        let corners = self.corners();
        assert_eq!(corners.len(), 4);
        // choose arbitrary corner
        let mut prev = corners[0];
        // choose arbitrary neighbor
        let mut curr = *self.neighbors(prev).first().unwrap();
        // move to the middle of the edge, we've already moved once
        for _ in 0..(self.distance() - 1) {
            let next = self.next_edge(curr, prev);
            prev = curr;
            curr = next;
        }
        // move away from the edge
        prev = curr;
        let (mut curr, (mut n1, mut n2)) = self.neighbors_non_edge_edges(curr);
        for _ in 0..(self.distance() - 1) {
            (curr, prev, (n1, n2)) = self.next_from_flanks(curr, prev, (n1, n2));
        }
        curr
    }
}

// Idea: construct complete graph, then choose a corner (which only has only two pairs), then walk
// to the middle of an edge (sticking to nodes with only three neighbors), then walk from the
// middle node and each neighboring node inwards, ensuring you don't pick a node which is a
// neighbor of a previous neighbor node.
fn main() {
    let graph = Graph::new(std::io::stdin().lock());
    let middle = graph.find_middle_node();
    println!("middle node: {}", middle);
}

#[cfg(test)]
mod tests {
    use crate::Graph;
    use std::collections::{BTreeMap, BTreeSet};

    const EXAMPLE_INPUT: &str = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_graph_new() {
        let graph = Graph::new(std::io::BufReader::new(EXAMPLE_INPUT.as_bytes()));
        assert_eq!(
            graph.graph,
            BTreeMap::from([
                (4, BTreeSet::from([1, 9])),
                (9, BTreeSet::from([4, 2, 6])),
                (2, BTreeSet::from([9, 5])),
                (1, BTreeSet::from([4, 6, 3])),
                (6, BTreeSet::from([9, 1, 5, 8])),
                (5, BTreeSet::from([2, 6, 7])),
                (3, BTreeSet::from([1, 8])),
                (8, BTreeSet::from([6, 3, 7])),
                (7, BTreeSet::from([5, 8])),
            ]),
        );
    }

    #[test]
    fn find_middle_node() {
        let graph = Graph::new(std::io::BufReader::new(EXAMPLE_INPUT.as_bytes()));
        assert_eq!(graph.find_middle_node(), 6);
    }
}
