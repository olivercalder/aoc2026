use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ID(usize);

impl std::fmt::Display for ID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

fn parse_line(line: &str) -> (ID, Vec<ID>) {
    let (start_str, neighbors_str) = line.split_once('-').unwrap();
    (
        ID(start_str.parse::<usize>().unwrap()),
        neighbors_str
            .split(',')
            .map(|n| ID(n.parse::<usize>().unwrap()))
            .collect(),
    )
}

struct Graph {
    graph: BTreeMap<ID, BTreeSet<ID>>,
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
                    .and_modify(|ts: &mut BTreeSet<ID>| {
                        ts.insert(t);
                    })
                    .or_insert(BTreeSet::from([t]));
                graph
                    .entry(t)
                    .and_modify(|ss: &mut BTreeSet<ID>| {
                        ss.insert(s);
                    })
                    .or_insert(BTreeSet::from([s]));
                graph
            });
        Self { graph }
    }

    fn corners(&self) -> Vec<ID> {
        self.graph
            .iter()
            .filter(|(_, v)| v.len() == 2)
            .map(|(k, _)| *k)
            .collect()
    }

    fn side_length(&self) -> usize {
        let side_length = self.graph.len().isqrt();
        // graph must be a square
        debug_assert_eq!(side_length * side_length, self.graph.len());
        // side length must be odd so there's a center
        debug_assert_eq!(side_length % 2, 1);
        side_length
    }

    /// Return the distance to look in each direction from the corner to get to the middle.
    fn distance(&self) -> usize {
        self.side_length() / 2
    }

    fn neighbors(&self, p: ID) -> &BTreeSet<ID> {
        self.graph.get(&p).unwrap()
    }

    fn is_edge(&self, p: ID) -> bool {
        self.graph.get(&p).unwrap().len() < 4
    }

    fn next_edge(&self, curr_edge_node: ID, prev_edge_node: ID) -> ID {
        debug_assert!(self.is_edge(curr_edge_node));
        debug_assert!(self.is_edge(prev_edge_node));
        self.neighbors(curr_edge_node)
            .iter()
            .cloned()
            .find(|n| *n != prev_edge_node && self.is_edge(*n))
            .unwrap()
    }

    fn neighbors_non_edge_edges(&self, p: ID) -> (ID, (ID, ID)) {
        let mut non_edge = ID(usize::MAX);
        let mut edges: Vec<ID> = Vec::with_capacity(2);
        debug_assert_eq!(self.neighbors(p).len(), 3);
        for n in self.neighbors(p).iter().cloned() {
            if self.is_edge(n) {
                edges.push(n);
            } else {
                non_edge = n;
            }
        }
        debug_assert_ne!(non_edge, ID(usize::MAX));
        debug_assert_eq!(edges.len(), 2);
        (non_edge, (edges[0], edges[1]))
    }

    fn next_flank(&self, curr: ID, prev: ID, prev_flank: ID) -> ID {
        let next_flanks: Vec<ID> = self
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
        curr: ID,
        prev: ID,
        flanking_prev_neighbors: (ID, ID),
    ) -> (ID, ID, (ID, ID)) {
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

    fn find_middle_node(&self) -> ID {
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

    fn construct_grid(&self) -> Grid {
        let side_length = self.side_length();
        let mut grid: Vec<Vec<ID>> = Vec::with_capacity(side_length);
        let mut positions: BTreeMap<ID, Position> = BTreeMap::new();
        let corners = self.corners();
        assert_eq!(corners.len(), 4);
        // choose arbitrary corner
        let mut row_start = corners[0];
        let mut prev_row_start = corners[0]; // ignore for first row, then set correctly
        for i in 0..side_length {
            let mut row: Vec<ID> = Vec::with_capacity(side_length);
            row.push(row_start);
            positions.insert(
                row_start,
                Position {
                    i: i as isize,
                    j: 0,
                },
            );
            let mut curr = row_start;

            if i == 0 {
                // choose arbitrary neighbor, as both are edges
                let mut prev = curr;
                curr = *self.neighbors(row_start).first().unwrap();
                row.push(curr);
                positions.insert(
                    curr,
                    Position {
                        i: i as isize,
                        j: 1,
                    },
                );
                for j in 2..side_length {
                    let next = self.next_edge(curr, prev);
                    row.push(next);
                    positions.insert(
                        next,
                        Position {
                            i: i as isize,
                            j: j as isize,
                        },
                    );
                    prev = curr;
                    curr = next;
                }
            } else {
                for j in 1..side_length {
                    curr = *self
                        .neighbors(curr)
                        .intersection(self.neighbors(grid[i - 1][j]))
                        .find(|n| **n != grid[i - 1][j - 1])
                        .unwrap();
                    row.push(curr);
                    positions.insert(
                        curr,
                        Position {
                            i: i as isize,
                            j: j as isize,
                        },
                    );
                }
            }

            grid.push(row);
            match i {
                0 => {
                    prev_row_start = row_start;
                    row_start = *self.neighbors(row_start).last().unwrap();
                }
                x if x == side_length - 1 => {} // no-op, we're done
                _ => {
                    let next_row_start = self.next_edge(row_start, prev_row_start);
                    prev_row_start = row_start;
                    row_start = next_row_start;
                }
            }
        }

        Grid { grid, positions }
    }
}

#[derive(Eq, PartialEq)]
struct Position {
    i: isize,
    j: isize,
}

impl Position {
    fn sub(&self, other: &Self) -> Self {
        Self {
            i: self.i - other.i,
            j: self.j - other.j,
        }
    }

    fn dot(&self, other: &Self) -> isize {
        self.i * other.i + self.j * other.j
    }

    fn apply(&self, m: &Matrix) -> Coordinate {
        Coordinate {
            x: self.i * m.a11 + self.j * m.a12,
            y: self.i * m.a21 + self.j * m.a22,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Coordinate {
    x: isize,
    y: isize,
}

impl Coordinate {
    fn sub(&self, other: &Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    fn add(&self, other: &Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn dot(&self, other: &Self) -> isize {
        self.x * other.x + self.y * other.y
    }

    fn scale(&self, scalar: isize) -> Self {
        Self {
            x: scalar * self.x,
            y: scalar * self.y,
        }
    }

    fn div(&self, divisor: isize) -> Self {
        let x = self.x / divisor;
        assert_eq!(x * divisor, self.x);
        let y = self.y / divisor;
        assert_eq!(y * divisor, self.y);
        Self { x, y }
    }
}

struct Matrix {
    a11: isize,
    a12: isize,
    a21: isize,
    a22: isize,
}

impl Matrix {
    fn orthogonal() -> Vec<Self> {
        vec![
            Self {
                a11: 1,
                a12: 0,
                a21: 0,
                a22: 1,
            },
            Self {
                a11: 1,
                a12: 0,
                a21: 0,
                a22: -1,
            },
            Self {
                a11: -1,
                a12: 0,
                a21: 0,
                a22: 1,
            },
            Self {
                a11: -1,
                a12: 0,
                a21: 0,
                a22: -1,
            },
            Self {
                a11: 0,
                a12: 1,
                a21: 1,
                a22: 0,
            },
            Self {
                a11: 0,
                a12: 1,
                a21: -1,
                a22: 0,
            },
            Self {
                a11: 0,
                a12: -1,
                a21: 1,
                a22: 0,
            },
            Self {
                a11: 0,
                a12: -1,
                a21: -1,
                a22: 0,
            },
        ]
    }
}

/*
fn reduce_nums(nums: &Vec<isize>) -> Vec<isize> {
    let gcd = gcd_of_nums(nums);
    let mut do_not_invert = false;
    nums.iter().map(|x| x / gcd).collect()
}

fn gcd_of_nums(nums: &Vec<isize>) -> isize {
    nums.iter().fold(nums[0], |acc, x| gcd(acc.abs(), x.abs())) as isize
}

// See: https://en.wikipedia.org/wiki/Binary_GCD_algorithm
fn gcd(mut a: isize, mut b: isize) -> usize {
    if a == 0 {
        return b;
    } else if b == 0 {
        return a;
    }
    let atz = a.trailing_zeros();
    let btz = b.trailing_zeros();
    a >>= atz;
    b >>= btz;
    let d = atz.min(btz);
    loop {
        if a > b {
            (a, b) = (b, a);
        }
        b -= a;
        if b == 0 {
            return a << d;
        }
        b >>= b.trailing_zeros();
    }
}
*/

struct Grid {
    grid: Vec<Vec<ID>>,
    positions: BTreeMap<ID, Position>,
}

impl Grid {
    fn middle_node(&self) -> ID {
        let center_index = self.grid.len() / 2;
        self.grid[center_index][center_index]
    }

    // Need to compute
    //
    //   A(pos) + B = coord
    //
    //                [a11, a12] [i]   [b1]   [x]
    //   A(pos) + B = [a21, a22] [j] + [b2] = [y] = coord
    //
    // such that:
    //
    //   A(pos1) + B = coord1
    //   A(pos2) + B = coord2
    //   A(pos3) + B = coord3
    //
    // We know that each coordinate and position is an integer, so we know that it's an orthogonal
    // matrix multiplied by some scalar integer a.
    //
    //   aQ(pos) + B = coord
    //
    // We know that the distances between the points in the position space are 1, whereas the
    // distances beteween the points in the coordinate space which map to adjacent points in the
    // position space may be greater than 1, but they should still be integers. Thus, the integer
    // scalar a must be placed on the position space, before applying the translation.
    //
    // We have three such coord,pos inputs, so we can remove B from the equation like so:
    //
    //          aQ(pos1) + B = coord1
    //   -      aQ(pos2) + B = coord2
    //   -------------------------------------
    //   aQ(pos1) - aQ(pos2) = coord1 - coord2
    //       aQ(pos1 - pos2) = coord1 - coord2
    //
    //          aQ(pos1) + B = coord1
    //   -      aQ(pos3) + B = coord3
    //   -------------------------------------
    //   aQ(pos1) - aQ(pos3) = coord1 - coord3
    //       aQ(pos1 - pos3) = coord1 - coord3
    //
    // So we have
    //
    //   aQ(pos1 - pos2) = coord1 - coord2
    //   aQ(pos1 - pos3) = coord1 - coord3
    //
    // Let
    //   p = pos1 - pos2
    //   q = pos1 - pos3
    //   u = coord1 - coord2
    //   v = coord1 - coord3
    //
    // So
    //
    //   aQ(p) = u
    //   aQ(q) = v
    //
    // Since we've removed the translation, Q(0) = 0, so we can compute a using one of those
    // equations. We know that:
    //
    //   a(sqrt(p·p)) = sqrt(u·u)
    //       a^2(p·p) = u·u
    //            a^2 = (u·u) / (p·p)
    //              a = sqrt((u·u) / (p·p))
    //
    // a should be an integer and divide each element of u and v.
    //
    //   Q(p) = u/a
    //   Q(q) = v/a
    //
    // Now, we can find Q. The options for Q are as follows:
    //
    //   [1  0] [1  0] [-1 0] [-1  0]
    //   [0  1] [1 -1] [ 0 1] [ 0 -1]
    //
    //   [0  1] [0  1] [0 -1] [ 0 -1]
    //   [1  0] [-1 0] [1  0] [-1  0]
    //
    // So try each of these until one works for both equations.
    //
    // We can then compute the original B:
    //
    //   aQ(pos1) + B = coord1
    //              B = coord1 - aQ(pos1)
    //
    // Then, we know everything we need to compute the answer:
    //
    //   aQ(unknown) + B = answer
    //
    fn coordinate_of_position(
        &self,
        known1: (&Position, &Coordinate),
        known2: (&Position, &Coordinate),
        known3: (&Position, &Coordinate),
        unknown: &Position,
    ) -> Coordinate {
        let ((pos1, coord1), (pos2, coord2), (pos3, coord3)) = (known1, known2, known3);
        let p = pos1.sub(pos2);
        let q = pos1.sub(pos3);
        let u = coord1.sub(coord2);
        let v = coord1.sub(coord3);
        let usq = u.dot(&u);
        let psq = p.dot(&p);
        let usq_div_psq = usq / psq;
        assert_eq!(usq, psq * usq_div_psq);
        let a = usq_div_psq.isqrt();
        assert_eq!(a * a, usq_div_psq);
        let udiva = u.div(a);
        let vdiva = v.div(a);
        let Q = Matrix::orthogonal()
            .into_iter()
            .find(|Q| p.apply(Q) == udiva && q.apply(Q) == vdiva)
            .unwrap();
        let b = coord1.sub(&pos1.apply(&Q).scale(a));
        unknown.apply(&Q).scale(a).add(&b)
    }

    fn coordinate_of_node(
        &self,
        known1: (ID, &Coordinate),
        known2: (ID, &Coordinate),
        known3: (ID, &Coordinate),
        unknown: ID,
    ) -> Coordinate {
        let pos1 = &self.positions[&known1.0];
        let pos2 = &self.positions[&known2.0];
        let pos3 = &self.positions[&known3.0];
        let unknown_pos = &self.positions[&unknown];
        self.coordinate_of_position(
            (pos1, known1.1),
            (pos2, known2.1),
            (pos3, known3.1),
            unknown_pos,
        )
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
    let grid = Graph::construct_grid(&graph);
    let grid_middle = grid.middle_node();
    println!("middle node according to grid: {}", grid_middle);
    let target_id = ID(2026);
    let position = grid.coordinate_of_node(
        (ID(1), &Coordinate { x: 47, y: 30 }),
        (ID(2), &Coordinate { x: 29, y: 59 }),
        (ID(3), &Coordinate { x: 56, y: 35 }),
        target_id,
    );
    println!(
        "coordinate of node {}: ({},{})",
        target_id, position.x, position.y
    );
}

#[cfg(test)]
mod tests {
    use crate::{Coordinate, Graph, ID};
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
                (ID(4), BTreeSet::from([ID(1), ID(9)])),
                (ID(9), BTreeSet::from([ID(4), ID(2), ID(6)])),
                (ID(2), BTreeSet::from([ID(9), ID(5)])),
                (ID(1), BTreeSet::from([ID(4), ID(6), ID(3)])),
                (ID(6), BTreeSet::from([ID(9), ID(1), ID(5), ID(8)])),
                (ID(5), BTreeSet::from([ID(2), ID(6), ID(7)])),
                (ID(3), BTreeSet::from([ID(1), ID(8)])),
                (ID(8), BTreeSet::from([ID(6), ID(3), ID(7)])),
                (ID(7), BTreeSet::from([ID(5), ID(8)])),
            ]),
        );
    }

    #[test]
    fn find_middle_node() {
        let graph = Graph::new(std::io::BufReader::new(EXAMPLE_INPUT.as_bytes()));
        assert_eq!(graph.find_middle_node(), ID(6));
    }

    #[test]
    fn test_construct_grid() {
        let graph = Graph::new(std::io::BufReader::new(EXAMPLE_INPUT.as_bytes()));
        let grid = graph.construct_grid();
        assert_eq!(
            grid.grid,
            vec![
                vec![ID(2), ID(5), ID(7)],
                vec![ID(9), ID(6), ID(8)],
                vec![ID(4), ID(1), ID(3)],
            ],
        );
    }

    #[test]
    fn test_grid_middle_node() {
        let graph = Graph::new(std::io::BufReader::new(EXAMPLE_INPUT.as_bytes()));
        let grid = graph.construct_grid();
        assert_eq!(grid.middle_node(), ID(6));
    }

    #[test]
    fn test_coordinate_of_node() {
        let graph = Graph::new(std::io::BufReader::new(EXAMPLE_INPUT.as_bytes()));
        let grid = graph.construct_grid();
        assert_eq!(
            grid.coordinate_of_node(
                (ID(1), &Coordinate { x: 11, y: 20 }),
                (ID(2), &Coordinate { x: 10, y: 22 }),
                (ID(3), &Coordinate { x: 12, y: 20 }),
                ID(7),
            ),
            Coordinate { x: 12, y: 22 }
        );
    }
}
